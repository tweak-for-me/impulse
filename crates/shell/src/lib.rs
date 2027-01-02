//! Impulse's window: `Root` draws the page (`page/`) and the open map over it. Each folder is a slice with its
//! model entities and their views; the page composes them.

mod about;
mod account;
mod agreements;
mod automation;
mod cheats;
mod crash;
mod discovery;
mod drop;
mod engines;
mod first_run;
mod help;
mod home;
mod hotkeys;
mod input;
mod library;
mod log_view;
mod map;
mod overlay;
mod page;
mod panels;
mod placement;
mod plugins;
mod remote;
mod resources;
mod root;
mod run;
mod search;
mod settings;
mod setup;
mod sounds;
mod sources;
mod sync;
mod systray;
mod trainer;
mod ui;
mod uninstall;
mod update;

use std::{path::Path, sync::Arc};

use client::{Load, Registry, locales::UserFont, media::Media, storage::Paths};
use gpui_kit::{App, Window};
use overlay_window::HWND;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

pub use page::Provided;
pub use placement::restore as window_placement;
pub use remote::Serve;
pub use root::Root;
pub use run::{Elevation, HandOver, Hosted, Intent, Pending};
pub use settings::PrefsFile;
pub use sync::CloudSync;
pub use ui::assets::Assets;

pub fn init(data_dir: &Path, registry: Arc<Registry>, fonts: Vec<UserFont>, cx: &mut App) {
    crash::install();
    let paths = Paths::new(data_dir);
    ui::fonts::init(fonts, cx);
    tweak_ui::widgets::bind_keys(cx);
    let cache = Media::Pictures.dir(&paths);
    cx.set_http_client(Arc::new(ui::art::CdnClient { cache, registry: registry.clone() }));
    ui::art::Router::set(registry, cx);
    log_view::bind_keys(cx);
    map::bind_keys(cx);
    overlay::bind_keys(cx);
}

fn hwnd(window: &Window) -> Option<HWND> {
    match HasWindowHandle::window_handle(window).map(|handle| handle.as_raw()) {
        Ok(RawWindowHandle::Win32(handle)) => Some(HWND(handle.hwnd.get() as _)),
        _ => None,
    }
}
