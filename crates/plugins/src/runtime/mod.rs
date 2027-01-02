//! One call into a plugin: a fresh instance with its limits, the host's imports, the reply read back. Blocking: run it
//! off the UI thread. Past a limit of its own a call fails as `Refused`, out of time or steps as `Offline`; `fault` tells
//! whose doing it was.

mod budget;
mod host;
mod instance;
mod module;
mod stop;
#[cfg(test)]
mod tests;

use std::{
    borrow::Cow,
    sync::{Arc, OnceLock},
    time::{Duration, Instant},
};

use anyhow::{Result, anyhow, ensure};
use model::{Failure, FailureKind, SourceId};
use parking_lot::Mutex;
use sdk::wire::{self, ErrorKind, HttpRequest, Reply};
use serde::{Deserialize, de::DeserializeOwned};

use crate::refused;
use budget::{ANSWER, Limits};
pub use budget::{Budget, Deadline, Reach};
use host::Host;
use module::{Code, QUICKJS};
use stop::Stop;
pub use stop::fault;

#[cfg(test)]
const DEADLINE: Duration = Duration::from_secs(60);
const LINE: usize = 1 << 10;

/// A GET for the guest, or for a download: the body of a 2xx answer (at most the byte limit) within the time left, or
/// the error it sees. Arguments: the URL, the byte limit, the time left.
pub type Net = Arc<dyn Fn(&str, u64, Duration) -> Result<Vec<u8>, wire::Error> + Send + Sync>;

/// What a guest's `host` import reaches: its request as it wrote it (JSON) and the time left, to the raw answer.
pub type Service = Arc<dyn Fn(&[u8], Duration) -> Result<Vec<u8>, wire::Error> + Send + Sync>;

/// A plugin's module, compiled once; every call gets its own instance.
pub struct Plugin {
    source: SourceId,
    /// A script's is the engine's, taken by its first call.
    code: OnceLock<Arc<Code>>,
    /// What the engine reads before the request: the script and a NUL. Empty for a module.
    script: Vec<u8>,
}

/// Check the guest's version inside the same metered sandbox, before replacing a working install.
pub fn check(wasm: &[u8]) -> Result<()> {
    let code = Code::new(wasm).map_err(refused)?;
    let source = SourceId::new("inspect").expect("valid id");
    instance::run(&code, inspection(source, Budget::Interactive.limits()), [&[], &[]])?;
    Ok(())
}

fn inspection(source: SourceId, limits: Limits) -> Host {
    let denied: Service = Arc::new(|_, _| Err(wire::Error::new(ErrorKind::Refused, "inspection")));
    Host::new(source, limits, Instant::now() + Duration::from_secs(2), denied)
}

pub fn check_script(source: SourceId, script: &[u8]) -> Result<()> {
    let plugin = Plugin::javascript(source.clone(), script)?;
    let reply = instance::run(plugin.code()?, inspection(source, Budget::Interactive.limits().script()), [&plugin.script, &[]])?;
    match serde_json::from_slice::<Reply<bool>>(&reply)? {
        Reply::Ok(_) => Ok(()),
        Reply::Error(error) => Err(refused(anyhow!("{}", line(error.message.as_bytes())))),
    }
}

impl Plugin {
    pub fn new(source: SourceId, wasm: &[u8]) -> Result<Self> {
        let code = Code::new(wasm).map_err(refused)?;
        Ok(Self { source, code: Arc::new(code).into(), script: Vec::new() })
    }

    /// A plugin of one JavaScript file.
    pub fn javascript(source: SourceId, script: &[u8]) -> Result<Self> {
        if script.contains(&0) || std::str::from_utf8(script).is_err() {
            return Err(refused(anyhow!("the script is not UTF-8 text")));
        }
        Ok(Self { source, code: OnceLock::new(), script: [script, &[0]].concat() })
    }

    /// The script's text; empty for a module.
    pub fn text(&self) -> &str {
        std::str::from_utf8(self.script.strip_suffix(&[0]).unwrap_or_default()).unwrap_or_default()
    }

    /// Asks the guest as a source, which reaches `net` and nothing else; its reply, decoded.
    #[cfg(test)]
    pub fn call<T: DeserializeOwned>(&self, request: &wire::Request, net: Net) -> Result<T> {
        self.invoke(request, Budget::Source, Instant::now() + DEADLINE, http(net))
    }

