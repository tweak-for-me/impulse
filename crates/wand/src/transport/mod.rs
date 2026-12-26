mod bridge;
mod webview;

use std::{
    fs,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
        mpsc,
    },
    thread,
};

use anyhow::{Context, Result, anyhow};
use futures::channel::oneshot;
use model::{Failure, FailureKind};
use parking_lot::Mutex;
use serde::Serialize;
use tao::event_loop::EventLoopProxy;

const BRIDGE: &str = include_str!("bridge.html");
// Runs in every frame the bridge opens, and acts in one.
const TURNSTILE_FRAME: &str = include_str!("turnstile.js");
// The browser's profile; WebView2 holds it while it runs, so it is cleared before the next start.
pub(super) const PROFILE: &str = "webview";
const CLEAR: &str = "webview.clear";

/// The browser profile's size, and whether it is to be cleared at the next start (blocking).
pub fn profile(data_dir: &Path) -> (u64, bool) {
    (disk::size(&data_dir.join(PROFILE)), data_dir.join(CLEAR).exists())
}

pub fn clear_profile_on_start(data_dir: &Path) {
    if let Err(e) = disk::replace(&data_dir.join(CLEAR), &[]) {
        log::warn!("browser profile not marked for clearing: {e}");
    }
}

#[derive(Serialize)]
pub struct Request {
    pub method: String,
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: Option<String>,
}

pub struct Response {
    pub status: u16,
    pub body: String,
}

enum Cmd {
    Ask(Job),
    Answer(Answer),
    /// The asker of this challenge is gone: the challenge ends if it is still that one's, queued or shown.
    Left(u64),
    Ready,
    /// The browser lost its page: no answer comes.
    Died,
    /// Its owner is done (`Transport::close`).
    Close,
}

/// What needs the page.
enum Job {
    Fetch(Request, oneshot::Sender<Result<Response>>),
    Challenge(Challenge),
}

struct Challenge {
    id: u64,
    token: oneshot::Sender<Result<String>>,
    /// Told once Cloudflare asks for a click, as the window shows.
    asked: Option<Box<dyn FnOnce() + Send>>,
}

/// What WeMod's Turnstile page said to the bridge.
enum Answer {
    /// Cloudflare wants a click: the window shows.
    Click,
    Token(String),
    Failed(String),
}

impl Job {
    fn fail(self, why: anyhow::Error) {
        match self {
            Self::Fetch(_, tx) => drop(tx.send(Err(why))),
            Self::Challenge(challenge) => drop(challenge.token.send(Err(why))),
        }
    }
}

/// The bridge's thread, one per process once made: tao's `run` ends only with the process, and each event loop leaves
/// a thread behind.
static SHARED: Mutex<Option<EventLoopProxy<Cmd>>> = Mutex::new(None);

#[derive(Clone)]
pub struct Transport {
    proxy: EventLoopProxy<Cmd>,
    /// Set by `close`; held while a request is sent, so none of this owner's follows its `Close`.
    closed: Arc<Mutex<bool>>,
}

impl Transport {
    /// A handle on the process's bridge, started by the first (blocking until it is up).
    pub fn shared(data_dir: PathBuf) -> Result<Self> {
        let mut shared = SHARED.lock();
        let proxy = match &*shared {
            Some(proxy) => proxy.clone(),
            None => shared.insert(start(data_dir)?).clone(),
        };
        Ok(Self::of(proxy))
    }

    /// A bridge of its own, apart from the shared one.
    #[cfg(test)]
    pub fn spawn(data_dir: PathBuf) -> Result<Self> {
        Ok(Self::of(start(data_dir)?))
    }

    fn of(proxy: EventLoopProxy<Cmd>) -> Self {
        Self { proxy, closed: Arc::default() }
    }

    /// Its owner is done: its requests fail from now on, and the bridge lets its browser go with what waits on it.
    pub fn close(&self) {
        let mut closed = self.closed.lock();
        *closed = true;
        let _ = self.proxy.send_event(Cmd::Close);
    }

    fn send(&self, cmd: Cmd) -> Result<()> {
        let closed = self.closed.lock();
        if *closed {
            return Err(offline("transport is closed"));
        }
        self.proxy.send_event(cmd).map_err(|_| offline("transport is closed"))
    }

    pub async fn fetch(&self, request: Request) -> Result<Response> {
        let (tx, rx) = oneshot::channel();
        self.send(Cmd::Ask(Job::Fetch(request, tx)))?;
        rx.await.map_err(|_| offline("transport dropped the request"))?
    }

    /// A Cloudflare Turnstile token, which a sign-in needs from a browser: WeMod's own page runs the widget,
    /// unseen unless it asks for a click; then a small window shows and `asked` is told. Dropping the future ends it.
    pub async fn challenge(&self, asked: impl FnOnce() + Send + 'static) -> Result<String> {
        static ASKS: AtomicU64 = AtomicU64::new(0);
        let id = ASKS.fetch_add(1, Ordering::Relaxed);
        let (token, rx) = oneshot::channel();
        self.send(Cmd::Ask(Job::Challenge(Challenge { id, token, asked: Some(Box::new(asked)) })))?;
        let _leave = Leave(self.proxy.clone(), id);
        rx.await.map_err(|_| offline("transport dropped the request"))?
    }
}

