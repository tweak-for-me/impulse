//! The dialog of an import or a replace (`Library::importing`): the source's stages, then what the file holds or why
//! not; a replace's check shows what changes and asks first. A missing part opens the components dialog instead.

mod batch;

use client::{library::ImportInto, trainer::Counts};
use gpui_kit::{
    App, Context, Div, Entity, IntoElement, Render, SharedString, Window,
    component::{h_flex, v_flex},
    div,
    prelude::*,
    px,
};
use i18n::{Arg, Key};
use model::{Draft, Failure, FailureKind, Imported};
use tweak_ui::{
    Role, Text, tokens,
    widgets::{DialogCard, DialogHandle, Press, Size, Variant, button, dialog, icon, progress, spinner, text, toast},
};

use super::SetupNotice;
use crate::{
    library::{Changes, Doing, Done, Importing, Library, LibraryEvent, replace_file},
    trainer::Trainers,
    ui::{
        assets::Icon,
        dialog::{Kept, card, group, headed, row, show},
        key, redraw_on, say,
        text::{sized, t, text as said, tf, why},
    },
};

const WIDTH: f32 = 560.;
/// Names a replace's change lists before "and N more".
const NAMES: usize = 8;

pub(super) struct ImportDialog {
    library: Entity<Library>,
    trainers: Entity<Trainers>,
    setup_notice: Entity<SetupNotice>,
    groups_open: bool,
    dialog: Option<DialogHandle>,
}

impl ImportDialog {
    pub(super) fn new(
        library: Entity<Library>,
        trainers: Entity<Trainers>,
        setup_notice: Entity<SetupNotice>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.subscribe_in(&library, window, |view, _, event: &LibraryEvent, window, cx| match event {
            LibraryEvent::Importing => {
                view.groups_open = false;
                view.open(window, cx);
                cx.notify();
            }
            LibraryEvent::ImportChanged => view.follow(window, cx),
            _ => {}
        })
        .detach();
        // The games a replace serves and the import's name are the list's; the summary counts the sheet once it is in.
        redraw_on(&[&library, &trainers], cx);
        Self { library, trainers, setup_notice, groups_open: false, dialog: None }
    }

