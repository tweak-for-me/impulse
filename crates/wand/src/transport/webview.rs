use std::{
    borrow::Cow,
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, mpsc::SyncSender},
    thread,
    time::{Duration, Instant},
};

use anyhow::{Result, anyhow};
use futures::channel::oneshot;
use model::{Failure, FailureKind};
use serde::{Deserialize, Serialize};
use tao::{
    dpi::{LogicalSize, PhysicalPosition},
    event::{Event, StartCause, WindowEvent},
    event_loop::{ControlFlow, DeviceEventFilter, EventLoopBuilder, EventLoopProxy, EventLoopWindowTarget},
    platform::windows::{EventLoopBuilderExtWindows, WindowBuilderExtWindows},
    window::{Window, WindowBuilder},
};
use url::Url;
use webview2_com::{Error::WindowsError, Microsoft::Web::WebView2::Win32::ICoreWebView2Settings2, take_pwstr};
use windows::core::{HSTRING, Interface, PWSTR};
use wry::{
    NewWindowResponse, WebContext, WebView, WebViewBuilder, WebViewBuilderExtWindows, WebViewExtWindows, http::Response as HttpResponse,
};

use super::{Answer, Asked, BRIDGE, Cmd, Request, Response, TURNSTILE_FRAME, offline};
use crate::{
    binary, install, lock,
    texts::{PROBE_FAILED, PROBE_OK, text},
};

type Pending = Arc<Mutex<HashMap<u64, (oneshot::Sender<Result<Response>>, Instant)>>>;
// The ask's id, its waiter, who hears of a click once, and its deadline.
type Challenge = (u64, oneshot::Sender<Result<String>>, Option<Asked>, Instant);
// Fields drop in order: the WebView closes before its window.
type Bridge = (WebView, WebContext, Window);

// A running WebView2 commits ~65 MB across its processes, so it runs only around requests.
const IDLE: Duration = Duration::from_secs(30);
// Longer than JS's 120 s fetch timeout plus 15 s probe, so only a dead/wedged renderer triggers it.
const REQUEST_TIMEOUT: Duration = Duration::from_secs(150);
// Long enough for a person to click Cloudflare's box.
const CHALLENGE_TIMEOUT: Duration = Duration::from_secs(120);
// wry's defaults, then no GPU process and the network service inside the browser process.
const BROWSER_ARGS: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection \
    --enable-features=NetworkServiceInProcess2 \
    --disable-gpu --disable-software-rasterizer --in-process-gpu";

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

