//! The bridge's thread: what waits for the page, what waits for an answer, and the browser while either does.

use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{Arc, mpsc::SyncSender},
    time::{Duration, Instant},
};

use anyhow::{Result, anyhow};
use futures::channel::oneshot;
use model::{Failure, FailureKind};
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use tao::{
    event::{Event, StartCause, WindowEvent},
    event_loop::{ControlFlow, DeviceEventFilter, EventLoopBuilder, EventLoopProxy, EventLoopWindowTarget},
    platform::windows::EventLoopBuilderExtWindows,
};

use super::{Answer, Challenge, Cmd, Job, Request, Response, offline, webview::Browser};
use crate::texts::{PROBE_FAILED, PROBE_OK, text};

/// The requests the page has, by their call's id: who waits, and until when.
type Pending = Arc<Mutex<HashMap<u64, (oneshot::Sender<Result<Response>>, Instant)>>>;

// A running WebView2 commits ~65 MB across its processes, so it runs only around requests.
const IDLE: Duration = Duration::from_secs(30);
// Longer than JS's 120 s fetch timeout plus 15 s probe, so only a dead/wedged renderer triggers it.
const REQUEST_TIMEOUT: Duration = Duration::from_secs(150);
// Long enough for a person to click Cloudflare's box.
const CHALLENGE_TIMEOUT: Duration = Duration::from_secs(120);

struct Bridge {
    data_dir: PathBuf,
    proxy: EventLoopProxy<Cmd>,
    browser: Option<Browser>,
    /// What waits for the page to load.
    queue: Vec<Job>,
    pending: Pending,
    challenge: Option<(Challenge, Instant)>,
    next_id: u64,
    /// The browser was needed by then: it closes `IDLE` later.
    used: Instant,
}

pub(super) fn run(data_dir: PathBuf, started: SyncSender<EventLoopProxy<Cmd>>) {
    let event_loop = EventLoopBuilder::<Cmd>::with_user_event().with_any_thread(true).with_dpi_aware(false).build();
    // tao registers raw input for the whole process, and then Windows skips the `keyhook` hook
    // while Impulse is in front.
    event_loop.set_device_event_filter(DeviceEventFilter::Always);
    let mut bridge = Bridge::new(data_dir, event_loop.create_proxy());
    let _ = started.send(bridge.proxy.clone());
    event_loop.run(move |event, target, flow| {
        match event {
            Event::UserEvent(cmd) => bridge.take(cmd, target),
            // Closed by the user: the sign-in waits no longer.
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => {
                bridge.end_challenge(Err(offline("the check's window was closed")));
            }
            Event::NewEvents(StartCause::ResumeTimeReached { .. }) => bridge.wake(),
            _ => {}
        }
        bridge.send();
        *flow = bridge.wake_at().map_or(ControlFlow::Wait, ControlFlow::WaitUntil);
    });
}

impl Bridge {
    fn new(data_dir: PathBuf, proxy: EventLoopProxy<Cmd>) -> Self {
        Self {
            data_dir,
            proxy,
            browser: None,
            queue: Vec::new(),
            pending: Pending::default(),
            challenge: None,
            next_id: 0,
            used: Instant::now(),
        }
    }

    fn take(&mut self, cmd: Cmd, target: &EventLoopWindowTarget<Cmd>) {
        match cmd {
            Cmd::Ask(job) => self.ask(job, target),
            Cmd::Ready => {
                if let Some(browser) = &mut self.browser {
                    browser.ready = true;
                }
            }
            Cmd::Answer(answer) => self.answer(answer),
            Cmd::Left(id) => self.leave(id),
            Cmd::Died => self.close("WebView2 lost the bridge page"),
            // Nothing of its owner's runs on; a later owner's request makes a browser again.
            Cmd::Close => self.close("the bridge closed"),
        }
    }

    fn ask(&mut self, job: Job, target: &EventLoopWindowTarget<Cmd>) {
        let loading = self.browser.as_ref().is_some_and(|browser| !browser.ready);
        if self.browser.is_none() {
            match self.start(target) {
                Ok(browser) => self.browser = Some(browser),
                // A marked error (no runtime) keeps its mark; any other start failure reads as no connection.
                Err(e) => return job.fail(if e.downcast_ref::<Failure>().is_some() { e } else { offline(&format!("{e:#}")) }),
            }
        }
        // After the start, as its retries can outlast the idle time; a page still loading keeps its deadline.
        if !loading {
            self.used = Instant::now();
        }
        self.queue.push(job);
    }

