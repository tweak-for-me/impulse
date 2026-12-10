//! The hero's `⋯`: switches the open game's sources.

use client::{
    Load,
    library::{
        Game, GameId,
        sources::{Entry, Label, entries},
    },
};
use gpui_kit::{App, Entity, FileFilter, PathPromptOptions, SharedString, Window};
use i18n::Arg;
use model::{SourceId, Text, TrainerVersion};

use super::{
    GamePicker, Library,
    picker::{picked_file, prompt},
};
use crate::ui::{
    dialog::ask,
    key,
    text::{t, text, tf},
};

/// The menu's options, each row's action, the one in use and the Version row, if it has one.
pub fn source_options(library: &Library, game: &Game, cx: &App) -> (Vec<SharedString>, Vec<Entry>, usize, Option<usize>) {
    let kinds: Vec<(SourceId, Text)> = library.import_kinds().into_iter().map(|(source, kind)| (source, kind.name)).collect();
    let (entries, current) = entries(game, &kinds);
    let version = entries.iter().position(|(entry, _)| *entry == Entry::Version);
    let (actions, labels): (Vec<_>, Vec<_>) = entries.into_iter().unzip();
    (labels.iter().map(|label| caption(label, cx)).collect(), actions, current, version)
}

fn caption(label: &Label, cx: &App) -> SharedString {
    match label {
        Label::Store(store) => store.clone().into(),
        Label::Exe(file) => tf(cx, key::LIBRARY_SOURCE_EXE, &[("file", Arg::Str(file))]),
        Label::Add => t(cx, key::LIBRARY_SOURCE_ADD),
        Label::Change => t(cx, key::LIBRARY_SOURCE_CHANGE),
        Label::Remove => t(cx, key::LIBRARY_SOURCE_REMOVE),
        Label::Trainer => t(cx, key::LIBRARY_SOURCE_TRAINER),
        Label::OwnTrainer => t(cx, key::LIBRARY_SOURCE_OWN_TRAINER),
        Label::Import(name) => tf(cx, key::LIBRARY_SOURCE_IMPORT, &[("name", Arg::Str(&text(cx, name)))]),
        Label::Version => t(cx, key::LIBRARY_SOURCE_VERSION),
    }
}

/// The Version row's list: each release's day and mods, the newest marked; and the one shown, if listed.
pub fn version_rows(releases: Option<&Load<Vec<TrainerVersion>>>, shown: Option<&str>, cx: &App) -> (Vec<SharedString>, Option<usize>) {
    let note = |key| (vec![t(cx, key)], None);
    match releases {
        None | Some(Load::Pending) => note(key::LIBRARY_VERSION_LOADING),
        Some(Load::Failed(_)) => note(key::LIBRARY_VERSION_NONE),
        Some(Load::Ready(releases)) if releases.is_empty() => note(key::LIBRARY_VERSION_NONE),
        Some(Load::Ready(releases)) => {
            let row = |(at, release): (usize, &TrainerVersion)| {
                let day = release.released.as_deref().map_or("", |date| date.get(..10).unwrap_or(date));
                let key = if at == 0 { key::LIBRARY_VERSION_LATEST } else { key::LIBRARY_VERSION_ROW };
                tf(cx, key, &[("date", Arg::Str(day)), ("count", Arg::Num(release.cheats.into()))])
            };
            let current = releases.iter().position(|release| Some(release.id.as_str()) == shown);
            (releases.iter().enumerate().map(row).collect(), current)
        }
    }
}

pub fn pick_source(library: &Entity<Library>, picker: &Entity<GamePicker>, id: GameId, entry: Entry, window: &mut Window, cx: &mut App) {
    match entry {
        Entry::Use(true) => library.update(cx, |library, cx| library.switch(&id, cx)),
        Entry::Pick => {
            let (paths, library) = (prompt(cx), library.downgrade());
            cx.spawn(async move |cx| {
                if let Some(exe) = picked_file(paths).await {
                    library.update(cx, |library, cx| library.pick(id, exe, cx)).ok();
                }
            })
            .detach();
        }
        Entry::Forget => library.update(cx, |library, cx| library.forget(&id, cx)),
        Entry::Trainer => picker.update(cx, |picker, cx| picker.trainer(&id, window, cx)),
        Entry::OwnTrainer => library.update(cx, |library, cx| library.set_trainer(&id, None, cx)),
        Entry::Import(source) => import(library, id, source, window, cx),
        Entry::Use(false) | Entry::Version => {}
    }
}

/// Warns what an import does, asks for its file, then imports it through `source` as `id`'s trainer; nothing once
/// `source` is gone.
fn import(library: &Entity<Library>, id: GameId, source: SourceId, window: &mut Window, cx: &mut App) {
    let Some((_, kind)) = library.read(cx).import_kinds().into_iter().find(|(kind, _)| *kind == source) else { return };
    let (name, library) = (text(cx, &kind.name), library.downgrade());
    let words = (key::LIBRARY_IMPORT_TITLE, key::LIBRARY_IMPORT_WARNING, key::LIBRARY_IMPORT_PICK);
    let on_yes = {
        let name = name.clone();
        move |_: &mut Window, cx: &mut App| {
            let extensions = kind.extensions.iter().cloned().map(SharedString::from).collect();
            let filter = Some(FileFilter { name: name.clone(), extensions });
            let prompt = Some(t(cx, key::LIBRARY_IMPORT_PICK));
            let picked = cx.prompt_for_paths(PathPromptOptions { files: true, directories: false, multiple: false, prompt, filter });
            let (library, source, id) = (library.clone(), source.clone(), id.clone());
            cx.spawn(async move |cx| {
                let Ok(Ok(Some(mut files))) = picked.await else { return };
                let Some(file) = files.pop() else { return };
                library.update(cx, |library, cx| library.import(id, &source, file, cx)).ok();
            })
            .detach();
        }
    };
    ask(words, &name, on_yes, window, cx);
}