pub(super) fn run(data_dir: &Path, started: SyncSender<EventLoopProxy<Cmd>>) {
    let event_loop = EventLoopBuilder::<Cmd>::with_user_event().with_any_thread(true).with_dpi_aware(false).build();
    let proxy = event_loop.create_proxy();
    let _ = started.send(proxy.clone());
    let pending = Pending::default();
    // tao registers raw input for the whole process, and then Windows skips the `keyhook` hook
    // while Impulse is in front.
    event_loop.set_device_event_filter(DeviceEventFilter::Always);
    let data_dir = data_dir.to_owned();

    let mut bridge: Option<Bridge> = None;
    let mut challenge: Option<Challenge> = None;
    let (mut ready, mut queue, mut next_id, mut last) = (false, Vec::<Cmd>::new(), 0u64, Instant::now());
    event_loop.run(move |event, target, flow| {
        match event {
            Event::UserEvent(Cmd::Ready) => ready = true,
            Event::UserEvent(job @ (Cmd::Fetch(..) | Cmd::Challenge(..))) => {
                let new = bridge.is_none();
                let built = bridge.take().map_or_else(|| build_retrying(&data_dir, target, proxy.clone(), pending.clone()), Ok);
                // After the build, as its retries can outlast the idle time; a page still loading keeps its deadline.
                if new || ready {
                    last = Instant::now();
                }
                match built {
                    Ok(built) => {
                        bridge = Some(built);
                        queue.push(job);
                    }
                    Err(e) => {
                        // A marked error (no runtime) keeps its mark; any other start failure reads as no connection.
                        let e = if e.downcast_ref::<Failure>().is_some() { e } else { offline(&format!("{e:#}")) };
                        job.fail(e);
                    }
                }
            }
            Event::UserEvent(Cmd::Answer(answer)) => {
                if let Some((id, tx, mut asked, at)) = challenge.take() {
                    match answer {
                        Answer::Click => {
                            if let Some((.., window)) = &bridge {
                                show(window);
                            }
                            if let Some(asked) = asked.take() {
                                asked();
                            }
                            challenge = Some((id, tx, asked, at));
                        }
                        Answer::Token(token) => {
                            end(bridge.as_ref());
                            let _ = tx.send(Ok(token));
                        }
                        Answer::Failed(why) => {
                            end(bridge.as_ref());
                            let _ = tx.send(Err(offline(&why)));
                        }
                    }
                }
            }
            Event::UserEvent(Cmd::Left(id)) => {
                queue.retain(|job| !matches!(job, Cmd::Challenge(queued, ..) if *queued == id));
                if challenge.as_ref().is_some_and(|(current, ..)| *current == id) {
                    challenge = None;
                    end(bridge.as_ref());
                }
            }
            // The check's window closed by the user: the sign-in waits no longer.
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => {
                if let Some((_, tx, ..)) = challenge.take() {
                    let _ = tx.send(Err(offline("the check's window was closed")));
                }
                end(bridge.as_ref());
            }
            Event::NewEvents(StartCause::ResumeTimeReached { .. }) => {
                let now = Instant::now();
                let idle = now >= last + IDLE;
                // A page that never loaded would hold its queue forever.
                if !ready && idle {
                    for job in queue.drain(..) {
                        job.fail(offline("the bridge page did not load"));
                    }
                }
                // A request past its deadline: the renderer is dead or stuck, so everything goes again on a new one.
                let late = lock(&pending).values().any(|(_, at)| now >= *at) || challenge.as_ref().is_some_and(|(.., at)| now >= *at);
                if late {
                    fail_all(&mut queue, &pending, &mut challenge, "webview request timed out");
                    (bridge, ready) = (None, false);
                    log::warn!("WebView2 bridge reset after request timeout");
                } else if !queue.is_empty() || !lock(&pending).is_empty() || challenge.is_some() {
                    last = now;
                } else if idle {
                    (bridge, ready) = (None, false);
                    log::debug!("WebView2 closed while idle");
                }
            }
            _ => {}
        }
        *flow = match bridge {
            Some(_) => {
                let deadline = lock(&pending).values().map(|(_, at)| *at).chain(challenge.as_ref().map(|(.., at)| *at)).min();
                let until = deadline.map_or(last + IDLE, |at| at.min(last + IDLE));
                ControlFlow::WaitUntil(until)
            }
            None => ControlFlow::Wait,
        };
        let Some((webview, ..)) = bridge.as_ref().filter(|_| ready) else {
            return;
        };
        for job in queue.drain(..) {
            match job {
                Cmd::Fetch(request, tx) => {
                    next_id += 1;
                    lock(&pending).insert(next_id, (tx, Instant::now() + REQUEST_TIMEOUT));
                    let sent = serde_json::to_string(&Call { id: next_id, request: &request })
                        .is_ok_and(|json| webview.evaluate_script(&format!("impulse({json})")).is_ok());
                    if !sent && let Some((tx, _)) = lock(&pending).remove(&next_id) {
                        let _ = tx.send(Err(offline("webview dispatch failed")));
                    }
                }
                // A second ask replaces the first: its sender drops, and its asker reads that as no connection.
                Cmd::Challenge(id, tx, asked) if webview.evaluate_script("impulseChallenge()").is_ok() => {
                    challenge = Some((id, tx, Some(asked), Instant::now() + CHALLENGE_TIMEOUT));
                }
                Cmd::Challenge(_, tx, _) => drop(tx.send(Err(offline("webview dispatch failed")))),
                Cmd::Answer(_) | Cmd::Left(_) | Cmd::Ready => {}
            }
        }
    });
}

fn fail_all(queue: &mut Vec<Cmd>, pending: &Pending, challenge: &mut Option<Challenge>, why: &str) {
    for job in queue.drain(..) {
        job.fail(offline(why));
    }
    for (_, (tx, _)) in lock(pending).drain() {
        let _ = tx.send(Err(offline(why)));
    }
    if let Some((_, tx, ..)) = challenge.take() {
        let _ = tx.send(Err(offline(why)));
    }
}

