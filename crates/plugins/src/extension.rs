//! A guest returns proposed effects. Only an imported answer may commit its staged data.

use std::{
    sync::Arc,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use anyhow::{Result, ensure};
use futures::{FutureExt, future::BoxFuture};
use model::{
    Failure, FailureKind, ImportKind,
    automation::Operation,
    extensions::{Guest, Message, Reply, ResultRow, Slot, Update, Work},
    visits::{self, Observation, Verdict},
};
use sdk::wire;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Value, json};

use crate::{
    Inner, Plugin, panels,
    runtime::{self, Budget, Net, Reach},
    work::{Call, invalid},
};

const STATE: usize = 1 << 20;
const INPUT: usize = 64 << 10;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Answer {
    #[serde(default, deserialize_with = "present")]
    state: Option<Value>,
    view: Option<Value>,
    results: Option<Vec<ResultRow>>,
    again_seconds: Option<u32>,
    work: Option<Work>,
    #[serde(default)]
    operations: Vec<Operation>,
}

/// To the work a screen asked for: it has no screen and no state of its own.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Done {
    data: Value,
}

// An omitted state keeps the old one. An explicit null clears it.
fn present<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<Value>, D::Error> {
    Value::deserialize(d).map(Some)
}

impl Answer {
    fn import(self, slot: Slot, grants: &[String], message: &Message, previous: Arc<Value>) -> Result<Reply> {
        ensure!(size(&self.state)? <= STATE, "state past {STATE} bytes");
        let actions = message.allows_operations();
        ensure!(self.operations.len() <= 16 && (actions || self.operations.is_empty()), "unexpected operations");
        for op in &self.operations {
            ensure!(grants.iter().any(|grant| grant == op.permission()), "operation not granted");
            match op {
                Operation::SelectGame { game } | Operation::Play { game } => {
                    ensure!(message.pressed(*game), "the game must be the pressed one");
                }
                Operation::LookAgain | Operation::Desktop => ensure!(message.by_hand(), "only a press asks for it"),
                _ => {}
            }
            op.validate()?;
        }
        if let Some(rows) = &self.results {
            ensure!(slot == Slot::Search && rows.len() <= 256, "unexpected search results");
            let mut ids = std::collections::HashSet::new();
            for row in rows {
                ensure!(crate::manifest::plain(&row.id, 64) && ids.insert(&row.id), "bad search result id");
                ensure!(!row.title.trim().is_empty() && row.title.len() <= 160 && !row.title.contains(model::unseen), "bad search title");
            }
        }
        if let Some(delay) = self.again_seconds {
            ensure!(slot == Slot::Background && (60..=86400).contains(&delay), "invalid background interval");
        }
        if let Some(work) = &self.work {
            ensure!(slot.visual(), "only a screen asks for work");
            ensure!(crate::manifest::plain(&work.id, 64) && size(&work.input)? <= INPUT, "work takes a plain id and {INPUT} bytes");
        }
        ensure!(self.view.is_none() || slot.visual(), "unexpected view");
        let view = self.view.map(panels::import).transpose()?.map(Arc::new);
        Ok(Reply {
            results: self.results,
            again_seconds: self.again_seconds,
            work: self.work,
            state: self.state.unwrap_or_else(|| Arc::unwrap_or_clone(previous)),
            view,
            operations: self.operations,
        })
    }
}

fn size(json: &impl Serialize) -> serde_json::Result<usize> {
    serde_json::to_vec(json).map(|bytes| bytes.len())
}

impl Guest for Plugin {
    fn kept(&self) -> Option<Arc<Value>> {
        self.0.storage.kept()
    }

