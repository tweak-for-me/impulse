//! The SYNC tab: the account, how the sync stands and what it is doing, what it keeps and the choice of rounds by
//! themselves.

use std::time::Duration;

use client::sync::{Held, Step};
use gpui_kit::{
    AnyElement, App, Context, Div, Entity, IntoElement, Render, SharedString, Task, Window,
    component::{h_flex, v_flex},
    prelude::*,
    px,
};
use i18n::Arg;
use model::FailureKind;
use tweak_ui::{
    Role, Text, tokens,
    widgets::{
        Callout, Press, Progress, Shade, Size, Variant, anchor, button, button_with_icon, callout, clipped, hint, icon, progress, spinner,
        switch, text as drawn, tile, title,
    },
};

use super::{Status, Syncer};
use crate::{
    about::Link,
    settings::{Setting, entry, label, row},
    ui::{
        assets::Icon,
        key, redraw_on,
        text::{sized, t, tf},
    },
};

const MAPS: Setting = Setting::new(key::SYNC_KIND_MAPS, key::SYNC_KIND_MAPS_HINT);
const FILES: Setting = Setting::new(key::SYNC_KIND_FILES, key::SYNC_KIND_FILES_HINT);

pub struct SyncView {
    sync: Entity<Syncer>,
    /// Redraws the age at its next minute while it shows.
    _tick: Task<()>,
}

impl SyncView {
    /// Its settings for the search, in the order drawn.
    pub fn listed() -> Vec<Setting> {
        vec![MAPS, FILES]
    }

    pub fn new(sync: Entity<Syncer>, cx: &mut Context<Self>) -> Self {
        redraw_on(&[&sync], cx);
        Self { sync, _tick: Task::ready(()) }
    }
}

/// "Synced 2 min ago": the age worded to the minute, the hour past an hour.
fn synced(cx: &App, age: Duration) -> SharedString {
    match age.as_secs() / 60 {
        0 => t(cx, key::SYNC_STATE_SYNCED_NOW),
        minutes if minutes < 60 => tf(cx, key::SYNC_STATE_SYNCED_MINUTES, &[("n", Arg::Num(minutes as f64))]),
        minutes => tf(cx, key::SYNC_STATE_SYNCED_HOURS, &[("n", Arg::Num((minutes / 60) as f64))]),
    }
}

/// What a round is doing: asking the store, the map or file it is at, writing.
fn doing(step: Option<Step>, cx: &App) -> SharedString {
    let counted = |key, done: usize, of: usize| tf(cx, key, &[("done", Arg::Num(done as f64)), ("of", Arg::Num(of as f64))]);
    match step {
        Some(Step::Maps { done, of }) => counted(key::SYNC_ABOUT_PROGRESS, done + 1, of),
        Some(Step::Files { done, of }) => counted(key::SYNC_ABOUT_FILES, done, of),
        Some(Step::Writing) => t(cx, key::SYNC_ABOUT_WRITING),
        None => t(cx, key::SYNC_ABOUT_CHECKING),
    }
}

/// Each kind's one color in the bar and the legend.
fn maps_shade(cx: &App) -> Shade {
    Shade::Solid(tokens(cx).color.series[0])
}

fn files_shade(cx: &App) -> Shade {
    Shade::Solid(tokens(cx).color.series[1])
}

impl Render for SyncView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tk = tokens(cx);
        let sync = self.sync.read(cx);
        let (status, email, refused, age) = (sync.status(), sync.email().map(str::to_owned), sync.refused(), sync.age());
        let page = v_flex().gap(tk.u(1.5));
        let Some(email) = email.filter(|_| status != Status::Waiting) else {
            self._tick = Task::ready(());
            return self.disconnected(status, refused, page, cx).into_any_element();
        };
        // The age is worded to the minute: the next minute draws it again, while it shows.
        self._tick = match age.filter(|_| status == Status::Synced) {
            Some(age) => cx.spawn(async move |view, cx| {
                cx.background_executor().timer(Duration::from_secs(61 - age.as_secs() % 60)).await;
                view.update(cx, |_, cx| cx.notify()).ok();
            }),
            None => Task::ready(()),
        };
        let ((held, held_bar), [maps, files, keys]) = (self.held(cx), self.kinds(cx));
        page.child(self.account(email, cx))
            .child(self.state(status, cx))
            .children(self.busy_bar(status, cx))
            .children(self.warning(status, cx))
            .child(held)
            .children(held_bar)
            .child(maps)
            .child(files)
            .child(keys)
            .child(self.auto_row(cx))
            .into_any_element()
    }
}