/// Starts the bridge's thread (blocking until it is up).
fn start(data_dir: PathBuf) -> Result<EventLoopProxy<Cmd>> {
    fs::create_dir_all(&data_dir).context("create data dir")?;
    if data_dir.join(CLEAR).exists() {
        let profile = data_dir.join(PROFILE);
        // The marker stays while the profile does: after a hard kill WebView2 can hold it a while.
        match fs::remove_dir_all(&profile) {
            Err(e) if profile.exists() => log::warn!("bridge profile not cleared, tried again next start: {e}"),
            _ => drop(fs::remove_file(data_dir.join(CLEAR))),
        }
    }
    if agent::wine() {
        crate::browser::lend_ui_font();
        crate::browser::use_shared(&data_dir);
    }
    let (started, wait) = mpsc::sync_channel(0);
    thread::Builder::new()
        .name("impulse-transport".into())
        .spawn(move || bridge::run(data_dir, started))
        .context("start transport thread")?;
    wait.recv().context("transport thread exited")
}

struct Leave(EventLoopProxy<Cmd>, u64);

impl Drop for Leave {
    fn drop(&mut self) {
        let _ = self.0.send_event(Cmd::Left(self.1));
    }
}

/// A request the bridge could not make: the UI words it as no connection.
fn offline(why: &str) -> anyhow::Error {
    anyhow!("{why}").context(Failure::new(FailureKind::Offline))
}

#[cfg(test)]
mod tests {
    use std::{
        io::{Read, Write},
        net::TcpListener,
        process::Command,
        time::Duration,
    };

    use super::*;

    /// Answers the first GET; a connection opened ahead and left idle is skipped.
    fn answer(listener: &TcpListener) {
        for mut stream in listener.incoming().flatten() {
            stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
            let mut head = [0; 4096];
            if stream.read(&mut head).is_ok_and(|n| head[..n].starts_with(b"GET / ")) {
                let ok = "HTTP/1.1 200 OK\r\nAccess-Control-Allow-Origin: *\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok";
                return stream.write_all(ok.as_bytes()).unwrap();
            }
        }
    }

    /// Needs WebView2: installed, or a fixed runtime's folder in `WEBVIEW2_BROWSER_EXECUTABLE_FOLDER` (Wine too).
    #[tokio::test]
    #[ignore = "starts WebView2"]
    async fn a_local_request_goes_through_the_bridge() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/", listener.local_addr().unwrap());
        let server = thread::spawn(move || answer(&listener));
        let dir = std::env::temp_dir().join(format!("impulse-bridge-local-{}", std::process::id()));
        let request = Request { method: "GET".into(), url, headers: Vec::new(), body: None };
        let response = Transport::spawn(dir).unwrap().fetch(request).await.unwrap();
        server.join().unwrap();
        assert_eq!((response.status, response.body.as_str()), (200, "ok"));
    }

    /// Needs WebView2, as the one above. Kills the page's process of this test's own browser.
    #[tokio::test]
    #[ignore = "starts WebView2"]
    async fn a_dead_page_fails_its_request_at_once_and_the_next_gets_a_new_one() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/", listener.local_addr().unwrap());
        let name = format!("impulse-bridge-dead-{}", std::process::id());
        let transport = Transport::spawn(std::env::temp_dir().join(&name)).unwrap();
        let server = thread::spawn(move || {
            // The page has sent its request, which gets no answer.
            let _held = listener.accept().unwrap();
            let kill = format!(
                "Get-CimInstance Win32_Process -Filter \"Name='msedgewebview2.exe'\" | \
                 Where-Object {{ $_.CommandLine -like '*{name}*' -and $_.CommandLine -like '*--type=renderer*' }} | \
                 ForEach-Object {{ Stop-Process -Force -Id $_.ProcessId }}"
            );
            assert!(Command::new("powershell").args(["-NoProfile", "-Command", &kill]).status().unwrap().success());
            answer(&listener);
        });
        let get = || transport.fetch(Request { method: "GET".into(), url: url.clone(), headers: Vec::new(), body: None });
        let failed = tokio::time::timeout(Duration::from_secs(30), get()).await.expect("long before the request's own timeout");
        assert!(failed.is_err_and(|e| format!("{e:#}").contains("lost the bridge page")));
        assert_eq!(get().await.unwrap().status, 200);
        server.join().unwrap();
    }

    #[tokio::test]
    #[ignore = "reaches api.wemod.com"]
    async fn the_token_endpoint_answers_the_bridge() {
        let dir = std::env::temp_dir().join(format!("impulse-bridge-test-{}", std::process::id()));
        let request = Request {
            method: "POST".into(),
            url: "https://api.wemod.com/auth/token".into(),
            headers: vec![("Content-Type".into(), "application/x-www-form-urlencoded".into())],
            body: Some("grant_type=tiny_code&code=fake&client_id=overlay".into()),
        };
        let response = Transport::spawn(dir).unwrap().fetch(request).await.unwrap();
        assert_eq!(response.status, 400);
        assert!(response.body.contains("`code`"), "the 400 is not about the code");
    }

    #[tokio::test]
    #[ignore = "reaches wemod.com and Cloudflare; a small window shows if Cloudflare asks for a click"]
    async fn a_browser_yields_a_turnstile_token() {
        let dir = std::env::temp_dir().join(format!("impulse-challenge-test-{}", std::process::id()));
        let token = Transport::spawn(dir).unwrap().challenge(|| println!("Cloudflare asks for a click")).await.unwrap();
        assert!(!token.is_empty());
        println!("turnstile token: {} chars", token.len());
    }
}