    fn start(&self, target: &EventLoopWindowTarget<Cmd>) -> Result<Browser> {
        let (proxy, died, pending) = (self.proxy.clone(), self.proxy.clone(), self.pending.clone());
        let hear = move |path: &str, body: &[u8]| match path {
            "/ready" => drop(proxy.send_event(Cmd::Ready)),
            "/response" => reply(&pending, body),
            "/challenge" => Answer::parse(body).into_iter().for_each(|answer| drop(proxy.send_event(Cmd::Answer(answer)))),
            _ => {}
        };
        Browser::start(&self.data_dir, target, hear, move || drop(died.send_event(Cmd::Died)))
    }

    /// Hands the loaded page what waited for it.
    fn send(&mut self) {
        let Some(browser) = self.browser.as_ref().filter(|browser| browser.ready) else {
            return;
        };
        for job in self.queue.drain(..) {
            match job {
                Job::Fetch(request, tx) => {
                    self.next_id += 1;
                    let id = self.next_id;
                    self.pending.lock().insert(id, (tx, Instant::now() + REQUEST_TIMEOUT));
                    let sent = serde_json::to_string(&Call { id, request: &request })
                        .is_ok_and(|json| browser.evaluate(&format!("impulse({json})")));
                    if !sent && let Some((tx, _)) = self.pending.lock().remove(&id) {
                        let _ = tx.send(Err(offline("webview dispatch failed")));
                    }
                }
                // A second ask replaces the first: its sender drops, and its asker reads that as no connection.
                Job::Challenge(challenge) if browser.evaluate("impulseChallenge()") => {
                    self.challenge = Some((challenge, Instant::now() + CHALLENGE_TIMEOUT));
                }
                Job::Challenge(_) => job.fail(offline("webview dispatch failed")),
            }
        }
    }

    fn answer(&mut self, answer: Answer) {
        match answer {
            Answer::Click => {
                let Some((challenge, _)) = &mut self.challenge else {
                    return;
                };
                if let Some(browser) = &self.browser {
                    browser.show();
                }
                if let Some(asked) = challenge.asked.take() {
                    asked();
                }
            }
            Answer::Token(token) => self.end_challenge(Ok(token)),
            Answer::Failed(why) => self.end_challenge(Err(offline(&why))),
        }
    }

    fn leave(&mut self, id: u64) {
        self.queue.retain(|job| !matches!(job, Job::Challenge(queued) if queued.id == id));
        if self.challenge.as_ref().is_some_and(|(shown, _)| shown.id == id) {
            self.end_challenge(Err(offline("its asker left")));
        }
    }

    /// The window hides and the challenge's frame goes, so nothing of it runs on.
    fn end_challenge(&mut self, token: Result<String>) {
        if let Some(browser) = &self.browser {
            browser.hide();
            browser.evaluate("impulseChallengeEnd()");
        }
        if let Some((challenge, _)) = self.challenge.take() {
            let _ = challenge.token.send(token);
        }
    }

    /// Fails all that waits and lets the browser go.
    fn close(&mut self, why: &str) {
        for job in self.queue.drain(..) {
            job.fail(offline(why));
        }
        for (_, (tx, _)) in self.pending.lock().drain() {
            let _ = tx.send(Err(offline(why)));
        }
        if let Some((challenge, _)) = self.challenge.take() {
            let _ = challenge.token.send(Err(offline(why)));
        }
        self.browser = None;
    }

    /// Lets an idle browser go, and one that no longer answers.
    fn wake(&mut self) {
        let now = Instant::now();
        let idle = now >= self.used + IDLE;
        // A page that never loaded would hold its queue forever.
        if idle && !self.browser.as_ref().is_some_and(|browser| browser.ready) {
            for job in self.queue.drain(..) {
                job.fail(offline("the bridge page did not load"));
            }
        }
        match self.deadline() {
            // The renderer is dead or stuck, so everything goes again on a new one.
            Some(at) if now >= at => {
                self.close("webview request timed out");
                log::warn!("WebView2 bridge reset after request timeout");
            }
            None if self.queue.is_empty() => {
                if idle {
                    self.browser = None;
                    log::debug!("WebView2 closed while idle");
                }
            }
            _ => self.used = now,
        }
    }

    /// When the first of what the page has is late.
    fn deadline(&self) -> Option<Instant> {
        self.pending.lock().values().map(|(_, at)| *at).chain(self.challenge.as_ref().map(|(_, at)| *at)).min()
    }

