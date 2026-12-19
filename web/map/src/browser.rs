use std::{borrow::Cow, cell::OnceCell, rc::Rc};

use gpui::{Application, ApplicationHandle, Context, Rgba, TaskExt, WeakEntity, WindowOptions, prelude::*};
use gpui_platform_web::{CanvasFontFallback, WebBackendPreference, WebPlatform};
use map_view::{MarkerPalette, Stage, Tile};
use tweak_ui::{
    tokens,
    widgets::{self, WidgetAssets},
};
use wasm_bindgen::{JsCast, prelude::*};
use wasm_bindgen_futures::JsFuture;

use crate::drawer::{HEIGHT, Probe};

thread_local! {
    static APP: OnceCell<ApplicationHandle> = const { OnceCell::new() };
    static ROOT: OnceCell<WeakEntity<Probe>> = const { OnceCell::new() };
}

fn active<T>(run: impl FnOnce(&mut Probe, &mut Context<Probe>) -> T) -> Option<T> {
    APP.with(|app| {
        app.get()?.update(|cx| {
            let root = ROOT.with(|root| root.get()?.upgrade())?;
            Some(root.update(cx, run))
        })
    })
}

#[wasm_bindgen]
pub fn stats() -> String {
    active(|root, cx| root.stats(cx)).unwrap_or_else(|| "{}".into())
}

#[wasm_bindgen]
pub fn dismiss() -> bool {
    active(|root, cx| root.dismiss(cx)).unwrap_or(false)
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

#[wasm_bindgen(start)]
pub fn start() {
    console_error_panic_hook::set_once();
    gpui_platform_web::init_logging();
    let query = web_sys::window().unwrap().location().search().unwrap_or_default();
    let flag = |key: &str| query.trim_start_matches('?').split('&').any(|arg| arg == key);
    let backend = if flag("auto") { WebBackendPreference::Auto } else { WebBackendPreference::WebGl };
    let whole = flag("whole");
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
        gpui::open_window(WindowOptions::default(), cx, move |_, cx| {
            cx.new(|cx| {
                let _ = ROOT.with(|root| root.set(cx.weak_entity()));
                let tk = tokens(cx);
                let rgb = |color: gpui::Hsla| u32::from(Rgba::from(color)) >> 8;
                let (base, text) = (rgb(tk.stage.base), rgb(tk.color.text_1));
                let (dark, light) = if tk.dark { (base, text) } else { (text, base) };
                let palette = MarkerPalette { dark, light, accent: rgb(tk.color.accent.base) };
                let stage = cx.new(|cx| Stage::new(whole, |tile| Box::pin(fetch(tile)), palette, HEIGHT, cx));
                Probe::new(stage, cx)
            })
        })
        .detach_and_log_err(cx);
        cx.activate(true);
    });
    let _ = APP.with(|slot| slot.set(app));
}
