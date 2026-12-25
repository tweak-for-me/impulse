//! EXPORT PACK: My map as a pack the user names, with their progress when ticked and their views unless unticked,
//! written where they choose.

use std::path::Path;

use client::map::{
    pack::SUFFIX,
    state::{PackCounts, PackInfo, PackShare},
};
use gpui_kit::{
    App, Context, Entity, IntoElement, Render, SharedString, Subscription, Window,
    component::input::{InputEvent, InputState, TextareaState},
    prelude::*,
};
use i18n::Arg;
use model::Ref;
use tweak_ui::{
    Role, Text, tokens,
    widgets::{DialogHandle, checkbox, note, text, text_field, textarea, toast},
};

use super::counts;
use crate::{
    map::board::Board,
    ui::{
        dialog::{Kept, captioned, form, form_buttons, show_at, titled},
        input::{answered, input, relabel, trimmed},
        key, say,
        text::{failed, sized, t, tf},
    },
};

const WIDTH: f32 = 380.;
// What an export shares at first; its size is told for it.
const SHARED: PackShare = PackShare { progress: false, views: true };

pub struct PackExport {
    board: Entity<Board>,
    // The map it opened on, and its name.
    map: Option<Ref>,
    title: String,
    name: Entity<InputState>,
    author: Entity<InputState>,
    description: Entity<TextareaState>,
    share: PackShare,
    counts: PackCounts,
    // The user's views, which go along unless unticked.
    views: usize,
    // Worded once it is known.
    size: Option<SharedString>,
    busy: bool,
    dialog: Option<DialogHandle>,
    _typed: Subscription,
}

impl PackExport {
    /// Opens over the map `board` shows, named `title`.
    pub fn open(board: Entity<Board>, title: String, window: &mut Window, cx: &mut App) {
        let export = cx.new(|cx| Self::new(board, title, window, cx));
        export.update(cx, |export, cx| {
            export.dialog = show_at(&export.name, titled(key::MAP_PACK_EXPORT_TITLE, Some(WIDTH), cx.entity(), cx), window, cx);
        });
    }

    fn new(board: Entity<Board>, title: String, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let (name, labeled) = input(key::MAP_PACK_NAME, window, cx);
        let (author, authored) = input(key::MAP_PACK_AUTHOR, window, cx);
        let description = cx.new(|cx| {
            let mut description = TextareaState::new(window, cx).placeholder(t(cx, key::MAP_PACK_DESCRIPTION));
            description.set_auto_grow(2, 6, cx);
            description
        });
        let described = relabel(&description, key::MAP_PACK_DESCRIPTION, window, cx);
        let typed = cx.subscribe(&name, |_, _, _: &InputEvent, cx| cx.notify());
        let typed = Subscription::join(Subscription::join(typed, labeled), Subscription::join(authored, described));
        let shown = board.read(cx);
        let last = shown.saved.exported().cloned().unwrap_or_default();
        let (map, export) = (shown.id().cloned(), shown.pack(&title, PackInfo::default(), SHARED));
        let (counts, views) = (export.as_ref().map(|export| export.counts).unwrap_or_default(), shown.saved.views().len());
        let size = export.map(|export| shown.pack_size(export));
        let last_name = if last.name.is_empty() { title.clone() } else { last.name };
        name.update(cx, |field, cx| field.set_value(last_name, window, cx));
        author.update(cx, |field, cx| field.set_value(last.author, window, cx));
        description.update(cx, |field, cx| field.set_value(last.description, window, cx));
        if let Some(size) = size {
            cx.spawn(async move |this, cx| {
                let size = size.await;
                this.update(cx, |this, cx| {
                    this.size = Some(tf(cx, key::MAP_PACK_SIZE, &[("size", Arg::Str(&sized(cx, size)))]));
                    cx.notify();
                })
                .ok();
            })
            .detach();
        }
        Self {
            board,
            map,
            title,
            name,
            author,
            description,
            share: SHARED,
            counts,
            views,
            size: None,
            busy: false,
            dialog: None,
            _typed: typed,
        }
    }

