use std::{borrow::Cow, cell::OnceCell, rc::Rc};

use gpui::{Application, ApplicationHandle, Context, Entity, TaskExt, WeakEntity, Window, WindowOptions, div, prelude::*, px};
use gpui_platform_web::{CanvasFontFallback, WebBackendPreference, WebPlatform};
use map_view::{Stage, Stats, Tile};
use tweak_ui::{
    Role,
    widgets::{self, Press, Size, Variant, WidgetAssets, button},
};
use wasm_bindgen::{JsCast, prelude::*};
use wasm_bindgen_futures::JsFuture;

use crate::mods::{Mods, Session};

thread_local! {
    static APP: OnceCell<ApplicationHandle> = const { OnceCell::new() };
    static ROOT: OnceCell<WeakEntity<Probe>> = const { OnceCell::new() };
}

fn active<T>(read: impl FnOnce(&Screen, &gpui::App) -> Option<T>) -> Option<T> {
    APP.with(|app| {
        app.get()?.update(|cx| {
            let root = ROOT.with(|root| root.get()?.upgrade())?;
            read(&root.read(cx).screen, cx)
        })
    })
}

#[wasm_bindgen]
pub fn stats() -> String {
    let stats: Stats = active(|screen, cx| match screen {
        Screen::Map(stage) => Some(stage.read(cx).stats()),
        Screen::Mods(_) => None,
    })
    .unwrap_or_default();
    serde_json::to_string(&stats).unwrap()
}

#[wasm_bindgen]
pub fn mods_stats() -> Option<String> {
    active(|screen, cx| match screen {
        Screen::Mods(mods) => Some(mods.read(cx).stats(cx)),
        Screen::Map(_) => None,
    })
}

struct Request(web_sys::AbortController);

impl Drop for Request {
    fn drop(&mut self) {
        self.0.abort();
    }
}

async fn fetch(tile: Tile) -> Option<Vec<u8>> {
    let request = Request(web_sys::AbortController::new().ok()?);
    let init = web_sys::RequestInit::new();
    init.set_signal(Some(&request.0.signal()));
    let url = format!("/map/tiles/{}", tile.filename());
    let result = JsFuture::from(web_sys::window()?.fetch_with_str_and_init(&url, &init)).await.ok()?;
    let response = result.dyn_into::<web_sys::Response>().ok()?;
    if !response.ok() {
        return None;
    }
    let bytes = JsFuture::from(response.array_buffer().ok()?).await.ok()?;
    Some(js_sys::Uint8Array::new(&bytes).to_vec())
}

enum Screen {
    Map(Entity<Stage>),
    Mods(Entity<Mods>),
}

struct Probe {
    screen: Screen,
    saved: Option<Session>,
    whole: bool,
    count: usize,
}

fn signal(name: &str) {
    let event = web_sys::Event::new(name).unwrap();
    let _ = web_sys::window().unwrap().dispatch_event(&event);
}

impl Probe {
    fn map(whole: bool, cx: &mut Context<Self>) -> Screen {
        let stage = cx.new(|cx| Stage::new(whole, |tile| Box::pin(fetch(tile)), cx));
        cx.subscribe(&stage, |_, _, _: &map_view::TilesSettled, _| signal("probe-tiles")).detach();
        Screen::Map(stage)
    }

    fn switch(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        window.blur(cx);
        self.screen = match &self.screen {
            Screen::Map(stage) => {
                stage.update(cx, |stage, _| stage.leave(window));
                let session = self.saved.take().unwrap_or_else(|| Session::new(self.count));
                Screen::Mods(cx.new(|cx| Mods::new(session, window, cx)))
            }
            Screen::Mods(mods) => {
                self.saved = Some(mods.update(cx, |mods, _| mods.leave()));
                Self::map(self.whole, cx)
            }
        };
        cx.notify();
        signal("probe-screen");
    }
}

impl Render for Probe {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (label, content) = match &self.screen {
            Screen::Map(stage) => (env!("overlay-dock-mods"), stage.clone().into_any_element()),
            Screen::Mods(mods) => (env!("panel-map-title"), mods.clone().into_any_element()),
        };
        widgets::navigable(div().size_full().relative()).child(content).child(
            div().absolute().top(px(12.)).right(px(12.)).occlude().child(
                button("switch", label, Variant::Solid, Role::Accent, Size::Lg, cx)
                    .on_press(cx.listener(|root, _, window, cx| root.switch(window, cx))),
            ),
        )
    }
}

#[wasm_bindgen(start)]
pub fn start() {
    console_error_panic_hook::set_once();
    gpui_platform_web::init_logging();
    let query = web_sys::window().unwrap().location().search().unwrap_or_default();
    let flag = |key: &str| query.trim_start_matches('?').split('&').any(|arg| arg == key);
    let backend = if flag("auto") { WebBackendPreference::Auto } else { WebBackendPreference::WebGl };
    let whole = flag("whole");
    let mods = flag("mods");
    let count = if flag("small") { 100 } else { 2000 };
    let platform = WebPlatform::new_with_backend_and_font_fallback(false, backend, CanvasFontFallback::EmojiAndCjk);
    let app = Application::with_platform(Rc::new(platform)).with_assets(WidgetAssets).run_embedded(move |cx| {
        gpui::init(cx);
        cx.text_system()
            .add_fonts(vec![
                Cow::Borrowed(include_bytes!("../../../crates/shell/assets/fonts/Exo2-SemiBold.ttf")),
                Cow::Borrowed(include_bytes!("../../../../tweak-ui/vendor/gpui/assets/fonts/ibm-plex-sans/IBMPlexSans-Regular.ttf")),
            ])
            .expect("bundled probe fonts");
        widgets::bind_keys(cx);
        tweak_ui::look::open(cx, None, None, |_, _| {});
        gpui::open_window(WindowOptions::default(), cx, move |window, cx| {
            cx.new(|cx| {
                let _ = ROOT.with(|root| root.set(cx.weak_entity()));
                let screen =
                    if mods { Screen::Mods(cx.new(|cx| Mods::new(Session::new(count), window, cx))) } else { Probe::map(whole, cx) };
                Probe { screen, saved: None, whole, count }
            })
        })
        .detach_and_log_err(cx);
        cx.activate(true);
    });
    let _ = APP.with(|slot| slot.set(app));
}
