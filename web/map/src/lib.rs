#![cfg(target_arch = "wasm32")]

use std::{borrow::Cow, cell::Cell, rc::Rc};

use gpui::{AppContext, Application, ApplicationHandle, TaskExt, WindowOptions};
use gpui_platform_web::{CanvasFontFallback, WebBackendPreference, WebPlatform};
use map_view::{Stage, Stats, Tile};
use wasm_bindgen::{JsCast, prelude::*};
use wasm_bindgen_futures::JsFuture;

thread_local! {
    static APP: Cell<Option<ApplicationHandle>> = const { Cell::new(None) };
    static STATS: Rc<Cell<Stats>> = Rc::default();
}

#[wasm_bindgen]
pub fn stats() -> String {
    STATS.with(|stats| serde_json::to_string(&stats.get()).unwrap())
}

async fn fetch(tile: Tile) -> Option<Vec<u8>> {
    let url = format!("/map/tiles/{}", tile.filename());
    let result = JsFuture::from(web_sys::window()?.fetch_with_str(&url)).await.ok()?;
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
    let app = Application::with_platform(Rc::new(platform)).run_embedded(move |cx| {
        cx.text_system()
            .add_fonts(vec![
                Cow::Borrowed(include_bytes!("../../../crates/shell/assets/fonts/Exo2-SemiBold.ttf")),
                Cow::Borrowed(include_bytes!("../../../../tweak-ui/vendor/gpui/assets/fonts/ibm-plex-sans/IBMPlexSans-Regular.ttf")),
            ])
            .expect("bundled map fonts");
        cx.open_window(WindowOptions::default(), move |_, cx| {
            cx.new(|cx| Stage::new(whole, |tile| Box::pin(fetch(tile)), STATS.with(Clone::clone), cx))
        })
        .detach_and_log_err(cx);
        cx.activate(true);
    });
    APP.set(Some(app));
}
