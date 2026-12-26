//! What is drawn behind the panels: the stage, a picture's or a video's file and how much of it shows.

use std::{path::Path, sync::Arc};

use gpui_kit::{App, Context, Div, Entity, SharedString, Window, div, prelude::*, px};
use tweak_theme::{BLUR, Choices, FPS, Knobs, Stage};
use tweak_ui::{
    Role, Text, tokens,
    widgets::{Anchored, Dropdown, MenuEvent, Press, Size, Variant, button, clipped},
};

use super::rows::{Named, item};
use crate::{
    settings::{Setting, Settings, SettingsView, view::Menu},
    ui::{
        input::{Pick, ask_paths},
        key,
        select::select_face,
        text::t,
    },
};

pub(super) const LOOK_STAGE: Setting = Setting::new(key::LOOK_STAGE, key::LOOK_STAGE_HINT).under(key::LOOK_SURFACE);
const LOOK_MEDIA: Setting = Setting::bare(key::LOOK_MEDIA);
const LOOK_FPS: Setting = Setting::new(key::LOOK_FPS, key::LOOK_FPS_HINT);
const LOOK_BLUR: Setting = Setting::new(key::LOOK_BLUR, key::LOOK_BLUR_HINT);
const LOOK_DIM: Setting = Setting::new(key::LOOK_DIM, key::LOOK_DIM_HINT);

impl SettingsView {
    pub(super) fn stage_menu(&self, current: Stage, cx: &mut Context<Self>) -> Dropdown {
        let at = Stage::ALL.iter().position(|&stage| stage == current).unwrap_or(0);
        let labels: Vec<SharedString> = Stage::KEYS.iter().map(|&label| t(cx, label)).collect();
        let (settings, view) = (self.settings.clone(), cx.weak_entity());
        let on_event = move |event, _: &mut Window, cx: &mut App| {
            if let MenuEvent::Pick(at) = event {
                settings.update(cx, |settings, cx| settings.tweak(|knobs| knobs.set_stage(Stage::ALL[at]), cx));
            }
            view.update(cx, |view, cx| {
                view.menu = matches!(event, MenuEvent::Open(true)).then_some(Menu::Stage);
                cx.notify();
            })
            .ok();
        };
        Dropdown::new(|label| select_face("look-stage", label, cx).w(px(160.)), t(cx, key::LOOK_STAGE), labels, at, on_event)
            .open(self.menu == Some(Menu::Stage))
    }

    /// An image or video stage's file.
    pub(super) fn file(&self, knobs: &Knobs, cx: &mut Context<Self>) -> Anchored<Div> {
        let file = knobs.media.as_deref().and_then(|path| Path::new(path).file_name()).map(|name| name.to_string_lossy().into_owned());
        let file = file.map_or_else(|| t(cx, key::LOOK_MEDIA_NONE), SharedString::from);
        let settings = self.settings.clone();
        let choose = button("look-media", t(cx, key::LOOK_MEDIA_CHOOSE), Variant::Outline, Role::Neutral, Size::Sm, cx)
            .on_press(move |_, _, cx| choose_media(settings.clone(), cx));
        item(&LOOK_MEDIA, cx).child(
            div()
                .w(px(260.))
                .flex()
                .items_center()
                .gap(tokens(cx).u(1.5))
                .child(clipped("look-media-file", Text::Hint, file).flex_1().min_w_0())
                .child(choose),
        )
    }

    /// The media stage's knobs: the video's frame cap or the picture's blur, and the dim.
    pub(super) fn backdrop(&self, knobs: &Knobs, cx: &mut Context<Self>) -> Vec<Anchored<Div>> {
        let pace = match knobs.stage {
            // Whole frames: the knob takes the rounded value, so the stick snaps to it.
            Stage::Video => self.slider(&LOOK_FPS, knobs.fps, FPS, 0, |k, v| k.fps = v.round(), cx),
            Stage::Artwork => self.slider(&LOOK_BLUR, knobs.art_blur, BLUR, 0, |k, v| k.art_blur = v, cx),
            _ => self.slider(&LOOK_BLUR, knobs.blur, BLUR, 0, |k, v| k.blur = v, cx),
        };
        let dim = match knobs.stage {
            Stage::Artwork => self.slider(&LOOK_DIM, knobs.art_dim, (0., 1.), 2, |k, v| k.art_dim = v, cx),
            _ => self.slider(&LOOK_DIM, knobs.dim, (0., 1.), 2, |k, v| k.dim = v, cx),
        };
        vec![pace, dim]
    }
}

/// A stage's file, from the system's picker.
fn choose_media(settings: Entity<Settings>, cx: &mut App) {
    let chosen = ask_paths(Pick::File, key::LOOK_MEDIA_CHOOSE, None, cx);
    cx.spawn(async move |cx| {
        if let Some(path) = chosen.await.first().and_then(|path| path.to_str()) {
            let path: Arc<str> = path.into();
            cx.update(|cx| settings.update(cx, |settings, cx| settings.tweak(|knobs| knobs.media = Some(path), cx)));
        }
    })
    .detach();
}
