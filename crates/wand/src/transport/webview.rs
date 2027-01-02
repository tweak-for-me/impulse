//! The bridge's browser: a hidden WebView2 on our own page, seen only when Cloudflare asks for a click.

use std::{
    borrow::Cow,
    env, fs,
    path::{Path, PathBuf},
    thread,
    time::{Duration, Instant},
};

use anyhow::{Result, anyhow};
use model::{Failure, FailureKind};
use tao::{
    dpi::{LogicalSize, PhysicalPosition},
    event_loop::EventLoopWindowTarget,
    platform::windows::WindowBuilderExtWindows,
    window::{Window, WindowBuilder},
};
use url::Url;
use webview2_com::{
    Error::WindowsError,
    Microsoft::Web::WebView2::Win32::{
        COREWEBVIEW2_PROCESS_FAILED_KIND, COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED,
        COREWEBVIEW2_PROCESS_FAILED_KIND_FRAME_RENDER_PROCESS_EXITED, COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED,
        ICoreWebView2ProcessFailedEventArgs2, ICoreWebView2Settings2,
    },
    ProcessFailedEventHandler, take_pwstr,
};
use windows::core::{HSTRING, Interface, PWSTR};
use wry::{
    NewWindowResponse, WebContext, WebView, WebViewBuilder, WebViewBuilderExtWindows, WebViewExtWindows, http::Response as HttpResponse,
};

use super::{BRIDGE, Cmd, PROFILE, TURNSTILE_FRAME};
use crate::{binary, install};

// wry's defaults, then no GPU process and the network service inside the browser process.
const BROWSER_ARGS: &str = "--enable-features=NetworkServiceInProcess2 --disable-gpu --disable-software-rasterizer --in-process-gpu";
const FEATURES_OFF: &str = "msWebOOUI,msPdfOOUI,msSmartScreenProtection";
// Wine's DirectComposition is a stub, and WebView2's software compositing through it crashes the browser (159).
const WINE_FEATURES_OFF: &str = ",ForceSWDCompWhenDCompFallbackRequired";
// Wine enforces none of the sandbox's limits, and started beside a game in a second Steam Linux Runtime container the
// broker cannot set its sandboxed children up: each dies at once and no page loads.
const WINE_ARGS: &str = " --no-sandbox";
/// What WebView2 would read arguments from, were they not the app's.
const EXTRA_ARGS: &str = "WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS";

/// How long a busy profile is waited for.
const BUSY: Duration = Duration::from_secs(90);

// Fields drop in order: the WebView closes before its window.
pub(super) struct Browser {
    webview: WebView,
    _context: WebContext,
    window: Window,
    /// The page has loaded: it takes calls.
    pub ready: bool,
}

impl Browser {
    /// `hear(path, body)`: what the page posts. `died`: the page is gone, with what it had. After some hard kills WebView2
    /// keeps the profile busy for about 50 s; a clean exit frees it at once.
    pub fn start(
        data_dir: &Path,
        target: &EventLoopWindowTarget<Cmd>,
        hear: impl Fn(&str, &[u8]) + Clone + Send + Sync + 'static,
        died: impl Fn() + Clone + 'static,
    ) -> Result<Self> {
        let deadline = Instant::now() + BUSY;
        let mut waiting = false;
        loop {
            let e = match build(data_dir, target, hear.clone(), died.clone()) {
                Ok(browser) => {
                    log::debug!("WebView2 started");
                    return Ok(browser);
                }
                Err(e) => e,
            };
            if !is_busy(&e) || Instant::now() >= deadline {
                log::error!("WebView2 failed to start: {e:#}");
                return Err(explained(e));
            }
            if !waiting {
                log::warn!("WebView2 profile is busy, retrying for up to {} s", BUSY.as_secs());
                waiting = true;
            }
            thread::sleep(Duration::from_secs(1));
        }
    }

    /// Whether the page took the script.
    pub fn evaluate(&self, script: &str) -> bool {
        self.webview.evaluate_script(script).is_ok()
    }

    /// Mid-screen where the cursor is, on top and focused: else it may open behind the app or the game, and the first
    /// click would only focus it.
    pub fn show(&self) {
        let window = &self.window;
        window.set_inner_size(LogicalSize::new(320., 90.));
        let size = window.outer_size();
        let screen =
            window.cursor_position().ok().and_then(|at| window.monitor_from_point(at.x, at.y)).or_else(|| window.current_monitor());
        if let Some(screen) = screen {
            let (at, room) = (screen.position(), screen.size());
            let centred = |from: i32, room: u32, size: u32| from + (i64::from(room) - i64::from(size)) as i32 / 2;
            window
                .set_outer_position(PhysicalPosition::new(centred(at.x, room.width, size.width), centred(at.y, room.height, size.height)));
        }
        window.set_always_on_top(true);
        window.set_visible(true);
        window.set_focus();
    }

    pub fn hide(&self) {
        self.window.set_visible(false);
    }
}

/// Whether another browser still holds the profile.
fn is_busy(e: &anyhow::Error) -> bool {
    const ERROR_BUSY: i32 = 0x800700AA_u32 as i32;
    matches!(e.downcast_ref(), Some(wry::Error::WebView2Error(WindowsError(e))) if e.code().0 == ERROR_BUSY)
}