    fn wake_at(&self) -> Option<Instant> {
        self.browser.as_ref()?;
        let idle = self.used + IDLE;
        Some(self.deadline().map_or(idle, |at| at.min(idle)))
    }
}

#[derive(Serialize)]
struct Call<'a> {
    id: u64,
    #[serde(flatten)]
    request: &'a Request,
}

#[derive(Deserialize)]
struct Reply {
    id: u64,
    status: Option<u16>,
    body: Option<String>,
    error: Option<String>,
    probe_ok: Option<bool>,
}

fn reply(pending: &Pending, raw: &[u8]) {
    let Ok(reply) = serde_json::from_slice::<Reply>(raw) else {
        return;
    };
    if let Some((tx, _)) = pending.lock().remove(&reply.id) {
        let _ = tx.send(reply.result());
    }
}

impl Reply {
    fn result(self) -> Result<Response> {
        match (self.status, self.error.as_deref()) {
            (Some(status), None) => Ok(Response { status, body: self.body.unwrap_or_default() }),
            // A refusal of the credentials (400 is a wrong login) keeps its status though the body could not be read.
            (Some(status @ (400 | 401 | 403)), Some(_)) => Ok(Response { status, body: String::new() }),
            (Some(status), Some(error)) => Err(offline(&format!("HTTP {status}: could not read the response body ({error})"))),
            (None, error) => Err(failed(error.unwrap_or("browser request failed"), self.probe_ok)),
        }
    }
}

fn failed(error: &str, probe_ok: Option<bool>) -> anyhow::Error {
    let (result, words) = match probe_ok {
        Some(false) => ("origin probe failed (network or browser policy)", PROBE_FAILED),
        Some(true) => ("origin probe succeeded; cause of the original failure unknown", PROBE_OK),
        None => return offline(&format!("fetch failed: {error}")),
    };
    anyhow!("fetch failed: {error}; {result}").context(Failure::new(FailureKind::Offline).saying(text(words)))
}

#[derive(Deserialize)]
struct Message {
    r#type: String,
    token: Option<String>,
}