    /// Asks the guest within `budget`, until `deadline`: a wait before this call counts. Its reply, decoded.
    pub fn invoke<T: DeserializeOwned>(
        &self,
        request: &wire::Request,
        budget: Budget,
        deadline: impl Into<Deadline>,
        service: Service,
    ) -> Result<T> {
        let escaped = Arc::new(Mutex::new(None::<wire::Error>));
        let service = if self.script.is_empty() || budget.limits().reach == Reach::Nothing {
            service
        } else {
            let last = escaped.clone();
            Arc::new(move |request: &[u8], left| service(request, left).inspect_err(|e| *last.lock() = Some(e.clone()))) as Service
        };
        match self.run(request, budget, deadline.into(), service)? {
            Reply::Ok(value) => Ok(value),
            Reply::Error(error) if self.script.is_empty() => Err(guest(error)),
            // A script throws the service's own error on; any other exception is its fault.
            Reply::Error(error) => match escaped.lock().take().filter(|cause| error.message.contains(&cause.message)) {
                Some(cause) => Err(guest(cause)),
                None => Err(Stop::Fault(line(error.message.as_bytes()).into_owned()).into()),
            },
        }
    }

    fn run<T: DeserializeOwned>(&self, request: &wire::Request, budget: Budget, deadline: Deadline, service: Service) -> Result<Reply<T>> {
        let request = serde_json::to_vec(request)?;
        let len = self.script.len() + request.len();
        ensure!(len <= ANSWER, "a request of {len} bytes, past {ANSWER}");
        let code = self.code()?;
        let limits = if self.script.is_empty() { budget.limits() } else { budget.limits().script() };
        let host = Host::new(self.source.clone(), limits, deadline, service);
        let reply = instance::run(code, host, [&self.script, &request])?;
        serde_json::from_slice(&reply)
            .map_err(|e| Stop::Fault(format!("a reply that does not read: {}", line(e.to_string().as_bytes()))).into())
    }

    fn code(&self) -> Result<&Code> {
        if let Some(code) = self.code.get() {
            return Ok(code);
        }
        let engine = QUICKJS.get()?;
        Ok(self.code.get_or_init(|| engine))
    }
}

/// What a source may ask: a GET.
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
enum Asked {
    Http(HttpRequest),
    #[serde(other)]
    Unknown,
}

pub fn http(net: Net) -> Service {
    Arc::new(move |request, left| match serde_json::from_slice(request) {
        Ok(Asked::Http(request)) => net(&request.url, ANSWER as u64, left),
        Ok(Asked::Unknown) => Err(wire::Error::new(ErrorKind::Unsupported, "not served")),
        Err(e) => Err(wire::Error::new(ErrorKind::Internal, format!("request: {e}"))),
    })
}

/// A guest's or the network's error as the app words it: the kind is the `Failure`'s.
pub fn guest(error: wire::Error) -> anyhow::Error {
    let kind = match error.kind {
        ErrorKind::NotFound => FailureKind::NotFound,
        ErrorKind::Offline => FailureKind::Offline,
        ErrorKind::Refused => FailureKind::Refused,
        ErrorKind::Unsupported => FailureKind::Unsupported,
        ErrorKind::Internal => FailureKind::Internal,
    };
    anyhow!("{}", line(error.message.as_bytes())).context(Failure::new(kind))
}

/// `error` as the guest sees it: what `guest` takes back.
pub fn guest_error(error: anyhow::Error) -> wire::Error {
    let failure = Failure::from(error);
    let kind = match failure.kind {
        FailureKind::NotFound => ErrorKind::NotFound,
        FailureKind::Refused => ErrorKind::Refused,
        _ => ErrorKind::Internal,
    };
    wire::Error::new(kind, line(failure.detail.as_bytes()))
}

/// A guest's text as one bounded log line.
pub fn line(text: &[u8]) -> Cow<'_, str> {
    let text = String::from_utf8_lossy(&text[..text.len().min(LINE)]);
    if text.contains(model::unseen) { text.replace(model::unseen, " ").into() } else { text }
}