    fn update(&self, update: Update) -> BoxFuture<'static, Result<Reply, Failure>> {
        let Update { item, message, topics, state, deadline, locale } = update;
        let Some(row) = self.0.items.iter().find(|row| row.id == item) else {
            return futures::future::ready(Err(Failure::new(FailureKind::Refused))).boxed();
        };
        let slot = row.slot;
        let inputs = row.inputs.clone();
        let budget = match (slot, &message) {
            (Slot::Background, Message::Mount | Message::Tick) => Budget::Background,
            (Slot::Info | Slot::Search, Message::Mount) | (_, Message::Work(_)) => Budget::Source,
            (Slot::Tables | Slot::Autofind | Slot::Background, _) | (_, Message::Tick) => {
                return futures::future::ready(Err(Failure::new(FailureKind::Refused))).boxed();
            }
            _ => Budget::Interactive,
        };
        self.0.task_of(row.id.clone(), budget, deadline, move |inner, job| {
            let mut data = serde_json::Map::new();
            for name in inner.manifest.permissions.iter().filter_map(|grant| grant.strip_prefix("read.")) {
                if inputs.as_ref().is_none_or(|names| names.iter().any(|n| n == name))
                    && let Some(value) = topics.get(name)
                {
                    data.insert(name.to_owned(), value.clone());
                }
            }
            let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_secs());
            let mut input = json!({"item":item,"message":message,"state":&*state,"now":now});
            input["topics"] = Value::Object(data);
            if let Message::Work(_) = message {
                return inner.invoke(input, &locale, job, |done: Done| {
                    ensure!(size(&done.data)? <= STATE, "data past {STATE} bytes");
                    Ok(Reply { state: done.data, ..Reply::default() })
                });
            }
            inner.invoke(input, &locale, job, |answer: Answer| answer.import(slot, &inner.manifest.permissions, &message, state))
        })
    }
}

impl visits::Rule for Plugin {
    fn current(&self) -> bool {
        self.0.life.live()
    }

    fn decide(&self, locale: model::Locale, observations: Vec<Observation>) -> BoxFuture<'static, Option<Vec<Verdict>>> {
        // Leave room for dispatch before the native 100 ms fallback.
        let deadline = Instant::now() + Duration::from_millis(85);
        self.0
            .task(Budget::Rule, deadline, move |inner, job| {
                ensure!(observations.len() <= visits::MAX_BATCH, "too many observations");
                let input = json!({"kind":"autofind","observations":observations});
                inner.invoke(input, &locale, job, |answers: Vec<Verdict>| {
                    ensure!(answers.len() == observations.len(), "verdict count");
                    for (answer, observation) in answers.iter().zip(&observations) {
                        if let Verdict::When { within, dwell_ms } = answer {
                            ensure!(
                                *within > 0. && *within <= f64::from(observation.within) && *dwell_ms <= 60_000,
                                "verdict outside visit"
                            );
                        }
                    }
                    Ok(answers)
                })
            })
            .map(Result::ok)
            .boxed()
    }
}

impl Inner {
    pub fn invoke<W: DeserializeOwned, T>(
        &self,
        input: Value,
        locale: &model::Locale,
        job: &Call,
        import: impl FnOnce(W) -> Result<T>,
    ) -> Result<T> {
        let request = wire::Request {
            call: wire::Call::Extension { input },
            locale: crate::manifest::closest(&self.manifest.locales, locale).to_owned(),
            settings: self.settings.clone(),
        };
        let net: Option<Net> = match job.budget.limits().reach {
            Reach::Nothing => None,
            Reach::Own => Some(Arc::new(|_, _, _| Err(wire::Error::new(wire::ErrorKind::Refused, "no network here: ask for work")))),
            Reach::Network => Some(job.net(self.net.clone())),
        };
        let call = net.map(|net| self.storage.begin(net, self.assets.clone()));
        let service = match &call {
            Some(call) => call.service(),
            None => Arc::new(|_: &[u8], _| Err(wire::Error::new(wire::ErrorKind::Refused, "not available"))) as runtime::Service,
        };
        let answer = self.runtime.invoke::<W>(&request, job.budget, job.deadline.clone(), service)?;
        let reply = import(answer).map_err(invalid)?;
        if let Some(call) = call {
            self.life
                .commit(|| {
                    job.check()?;
                    self.storage.commit(call)
                })
                .ok_or_else(|| Failure::new(FailureKind::Refused))??;
        }
        Ok(reply)
    }

    pub async fn fetch_table(self: &Arc<Self>, url: &str) -> Result<Vec<u8>, Failure> {
        let url = url.to_owned();
        let deadline = Instant::now() + Duration::from_secs(60);
        self.task(Budget::Source, deadline, move |inner, job| {
            ensure!(inner.scope.media(&url).is_some(), "not approved for download");
            job.net(inner.net.clone())(&url, ImportKind::MAX_BYTES as u64, deadline.saturating_duration_since(Instant::now()))
                .map_err(runtime::guest)
        })
        .await
    }
}