impl Answer {
    /// The page's message; one that says nothing new (rendered, expired) is `None`.
    fn parse(raw: &[u8]) -> Option<Self> {
        let Message { r#type, token } = serde_json::from_slice(raw).ok()?;
        match (r#type.as_str(), token) {
            ("TURNSTILE_INTERACTION_NEEDED", _) => Some(Self::Click),
            ("TURNSTILE_SUCCESS", Some(token)) => Some(Self::Token(token)),
            ("TURNSTILE_ERROR" | "TURNSTILE_SCRIPT_ERROR", _) => Some(Self::Failed(format!("Turnstile failed: {}", r#type.to_lowercase()))),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

    use super::*;

    /// A bridge with no browser: what it does with those who wait.
    fn bridge() -> Bridge {
        let event_loop = EventLoopBuilder::<Cmd>::with_user_event().with_any_thread(true).with_dpi_aware(false).build();
        Bridge::new(PathBuf::new(), event_loop.create_proxy())
    }

    fn challenge(id: u64, asked: impl FnOnce() + Send + 'static) -> (Challenge, oneshot::Receiver<Result<String>>) {
        let (token, answered) = oneshot::channel();
        (Challenge { id, token, asked: Some(Box::new(asked)) }, answered)
    }

    fn fetch(url: &str) -> (Job, oneshot::Receiver<Result<Response>>) {
        let (tx, answered) = oneshot::channel();
        (Job::Fetch(Request { method: "GET".into(), url: url.into(), headers: Vec::new(), body: None }, tx), answered)
    }

    fn later() -> Instant {
        Instant::now() + Duration::from_secs(60)
    }

    #[test]
    fn a_challenge_tells_of_a_click_once_and_ends_with_its_token() {
        let mut bridge = bridge();
        let clicks = Arc::new(AtomicU32::new(0));
        let told = clicks.clone();
        let (shown, mut answered) = challenge(1, move || {
            told.fetch_add(1, Relaxed);
        });
        bridge.challenge = Some((shown, later()));
        bridge.answer(Answer::Click);
        bridge.answer(Answer::Click);
        assert_eq!(clicks.load(Relaxed), 1);
        assert!(answered.try_recv().unwrap().is_none(), "a click is not the answer");
        bridge.answer(Answer::Token("t".into()));
        assert_eq!(answered.try_recv().unwrap().unwrap().unwrap(), "t");
        assert!(bridge.challenge.is_none());
        bridge.answer(Answer::Click);
    }

    #[test]
    fn a_challenge_ends_only_for_its_own_asker_shown_or_queued() {
        let mut bridge = bridge();
        let (shown, _shown) = challenge(1, || ());
        let (queued, _queued) = challenge(2, || ());
        let (job, _job) = fetch("a");
        bridge.challenge = Some((shown, later()));
        bridge.queue.extend([Job::Challenge(queued), job]);
        bridge.leave(2);
        assert!(bridge.challenge.is_some() && matches!(bridge.queue[..], [Job::Fetch(..)]));
        bridge.leave(1);
        assert!(bridge.challenge.is_none());
    }

    #[test]
    fn a_late_answer_fails_all_that_waits() {
        let mut bridge = bridge();
        let (shown, mut challenged) = challenge(1, || ());
        let (tx, mut answered) = oneshot::channel();
        let (job, mut queued) = fetch("a");
        bridge.challenge = Some((shown, later()));
        bridge.pending.lock().insert(1, (tx, later()));
        bridge.queue.push(job);
        bridge.wake();
        assert!(answered.try_recv().unwrap().is_none(), "nobody is late yet");
        bridge.pending.lock().values_mut().for_each(|(_, at)| *at = Instant::now());
        bridge.wake();
        assert!(answered.try_recv().unwrap().unwrap().is_err());
        assert!(queued.try_recv().unwrap().unwrap().is_err());
        assert!(challenged.try_recv().unwrap().unwrap().is_err());
        assert!(bridge.queue.is_empty() && bridge.deadline().is_none());
    }

    #[test]
    fn a_page_that_never_loads_fails_its_queue_once_idle() {
        let mut bridge = bridge();
        let (job, mut queued) = fetch("a");
        bridge.queue.push(job);
        bridge.wake();
        assert!(queued.try_recv().unwrap().is_none(), "it may still load");
        bridge.used = Instant::now().checked_sub(IDLE).unwrap();
        bridge.wake();
        assert!(queued.try_recv().unwrap().unwrap().is_err());
    }

    fn failure(json: &str) -> Failure {
        let reply: Reply = serde_json::from_str(json).unwrap();
        Failure::from(reply.result().err().expect("an error reply"))
    }

    #[test]
    fn a_body_read_error_keeps_the_status() {
        let got = failure(r#"{"id":1,"status":502,"error":"TypeError","body":"private"}"#);
        assert_eq!(got.kind, FailureKind::Offline);
        assert_eq!(got.detail, "Offline: HTTP 502: could not read the response body (TypeError)");
    }

    #[test]
    fn a_refusal_keeps_its_status_without_its_body() {
        for status in [400, 401, 403] {
            let reply: Reply = serde_json::from_str(&format!(r#"{{"id":1,"status":{status},"error":"TypeError"}}"#)).unwrap();
            let res = reply.result().unwrap();
            assert_eq!(res.status, status);
        }
    }

    #[test]
    fn the_turnstile_page_is_heard_for_a_click_a_token_or_a_failure_only() {
        let hear = |json: &str| Answer::parse(json.as_bytes());
        assert!(matches!(hear(r#"{"type":"TURNSTILE_INTERACTION_NEEDED"}"#), Some(Answer::Click)));
        assert!(matches!(hear(r#"{"type":"TURNSTILE_SUCCESS","token":"t"}"#), Some(Answer::Token(token)) if token == "t"));
        assert!(matches!(hear(r#"{"type":"TURNSTILE_SCRIPT_ERROR"}"#), Some(Answer::Failed(_))));
        assert!(hear(r#"{"type":"TURNSTILE_SUCCESS"}"#).is_none(), "a success without a token");
        assert!(hear(r#"{"type":"TURNSTILE_RENDERED"}"#).is_none() && hear("not json").is_none());
    }

    #[test]
    fn a_request_without_a_reply_is_worded_by_the_probe() {
        let not_reached = failure(r#"{"id":1,"error":"TypeError","probe_ok":false}"#);
        let reached = failure(r#"{"id":1,"error":"TypeError","probe_ok":true}"#);
        let unprobed = failure(r#"{"id":1,"error":"timed out"}"#);
        assert!([&not_reached, &reached, &unprobed].iter().all(|failure| failure.kind == FailureKind::Offline));
        assert_eq!((not_reached.message, reached.message, unprobed.message), (Some(text(PROBE_FAILED)), Some(text(PROBE_OK)), None));
        assert!(not_reached.detail.contains("origin probe failed"), "{}", not_reached.detail);
        assert!(reached.detail.contains("cause of the original failure unknown"), "{}", reached.detail);
    }
}