/// A challenge over: its window hides and its frame goes, so nothing of it runs on.
fn end(bridge: Option<&Bridge>) {
    if let Some((webview, _, window)) = bridge {
        window.set_visible(false);
        let _ = webview.evaluate_script("impulseChallengeEnd()");
    }
}

/// Mid-screen where the cursor is, on top and focused: else it may open behind the app or the game, and the first
/// click would only focus it.
fn show(window: &Window) {
    window.set_inner_size(LogicalSize::new(320., 90.));
    let size = window.outer_size();
    let screen = window.cursor_position().ok().and_then(|at| window.monitor_from_point(at.x, at.y)).or_else(|| window.current_monitor());
    if let Some(screen) = screen {
        let (at, room) = (screen.position(), screen.size());
        let centred = |from: i32, room: u32, size: u32| from + (i64::from(room) - i64::from(size)) as i32 / 2;
        window.set_outer_position(PhysicalPosition::new(centred(at.x, room.width, size.width), centred(at.y, room.height, size.height)));
    }
    window.set_always_on_top(true);
    window.set_visible(true);
    window.set_focus();
}

// After some hard kills WebView2 keeps the profile busy for about 50 s; a clean exit frees it at once.
fn build_retrying(data_dir: &Path, target: &EventLoopWindowTarget<Cmd>, proxy: EventLoopProxy<Cmd>, pending: Pending) -> Result<Bridge> {
    const ERROR_BUSY: i32 = 0x800700AA_u32 as i32;
    let deadline = Instant::now() + Duration::from_secs(90);
    let mut busy = false;
    loop {
        match build(data_dir, target, proxy.clone(), pending.clone()) {
            Err(e)
                if Instant::now() < deadline
                    && matches!(e.downcast_ref(), Some(wry::Error::WebView2Error(WindowsError(w))) if w.code().0 == ERROR_BUSY) =>
            {
                if !busy {
                    log::warn!("WebView2 profile is busy, retrying for up to 90 s");
                    busy = true;
                }
                thread::sleep(Duration::from_secs(1));
            }
            Err(e) => {
                log::error!("WebView2 failed to start: {e:#}");
                // Asked only after a failure: a start that works never needs the runtime's version.
                return Err(match wry::webview_version() {
                    Ok(_) => e,
                    Err(missing) => {
                        log::warn!("WebView2 Runtime not found: {missing}");
                        e.context(Failure::new(FailureKind::NoBrowser))
                    }
                });
            }
            Ok(built) => {
                log::debug!("WebView2 started");
                return Ok(built);
            }
        }
    }
}

// COM: WebViewBuilder::build runs CoInitializeEx(STA) on this thread, and tao skips OLE with drag and drop off.
fn build(data_dir: &Path, target: &EventLoopWindowTarget<Cmd>, proxy: EventLoopProxy<Cmd>, pending: Pending) -> Result<Bridge> {
    let file = bridge_file(data_dir)?;
    // Seen only when Cloudflare asks for a click.
    let window = WindowBuilder::new().with_title("Impulse").with_visible(false).with_drag_and_drop(false).build(target)?;
    let mut context = WebContext::new(Some(data_dir.join(super::PROFILE)));
    let url = Url::from_file_path(file).map_err(|()| anyhow!("data dir is not an absolute path"))?;
    let page = url.clone();
    // Only our page runs here: what it posts is trusted.
    let webview = WebViewBuilder::new_with_web_context(&mut context)
        .with_navigation_handler(move |uri| same_page(&uri, &page))
        .with_new_window_req_handler(|_, _| NewWindowResponse::Deny)
        .with_custom_protocol("impulse".into(), move |_, request| {
            match request.uri().path() {
                "/ready" => drop(proxy.send_event(Cmd::Ready)),
                "/response" => reply(&pending, request.body()),
                "/challenge" => Answer::parse(request.body()).into_iter().for_each(|answer| drop(proxy.send_event(Cmd::Answer(answer)))),
                _ => {}
            }
            HttpResponse::builder().status(204).body(Cow::Borrowed(&[][..])).unwrap()
        })
        .with_initialization_script(TURNSTILE_FRAME)
        .with_additional_browser_args(BROWSER_ARGS)
        .build(&window)?;
    if let Err(e) = name_wand(&webview) {
        log::warn!("bridge User-Agent not set, signing in may fail: {e}");
    }
    webview.load_url(url.as_str())?;
    Ok((webview, context, window))
}