/// `e` of a start, told apart when the runtime is missing. Asked only after a failure: a start that works never needs the
/// runtime's version.
fn explained(e: anyhow::Error) -> anyhow::Error {
    let Err(missing) = wry::webview_version() else { return e };
    log::warn!("WebView2 Runtime not found: {missing}");
    e.context(Failure::new(FailureKind::NoBrowser))
}

// COM: WebViewBuilder::build runs CoInitializeEx(STA) on this thread, and tao skips OLE with drag and drop off.
fn build(
    data_dir: &Path,
    target: &EventLoopWindowTarget<Cmd>,
    hear: impl Fn(&str, &[u8]) + Send + Sync + 'static,
    died: impl Fn() + 'static,
) -> Result<Browser> {
    let file = bridge_file(data_dir)?;
    let window = WindowBuilder::new().with_title("Impulse").with_visible(false).with_drag_and_drop(false).build(target)?;
    let mut context = WebContext::new(Some(data_dir.join(PROFILE)));
    let url = Url::from_file_path(file).map_err(|()| anyhow!("data dir is not an absolute path"))?;
    let page = url.clone();
    // Only our page runs here: what it posts is trusted.
    let webview = WebViewBuilder::new_with_web_context(&mut context)
        .with_navigation_handler(move |uri| same_page(&uri, &page))
        .with_new_window_req_handler(|_, _| NewWindowResponse::Deny)
        .with_custom_protocol("impulse".into(), move |_, request| {
            hear(request.uri().path(), request.body());
            HttpResponse::builder().status(204).body(Cow::Borrowed(&[][..])).unwrap()
        })
        .with_initialization_script(TURNSTILE_FRAME)
        .with_additional_browser_args(browser_args())
        .build(&window)?;
    if let Err(e) = name_wand(&webview) {
        log::warn!("bridge User-Agent not set, signing in may fail: {e}");
    }
    if let Err(e) = watch(&webview, died) {
        log::warn!("a crash of the bridge page will not be seen: {e}");
    }
    webview.load_url(url.as_str())?;
    Ok(Browser { webview, _context: context, window, ready: false })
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

// One `--disable-features`: Chromium keeps only the last.
fn browser_args() -> String {
    let (off, args) = if agent::wine() { (WINE_FEATURES_OFF, WINE_ARGS) } else { ("", "") };
    // WebView2 drops its own variable for the arguments an app sets: under Wine, where it is the way to try one, it
    // comes after ours.
    let extra = env::var(EXTRA_ARGS).ok().filter(|_| agent::wine()).map(|extra| format!(" {extra}")).unwrap_or_default();
    format!("--disable-features={FEATURES_OFF}{off} {BROWSER_ARGS}{args}{extra}")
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

/// Runs `died` when the page or its challenge's frame loses its process. The other kinds WebView2 replaces itself.
fn watch(webview: &WebView, died: impl Fn() + 'static) -> windows::core::Result<()> {
    let heard = ProcessFailedEventHandler::create(Box::new(move |_, failed| {
        let Some(failed) = failed else { return Ok(()) };
        let (mut kind, mut code) = (COREWEBVIEW2_PROCESS_FAILED_KIND::default(), 0);
        // SAFETY: WebView2 passes live arguments and writes one value to each address.
        unsafe {
            failed.ProcessFailedKind(&mut kind)?;
            _ = failed.cast::<ICoreWebView2ProcessFailedEventArgs2>().and_then(|failed| failed.ExitCode(&mut code));
        }
        log::warn!("a WebView2 process failed: kind {}, exit code {code:#x}", kind.0);
        if matches!(
            kind,
            COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED
                | COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED
                | COREWEBVIEW2_PROCESS_FAILED_KIND_FRAME_RENDER_PROCESS_EXITED
        ) {
            died();
        }
        Ok(())
    }));
    // SAFETY: as for `Settings`; the handler lives as long as the WebView.
    unsafe { webview.webview().add_ProcessFailed(&heard, &mut 0) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn webview2s_own_variable_follows_our_arguments_under_wine_only() {
        // SAFETY: no other test reads or writes this variable.
        unsafe { env::set_var(EXTRA_ARGS, "--trial-flag") };
        let args = browser_args();
        // SAFETY: as above.
        unsafe { env::remove_var(EXTRA_ARGS) };
        assert_eq!(args.ends_with(" --trial-flag"), agent::wine(), "{args}");
    }

    #[test]
    fn the_bridge_navigates_only_to_its_own_page() {
        let page = Url::parse("file:///C:/Users/a/bridge.html").unwrap();
        assert!(same_page("file:///C:/Users/a/bridge.html", &page) && same_page("file:///c:/Users/a/bridge.html", &page));
        assert!(!same_page("https://example.com/", &page) && !same_page("file:///C:/Users/a/other.html", &page));
    }

    #[test]
    fn the_bridge_page_is_named_by_its_content_and_older_pages_go() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        for old in ["bridge.html", "bridge-0.html", "session.bin"] {
            fs::write(dir.join(old), b"old").unwrap();
        }
        let file = bridge_file(dir).unwrap();
        assert_eq!((bridge_file(dir).unwrap(), fs::read_to_string(&file).unwrap()), (file.clone(), BRIDGE.to_owned()));
        let mut names: Vec<_> = fs::read_dir(dir).unwrap().map(|entry| entry.unwrap().file_name()).collect();
        names.sort();
        assert_eq!(names, [file.file_name().unwrap().to_owned(), "session.bin".into()]);
    }
}