    /// Something to share (progress or views alone too), named, on the map it opened on.
    fn ready(&self, cx: &App) -> bool {
        let holds = self.counts != PackCounts::default() || self.share.progress || self.share.views && self.views > 0;
        !self.busy && holds && trimmed(&self.name, cx).is_some() && self.board.read(cx).id() == self.map.as_ref()
    }

    /// Asks where, then writes it there.
    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(name) = trimmed(&self.name, cx).filter(|_| self.ready(cx)) else { return };
        let author = self.author.read(cx).value().trim().to_owned();
        let description = self.description.read(cx).value().trim().to_owned();
        let about = PackInfo { name: name.clone(), author, description, ..PackInfo::default() };
        let Some(map) = self.map.clone() else { return };
        let (title, share) = (self.title.clone(), self.share);
        let asked = cx.prompt_for_new_path(Path::new(""), Some(&format!("{}.{SUFFIX}", file_name(&name))));
        self.busy = true;
        cx.notify();
        cx.spawn_in(window, async move |this, cx| {
            let Some(file) = answered(asked).await else {
                this.update(cx, |this, cx| {
                    this.busy = false;
                    cx.notify();
                })
                .ok();
                return;
            };
            // As picked: the picker asked before a file of that name was replaced.
            let shown = file.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
            let export = |this: &mut Self, cx: &mut Context<Self>| {
                this.board.update(cx, |board, cx| board.export_pack(&map, &title, about, share, file, cx))
            };
            let Ok(written) = this.update(cx, export) else { return };
            let written = written.await;
            this.update_in(cx, |this, window, cx| {
                this.busy = false;
                match written {
                    Ok(()) => {
                        say(toast(t(cx, key::MAP_PACK_SAVED)).description(shown).role(Role::Success), window, cx);
                        this.dialog.close(window, cx);
                    }
                    Err(failure) => say(note(failed(cx, key::MAP_PACK_NOT_SAVED, &failure)).role(Role::Danger), window, cx),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}

/// `name` as a file's: what Windows refuses in one becomes `-`.
fn file_name(name: &str) -> String {
    name.chars().map(|c| if c.is_control() || r#"<>:"/\|?*"#.contains(c) { '-' } else { c }).collect()
}

impl Render for PackExport {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tk = tokens(cx);
        let size = self.size.clone();
        let holds = captioned(key::MAP_PACK_HOLDS, cx)
            .child(text(Text::Body, counts(self.counts, cx), cx))
            .children(size.map(|size| text(Text::Meta, size, cx).text_color(tk.color.text_3)))
            .child(checkbox("map-pack-progress", t(cx, key::MAP_PACK_WITH_PROGRESS), self.share.progress, cx).labelled().on_press(
                cx.listener(|export, _, _, cx| {
                    export.share.progress ^= true;
                    cx.notify();
                }),
            ))
            .when(self.views > 0, |holds| {
                let label = tf(cx, key::MAP_PACK_WITH_VIEWS, &[("count", Arg::Num(self.views as f64))]);
                holds.child(checkbox("map-pack-views", label, self.share.views, cx).labelled().on_press(cx.listener(|export, _, _, cx| {
                    export.share.views ^= true;
                    cx.notify();
                })))
            });
        form(cx)
            .child(captioned(key::MAP_PACK_NAME, cx).child(text_field(&self.name, t(cx, key::MAP_PACK_NAME))))
            .child(captioned(key::MAP_PACK_AUTHOR, cx).child(text_field(&self.author, t(cx, key::MAP_PACK_AUTHOR))))
            .child(captioned(key::MAP_PACK_DESCRIPTION, cx).child(textarea(&self.description, t(cx, key::MAP_PACK_DESCRIPTION), cx)))
            .child(holds)
            .child(form_buttons(&self.dialog, key::MAP_PACK_CANCEL, key::MAP_PACK_SAVE, Self::save, self.ready(cx), cx))
    }
}