// Named by its content and never rewritten: some machines deny replacing a file there. Checked on every build, so
// a removed page comes back.
fn bridge_file(data_dir: &Path) -> Result<PathBuf> {
    let file = data_dir.join(format!("bridge-{}.html", &binary::sha256(BRIDGE.as_bytes())[..16]));
    if !file.exists() {
        disk::replace(&file, BRIDGE.as_bytes())?;
        for old in fs::read_dir(data_dir).into_iter().flatten().flatten().map(|entry| entry.path()) {
            let name = old.file_name().unwrap_or_default().to_string_lossy();
            if name.starts_with("bridge") && name.ends_with(".html") && old != file {
                let _ = fs::remove_file(&old);
            }
        }
    }
    Ok(file)
}

fn same_page(uri: &str, page: &Url) -> bool {
    Url::parse(uri).is_ok_and(|uri| uri.scheme() == "file" && uri.path().eq_ignore_ascii_case(page.path()))
}

fn name_wand(webview: &WebView) -> windows::core::Result<()> {
    // SAFETY: the WebView was built on this thread and outlives the call.
    let settings = unsafe { webview.webview().Settings() }?.cast::<ICoreWebView2Settings2>()?;
    let mut agent = PWSTR::null();
    // SAFETY: WebView2 allocates the string, `take_pwstr` frees it.
    unsafe { settings.UserAgent(&mut agent) }?;
    let agent = HSTRING::from(format!("{} {}", take_pwstr(agent), install::user_agent()));
    // SAFETY: as for `Settings`.
    unsafe { settings.SetUserAgent(&agent) }
}

fn failed(error: &str, probe_ok: Option<bool>) -> anyhow::Error {
    let (result, words) = match probe_ok {
        Some(false) => ("origin probe failed (network or browser policy)", PROBE_FAILED),
        Some(true) => ("origin probe succeeded; cause of the original failure unknown", PROBE_OK),
        None => return offline(&format!("fetch failed: {error}")),
    };
    anyhow!("fetch failed: {error}; {result}").context(Failure::new(FailureKind::Offline).saying(text(words)))
}

fn reply(pending: &Pending, raw: &[u8]) {
    let Ok(reply) = serde_json::from_slice::<Reply>(raw) else {
        return;
    };
    if let Some((tx, _)) = lock(pending).remove(&reply.id) {
        let _ = tx.send(reply.result());
    }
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

#[cfg(test)]
mod tests {
    use super::*;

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
    fn the_bridge_navigates_only_to_its_own_page() {
        let page = Url::parse("file:///C:/Users/a/bridge.html").unwrap();
        assert!(same_page("file:///C:/Users/a/bridge.html", &page) && same_page("file:///c:/Users/a/bridge.html", &page));
        assert!(!same_page("https://example.com/", &page) && !same_page("file:///C:/Users/a/other.html", &page));
    }

    #[test]
    fn the_bridge_page_is_named_by_its_content_and_older_pages_go() {
        let dir = std::env::temp_dir().join(format!("impulse-bridge-page-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        for old in ["bridge.html", "bridge-0.html", "session.bin"] {
            fs::write(dir.join(old), b"old").unwrap();
        }
        let file = bridge_file(&dir).unwrap();
        assert_eq!((bridge_file(&dir).unwrap(), fs::read_to_string(&file).unwrap()), (file.clone(), BRIDGE.to_owned()));
        let mut names: Vec<_> = fs::read_dir(&dir).unwrap().map(|entry| entry.unwrap().file_name()).collect();
        names.sort();
        assert_eq!(names, [file.file_name().unwrap().to_owned(), "session.bin".into()]);
        fs::remove_dir_all(dir).unwrap();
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