impl SyncView {
    /// The account: its initial, its address and DISCONNECT.
    fn account(&self, email: String, cx: &Context<Self>) -> Div {
        let tk = tokens(cx);
        let initial = email.chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_default();
        let disconnect = button("sync-disconnect", t(cx, key::SYNC_DISCONNECT), Variant::Ghost, Role::Neutral, Size::Sm, cx)
            .on_press(cx.listener(|view, _, _, cx| view.sync.update(cx, |sync, cx| sync.disconnect(cx))));
        h_flex()
            .gap(tk.u(3.))
            .pb(tk.u(3.))
            .border_b_1()
            .border_color(tk.color.stroke_1)
            .child(tile(Role::Accent, 36., cx).child(drawn(Text::Heading, initial, cx)))
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .child(clipped("sync-address", Text::Body, email).text_color(tk.color.text_1))
                    .child(hint(t(cx, key::SYNC_CONNECTED), cx)),
            )
            .child(disconnect)
    }

    /// How the sync stands, with SYNC NOW, or RECONNECT once Google refused the sign-in.
    fn state(&self, status: Status, cx: &Context<Self>) -> Div {
        let tk = tokens(cx);
        let sync = self.sync.read(cx);
        // A retry that waits for a timer says so only while one runs.
        let auto = sync.auto(cx);
        let either = |by_itself, by_hand| t(cx, if auto { by_itself } else { by_hand });
        let (about, mark) = match status {
            Status::Syncing => (doing(sync.progress(), cx), Role::Info),
            Status::Offline => (either(key::SYNC_ABOUT_OFFLINE, key::SYNC_ABOUT_OFFLINE_MANUAL), Role::Neutral),
            Status::SignedOut | Status::Full => (SharedString::default(), Role::Warning),
            Status::Failed => (either(key::SYNC_ABOUT_FAILED, key::SYNC_ABOUT_FAILED_MANUAL), Role::Danger),
            Status::Unchecked => (either(key::SYNC_ABOUT_PENDING, key::SYNC_ABOUT_UNCHECKED), Role::Neutral),
            _ => (either(key::SYNC_ABOUT_SYNCED, key::SYNC_ABOUT_MANUAL), Role::Accent),
        };
        let name = match sync.age() {
            Some(age) if status == Status::Synced => synced(cx, age),
            _ => status.caption().map(|key| t(cx, key)).unwrap_or_default(),
        };
        let reconnect = status == Status::SignedOut;
        let offer = if reconnect {
            button("sync-now", t(cx, key::SYNC_RECONNECT), Variant::Solid, Role::Accent, Size::Sm, cx)
        } else {
            button_with_icon("sync-now", t(cx, key::SYNC_NOW), Icon::Sync.path(), Variant::Outline, Role::Neutral, Size::Sm, cx)
        };
        h_flex()
            .min_h(px(52.))
            .gap(tk.u(3.))
            .border_b_1()
            .border_color(tk.color.stroke_1)
            .child(Shade::Solid(tk.color.tone(mark).ink).square(8.))
            .child(label(name, about, cx).flex_1().min_w_0())
            .child(offer.on_press_unless(
                status == Status::Syncing,
                cx.listener(move |view, _, _, cx| {
                    view.sync.update(cx, |sync, cx| if reconnect { sync.connect(cx) } else { sync.sync_now(cx) });
                }),
            ))
    }

    /// While a round runs. Reading and writing the store have no end in sight; the maps and the files go one by one.
    fn busy_bar(&self, status: Status, cx: &App) -> Option<Progress> {
        if status != Status::Syncing {
            return None;
        }
        let share = match self.sync.read(cx).progress() {
            Some(Step::Maps { done, of } | Step::Files { done, of }) => Some(done as f32 / of.max(1) as f32),
            _ => None,
        };
        let bar = progress("sync-progress", t(cx, key::SYNC_STATE_SYNCING), share.unwrap_or_default());
        let bar = bar.role(Role::Info).thin().mt(tokens(cx).u(1.));
        Some(if share.is_none() { bar.indeterminate() } else { bar })
    }

    /// Why rounds stop, or why the files wait.
    fn warning(&self, status: Status, cx: &App) -> Option<Callout> {
        let sync = self.sync.read(cx);
        let note = |title, about| callout(Role::Warning, t(cx, title)).description(t(cx, about)).mt(tokens(cx).u(1.5));
        match status {
            Status::SignedOut => Some(note(key::SYNC_SIGNED_OUT_TITLE, key::SYNC_SIGNED_OUT_HINT)),
            Status::Full => Some(note(key::SYNC_FULL_TITLE, key::SYNC_FULL_HINT)),
            _ if sync.no_room() && sync.media(cx) => Some(note(key::SYNC_FULL_TITLE, key::SYNC_FILES_FULL_HINT)),
            _ => None,
        }
    }

    /// What the store holds, of what the account may hold, and a bar of its kinds.
    fn held(&self, cx: &App) -> (Div, Option<Progress>) {
        let tk = tokens(cx);
        let sync = self.sync.read(cx);
        let stored = sync.stored();
        let kept_of = match sync.quota() {
            Some(bytes) => tf(cx, key::SYNC_IN_DRIVE_OF, &[("size", Arg::Str(&sized(cx, bytes)))]),
            None => t(cx, key::SYNC_IN_DRIVE_HINT),
        };
        let total = stored.map(|held| held.maps + held.files);
        let line =
            row(t(cx, key::SYNC_IN_DRIVE), kept_of, cx).mt(tk.u(2.)).border_b_0().children(total.map(|bytes| title(sized(cx, bytes), cx)));
        let bar = stored.map(|held| {
            let share = |bytes: u64| bytes as f32 / (held.maps + held.files).max(1) as f32;
            let parts = [(share(held.maps), maps_shade(cx)), (share(held.files), files_shade(cx))];
            progress("sync-held", t(cx, key::SYNC_IN_DRIVE), 0.).parts(parts).mb(tk.u(1.))
        });
        (line, bar)
    }

    /// The bar's legend: each kind with its size; the maps always go, the pictures and clips and the hotkeys by their switch.
    fn kinds(&self, cx: &App) -> [AnyElement; 3] {
        let sync = self.sync.read(cx);
        let (stored, media, settings) = (sync.stored(), sync.media(cx), sync.settings().clone());
        let size = |bytes: fn(Held) -> u64| stored.map(|held| sized(cx, bytes(held))).unwrap_or_default();
        let (maps_name, maps_about) = MAPS.texts(cx);
        let maps = entry(Some(maps_shade(cx)), maps_name.clone(), maps_about, size(|held| held.maps), cx)
            .child(switch("sync-kind-maps", maps_name, true, cx).disabled(true));
        // Turned on, `Syncer` sends what waits now.
        let (files_name, files_about) = FILES.texts(cx);
        let files_switch = switch("sync-kind-files", files_name.clone(), media, cx).on_press(move |_, _, cx| {
            settings.update(cx, |settings, cx| settings.edit(|prefs| prefs.sync.media = !media, cx));
        });
        let files = entry(Some(files_shade(cx)), files_name, files_about, size(|held| held.files), cx).child(files_switch);
        let (on, settings) = (sync.keys(cx), sync.settings().clone());
        let keys_switch = switch("sync-kind-keys", t(cx, key::SYNC_KIND_KEYS), on, cx).on_press(move |_, _, cx| {
            settings.update(cx, |settings, cx| settings.edit(|prefs| prefs.sync.keys = !on, cx));
        });
        let keys = entry(None, t(cx, key::SYNC_KIND_KEYS), t(cx, key::SYNC_KIND_KEYS_HINT), "".into(), cx).child(keys_switch);
        [anchor(MAPS.anchor(), maps).into_any_element(), anchor(FILES.anchor(), files).into_any_element(), keys.into_any_element()]
    }

    /// Rounds by themselves, or SYNC NOW only.
    fn auto_row(&self, cx: &App) -> Div {
        let sync = self.sync.read(cx);
        let (auto, settings) = (sync.auto(cx), sync.settings().clone());
        row(t(cx, key::SYNC_AUTO), t(cx, key::SYNC_AUTO_HINT), cx).border_b_0().child(
            switch("sync-auto", t(cx, key::SYNC_AUTO), auto, cx).on_press(move |_, _, cx| {
                settings.update(cx, |settings, cx| settings.edit(|prefs| prefs.sync.auto = !auto, cx));
            }),
        )
    }

    /// No account, or the browser has the sign-in: what this is and what it takes, one button.
    fn disconnected(&self, status: Status, refused: Option<FailureKind>, page: Div, cx: &mut Context<Self>) -> Div {
        let tk = tokens(cx);
        let mut card = callout(Role::Accent, t(cx, key::SYNC_TITLE)).glyph(Icon::Cloud.path()).w_full();
        let mut body = v_flex().gap(tk.u(2.)).child(drawn(Text::Hint, t(cx, key::SYNC_INTRO), cx)).when_some(refused, |body, kind| {
            let message = match kind {
                FailureKind::Refused => key::SYNC_REFUSED,
                FailureKind::Offline => key::SYNC_UNREACHABLE,
                _ => key::SYNC_NOT_CONNECTED,
            };
            body.child(hint(t(cx, message), cx).text_color(tk.color.warning.ink))
        });
        if status == Status::Waiting {
            let wait = h_flex().gap(tk.u(2.)).child(spinner(Icon::Sync.path(), 14., tk.color.info.ink, cx)).child(drawn(
                Text::Hint,
                t(cx, key::SYNC_WAITING),
                cx,
            ));
            let again = button("sync-again", t(cx, key::SYNC_OPEN_AGAIN), Variant::Ghost, Role::Neutral, Size::Sm, cx)
                .on_press(cx.listener(|view, _, _, cx| view.sync.update(cx, |sync, cx| sync.reopen(cx))));
            let cancel = button("sync-cancel", t(cx, key::SYNC_CANCEL), Variant::Outline, Role::Neutral, Size::Sm, cx)
                .on_press(cx.listener(|view, _, _, cx| view.sync.update(cx, |sync, cx| sync.cancel(cx))));
            body = body.child(h_flex().flex_wrap().gap(tk.u(2.)).child(wait).child(again).child(cancel));
        } else {
            let connect = button("sync-connect", t(cx, key::SYNC_CONNECT), Variant::Solid, Role::Accent, Size::Sm, cx)
                .child(icon(Icon::External.path(), 12., tk.color.accent.fg))
                .on_press(cx.listener(|view, _, _, cx| view.sync.update(cx, |sync, cx| sync.connect(cx))));
            card = card.action(connect);
        }
        let card = card.body(body).points([
            (Icon::Shield.path(), t(cx, key::SYNC_NOTE_FOLDER)),
            (Icon::Clock.path(), t(cx, key::SYNC_NOTE_NEWEST)),
            (Icon::Unlink.path(), t(cx, key::SYNC_NOTE_DISCONNECT)),
        ]);
        let kind = |shade, setting: Setting| {
            let (name, about) = setting.texts(cx);
            anchor(setting.anchor(), entry(Some(shade), name, about, SharedString::default(), cx))
        };
        page.child(card)
            .child(drawn(Text::Eyebrow, t(cx, key::SYNC_KEPT), cx).text_color(tk.color.text_4).pt(tk.u(2.)))
            .child(kind(maps_shade(cx), MAPS))
            .child(kind(files_shade(cx), FILES).border_b_0())
            .child(
                h_flex().flex_wrap().gap(tk.u(2.)).pt(tk.u(2.)).child(hint(t(cx, key::SYNC_STAYS), cx)).child(
                    button("sync-privacy", t(cx, key::SYNC_PRIVACY), Variant::Link, Role::Accent, Size::Md, cx)
                        .on_press(|_, _, cx| Link::Privacy.open(cx)),
                ),
            )
    }
}