    /// Up for the import just begun; one already up shows the newer.
    fn open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.dialog.is_open(cx) {
            return;
        }
        let (view, library) = (cx.entity(), self.library.clone());
        let title =
            if library.read(cx).importing().is_some_and(|i| i.batch.is_some()) { t(cx, key::IMPORT_MANY_TITLE) } else { self.head(cx).0 };
        let opened = dialog(title, move |handle, _, cx| view.read(cx).card(handle, view.clone(), cx))
            .ignore_scrim()
            .on_close(move |_, cx| library.update(cx, |library, cx| library.end_import(cx)));
        self.dialog = show(opened, window, cx);
    }

    /// An end with nothing to show closes it: a missing part opens the components, a replace done says so in a toast.
    fn follow(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (replaced, setup) = match self.library.read(cx).importing().map(|importing| &importing.ended) {
            Some(Some(Ok(Done::Replaced(imported)))) => (Some(imported.name.clone()), false),
            Some(Some(Err(failure))) if failure.kind == FailureKind::SetupNeeded => (None, true),
            Some(_) => return cx.notify(),
            None if self.dialog.is_open(cx) => (None, false),
            None => return,
        };
        self.library.update(cx, |library, cx| library.end_import(cx));
        self.dialog.close(window, cx);
        if setup {
            self.setup_notice.update(cx, |notice, cx| notice.open(window, cx));
        }
        if let Some(name) = replaced {
            say(toast(tf(cx, key::IMPORT_REPLACED, &[("name", Arg::Str(&name))])).role(Role::Success), window, cx);
        }
    }

    fn card(&self, handle: &DialogHandle, view: Entity<Self>, cx: &App) -> DialogCard {
        let (title, tile) = self.head(cx);
        let importing = self.library.read(cx).importing();
        if importing.is_some_and(|i| i.batch.is_some()) {
            let body = v_flex()
                .id("batch-summary")
                .min_h_0()
                .role(gpui_kit::Role::Status)
                .aria_live(gpui_kit::accesskit::Live::Polite)
                .aria_label(title.clone())
                .child(view);
            return headed(title, WIDTH, Some(handle), body, cx);
        }
        let committing = importing.is_some_and(|i| i.committing);
        let card = card(title, (!committing).then_some(handle), view, cx).w(px(WIDTH));
        match tile {
            Some((glyph, role)) => card.tile(glyph, role),
            None => card,
        }
    }

    /// The title, and the tile beside it once it ended.
    fn head(&self, cx: &App) -> (SharedString, Option<(&'static str, Role)>) {
        let Some(importing) = self.library.read(cx).importing() else { return (SharedString::default(), None) };
        if let Some(batch) = &importing.batch {
            let title =
                tf(cx, key::IMPORT_MANY_DONE, &[("count", Arg::Num(batch.files.len() as f64)), ("done", Arg::Num(batch.imported as f64))]);
            return (title, None);
        }
        let name = self.name(importing, cx);
        let named = |key| tf(cx, key, &[("name", Arg::Str(&name))]);
        match (&importing.ended, &importing.doing) {
            (None, Doing::Import { .. }) => (named(key::IMPORT_TITLE), None),
            (None | Some(Ok(Done::Replaced(_))), Doing::Replace(_)) => (named(key::IMPORT_REPLACE_TITLE), None),
            (Some(Ok(Done::Imported { imported, .. })), _) if imported.duplicate => (t(cx, key::IMPORT_MANY_HERE), tile_ok()),
            (Some(Ok(Done::Imported { linked: true, imported, .. })), _) => (named_as(cx, key::LIBRARY_IMPORTED, imported), tile_ok()),
            // Meant for the game, but it was running or gone.
            (Some(Ok(Done::Imported { imported, .. })), Doing::Import { into: ImportInto::Game(_), .. }) => {
                (named_as(cx, key::IMPORT_UNLINKED, imported), tile_ok())
            }
            (Some(Ok(Done::Imported { imported, .. })), _) => (named_as(cx, key::IMPORT_DONE, imported), tile_ok()),
            (Some(Ok(_)), _) => (named(key::IMPORT_REPLACE_TITLE), None),
            (Some(Err(_)), Doing::Import { .. }) => (t(cx, key::IMPORT_FAILED), tile_failed()),
            (Some(Err(_)), Doing::Replace(_)) => (t(cx, key::IMPORT_REPLACE_FAILED), tile_failed()),
        }
    }

    /// The import's name for a replace, else the file's.
    fn name(&self, importing: &Importing, cx: &App) -> String {
        let listed = match &importing.doing {
            Doing::Replace(trainer) => self.library.read(cx).imported(trainer).map(|imported| imported.name.clone()),
            Doing::Import { .. } => None,
        };
        listed.unwrap_or_else(|| importing.name.clone())
    }

    fn close(&self, window: &mut Window, cx: &mut App) {
        self.dialog.close(window, cx);
    }
}

fn named_as(cx: &App, key: Key, imported: &Imported) -> SharedString {
    tf(cx, key, &[("name", Arg::Str(&imported.name))])
}

fn tile_ok() -> Option<(&'static str, Role)> {
    Some((Icon::FileImport.path(), Role::Accent))
}

fn tile_failed() -> Option<(&'static str, Role)> {
    Some((Icon::Close.path(), Role::Danger))
}

impl Render for ImportDialog {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let library = self.library.read(cx);
        let Some(importing) = library.importing() else { return div() };
        if let Some(batch) = &importing.batch {
            return self.many(batch, cx);
        }
        match &importing.ended {
            None | Some(Ok(Done::Replaced(_))) => self.stages(importing, cx),
            Some(Ok(Done::Imported { imported, .. })) => self.summary(importing, imported, cx),
            Some(Ok(Done::Checked(draft, changes))) => self.changes(draft, changes, cx),
            Some(Err(failure)) => self.failed(importing, failure, cx),
        }
    }
}

impl ImportDialog {
    /// Those passed ticked, the last under way; a copy shows how far. A replace going in is past Cancel.
    fn stages(&self, importing: &Importing, cx: &Context<Self>) -> Div {
        let tk = tokens(cx);
        let last = importing.stages.len().saturating_sub(1);
        let rows = importing.stages.iter().enumerate().map(|(at, stage)| {
            let lead = match at == last {
                true => spinner(Icon::Sync.path(), 16., tk.color.tone(Role::Accent).ink, cx).into_any_element(),
                false => icon(Icon::Check.path(), 16., tk.color.success.ink).into_any_element(),
            };
            let detail = stage.detail.as_ref().map(|detail| said(cx, detail));
            let meta = match stage.bytes {
                Some((done, total)) => {
                    let copied =
                        tf(cx, key::IMPORT_COPIED, &[("done", Arg::Str(&sized(cx, done))), ("total", Arg::Str(&sized(cx, total)))]);
                    Some(detail.map_or(copied.clone(), |detail| SharedString::from(format!("{copied} · {detail}"))))
                }
                None => detail,
            };
            let bar = stage.bytes.filter(|_| at == last).map(|(done, total)| {
                progress(("import-copy", at), said(cx, &stage.name), done as f32 / total.max(1) as f32).into_any_element()
            });
            row(lead, said(cx, &stage.name), meta, bar, cx)
        });
        let cancel = (!importing.committing).then(|| {
            foot_button("import-cancel", key::CANCEL, Variant::Outline, Role::Neutral, cx)
                .on_press(cx.listener(|view, _, window, cx| view.close(window, cx)))
        });
        body(cx).child(v_flex().children(rows)).child(foot(cx).children(cancel))
    }

    /// What the file holds, in the rows' words, once the game's sheet of it is in; what it does to a game.
    fn summary(&self, importing: &Importing, imported: &Imported, cx: &Context<Self>) -> Div {
        let tk = tokens(cx);
        let game = match &importing.doing {
            Doing::Import { into: ImportInto::Game(game), .. } => Some(game),
            _ => None,
        };
        let sheet = game.and_then(|game| self.trainers.read(cx).sheet(game)).filter(|sheet| sheet.trainer == imported.offer.id);
        let mods = tf(cx, key::PAGE_TABLE_MODS, &[("count", Arg::Num(imported.offer.cheats.into()))]);
        let holds = sheet.map(|sheet| {
            let Counts { work, wait, unsupported } = sheet.counts();
            let hotkeys = sheet.cheats().iter().map(|cheat| cheat.hotkeys.iter().flatten().count()).sum::<usize>();
            let ok = || icon(Icon::Check.path(), 16., tk.color.success.ink).into_any_element();
            let rows = [
                (work > 0).then(|| row(ok(), counted(cx, key::CHEATS_TABLE_WORK, work), None, None, cx)),
                (wait > 0).then(|| {
                    let lead = icon(Icon::Clock.path(), 16., tk.color.warning.ink).into_any_element();
                    row(lead, counted(cx, key::CHEATS_TABLE_WAIT, wait), Some(t(cx, key::IMPORT_WAIT_HINT)), None, cx)
                }),
                (unsupported > 0).then(|| {
                    let lead = icon(Icon::Minus.path(), 16., tk.color.text_4).into_any_element();
                    row(lead, counted(cx, key::CHEATS_UNSUPPORTED_COUNT, unsupported), None, None, cx)
                }),
                (hotkeys > 0)
                    .then(|| row(ok(), counted(cx, key::IMPORT_HOTKEYS, hotkeys), Some(t(cx, key::IMPORT_HOTKEYS_HINT)), None, cx)),
            ];
            group(t(cx, key::IMPORT_HOLDS), rows.into_iter().flatten(), cx)
        });
        let off = self.library.read(cx).import_kinds().iter().find(|(source, _)| source == imported.offer.id.source());
        let off = off.and_then(|(_, kind)| kind.off.as_ref()).map(|off| hint(said(cx, off), cx));
        let done = foot_button("import-done", key::DONE, Variant::Solid, Role::Accent, cx)
            .on_press(cx.listener(|view, _, window, cx| view.close(window, cx)));
        body(cx)
            .child(text(Text::Body, mods, cx).text_color(tk.color.text_2))
            .when(imported.duplicate, |body| body.child(hint(t(cx, key::IMPORT_MANY_HERE), cx)))
            .when_some(
                importing.ended.as_ref().and_then(|end| match end {
                    Ok(Done::Imported { unplaced, .. }) => unplaced.as_ref(),
                    _ => None,
                }),
                |body, err| body.child(hint(batch::unplaced(err, cx), cx)),
            )
            .children(holds)
            .child(v_flex().gap(tk.u(1.)).child(hint(t(cx, key::IMPORT_SINGLE), cx)).children(off))
            .child(foot(cx).child(done))
    }

    /// A replace's check: the mods it adds, removes and keeps, what of the user's stays, the games it serves.
    fn changes(&self, draft: &Draft, changes: &Changes, cx: &Context<Self>) -> Div {
        let tk = tokens(cx);
        let Changes { file, added, removed, kept } = changes;
        let lead = |glyph: Icon, color| icon(glyph.path(), 16., color).into_any_element();
        let mods = [
            (!added.is_empty()).then(|| {
                row(lead(Icon::Plus, tk.color.success.ink), counted(cx, key::IMPORT_ADDED, added.len()), names(added, cx), None, cx)
            }),
            (!removed.is_empty()).then(|| {
                row(lead(Icon::Minus, tk.color.danger.ink), counted(cx, key::IMPORT_REMOVED, removed.len()), names(removed, cx), None, cx)
            }),
            Some(row(lead(Icon::Check, tk.color.text_3), counted(cx, key::IMPORT_KEPT, *kept), None, None, cx)),
        ];
        let library = self.library.read(cx);
        let games: Vec<&str> = library.list().into_iter().flat_map(|list| list.keeping(&draft.id)).map(|game| &*game.name).collect();
        let yours = [
            Some(row(lead(Icon::Check, tk.color.success.ink), t(cx, key::IMPORT_YOURS_KEPT), None, None, cx)),
            (!games.is_empty()).then(|| {
                let glyph = if games.len() > 1 { lead(Icon::Info, tk.color.warning.ink) } else { lead(Icon::Check, tk.color.success.ink) };
                row(glyph, counted(cx, key::IMPORT_SERVES, games.len()), Some(games.join(", ").into()), None, cx)
            }),
        ];
        let cancel = foot_button("replace-cancel", key::CANCEL, Variant::Outline, Role::Neutral, cx)
            .on_press(cx.listener(|view, _, window, cx| view.close(window, cx)));
        let yes = foot_button("replace-yes", key::IMPORT_REPLACE, Variant::Solid, Role::Accent, cx)
            .on_press(cx.listener(|view, _, _, cx| view.library.update(cx, |library, cx| library.commit_replace(cx))));
        body(cx)
            .child(text(Text::Body, tf(cx, key::IMPORT_CHECKED, &[("file", Arg::Str(file))]), cx).text_color(tk.color.text_2))
            .child(group(t(cx, key::IMPORT_MODS), mods.into_iter().flatten(), cx))
            .child(group(t(cx, key::IMPORT_YOURS), yours.into_iter().flatten(), cx))
            .child(foot(cx).child(cancel).child(yes))
    }

    /// Why not, with another file to try; a failed replace changed nothing.
    fn failed(&self, importing: &Importing, failure: &Failure, cx: &Context<Self>) -> Div {
        let tk = tokens(cx);
        let stays = match &importing.doing {
            Doing::Replace(_) => Some(tf(cx, key::IMPORT_STAYS, &[("name", Arg::Str(&self.name(importing, cx)))])),
            Doing::Import { .. } => None,
        };
        let close = foot_button("import-close", key::CLOSE, Variant::Outline, Role::Neutral, cx)
            .on_press(cx.listener(|view, _, window, cx| view.close(window, cx)));
        let doing = importing.doing.clone();
        let another = foot_button("import-another", key::IMPORT_ANOTHER, Variant::Solid, Role::Accent, cx).on_press(cx.listener(
            move |view, _, window, cx| {
                view.close(window, cx);
                match doing.clone() {
                    Doing::Import { into, source } => crate::library::pick_many(&view.library, source, into, cx),
                    Doing::Replace(trainer) => replace_file(&view.library, trainer, cx),
                }
            },
        ));
        body(cx)
            .child(text(Text::Body, why(cx, failure), cx).text_color(tk.color.text_2))
            .children(stays.map(|stays| text(Text::Body, stays, cx).text_color(tk.color.text_2)))
            .child(foot(cx).child(close).child(another))
    }
}

fn body(cx: &App) -> Div {
    v_flex().gap(tokens(cx).u(4.))
}

fn foot(cx: &App) -> Div {
    h_flex().justify_end().gap(tokens(cx).u(2.)).pt(tokens(cx).u(1.))
}

fn foot_button(id: &'static str, caption: Key, variant: Variant, role: Role, cx: &App) -> gpui_kit::Stateful<Div> {
    button(id, t(cx, caption), variant, role, Size::Md, cx)
}

fn hint(line: SharedString, cx: &App) -> Div {
    text(Text::Hint, line, cx).text_color(tokens(cx).color.text_3)
}

fn counted(cx: &App, key: Key, count: usize) -> SharedString {
    tf(cx, key, &[("count", Arg::Num(count as f64))])
}

/// The first of `names`, then how many more.
fn names(names: &[String], cx: &App) -> Option<SharedString> {
    let shown = names[..names.len().min(NAMES)].join(", ");
    Some(match names.len().checked_sub(NAMES).filter(|more| *more > 0) {
        Some(more) => tf(cx, key::IMPORT_MORE, &[("names", Arg::Str(&shown)), ("count", Arg::Num(more as f64))]),
        None => shown.into(),
    })
}
