//! An import or a replace's check under way, then how it ended, while its dialog shows it: one at a time, a newer one
//! dropping the older. The file picker before it, for every caller (`⋯`, `+ Add`, the search).

mod batch;
pub use batch::Batch;

use std::{collections::HashSet, path::PathBuf};

use client::library::{Choice, GameId, ImportInto, TableAction};
use futures::{StreamExt, stream::BoxStream};
use gpui_kit::{App, Context, Entity, FileFilter, SharedString, Task};
use model::{Draft, Failure, FailureKind, ImportStage, ImportStep, Imported, Ref, SourceId};

use super::{Library, LibraryEvent};
use crate::ui::{
    input::{Pick, ask_paths},
    key,
    text::text,
};

pub struct Importing {
    pub batch: Option<Batch>,
    pub name: String,
    pub doing: Doing,
    /// The source's stages so far, the last under way.
    pub stages: Vec<ImportStage>,
    pub ended: Option<Result<Done, Failure>>,
    /// A checked file the user said yes to is going in: past stopping.
    pub committing: bool,
    // Dropped with it: the source's work stops.
    _work: Task<()>,
}

#[derive(Clone)]
pub enum Doing {
    /// A new import, made the game's trainer when it is for one.
    Import { into: ImportInto, source: SourceId },
    /// A newer file for an import.
    Replace(Ref),
}

pub enum Done {
    /// `linked`: it is the game's trainer now (a run may have taken the game meanwhile).
    Imported {
        imported: Imported,
        linked: bool,
        unplaced: Option<Failure>,
    },
    /// Read, waiting for the user's yes.
    Checked(Draft, Changes),
    Replaced(Imported),
}

/// A checked file's mods against the import's, by name.
pub struct Changes {
    pub file: String,
    pub added: Vec<String>,
    pub removed: Vec<String>,
    pub kept: usize,
}

impl Changes {
    fn of(draft: &Draft, file: String) -> Self {
        let ids = |list: &[(String, String)]| list.iter().map(|(id, _)| id.clone()).collect::<HashSet<_>>();
        let (before, after) = (ids(&draft.before), ids(&draft.after));
        let missing = |list: &[(String, String)], other: &HashSet<String>| {
            list.iter().filter(|(id, _)| !other.contains(id)).map(|(_, name)| name.clone()).collect::<Vec<_>>()
        };
        let (added, removed) = (missing(&draft.after, &before), missing(&draft.before, &after));
        Self { file, kept: draft.after.len() - added.len(), added, removed }
    }
}

impl Library {
    fn import_one(&mut self, into: ImportInto, source: SourceId, path: PathBuf, cx: &mut Context<Self>) {
        let name = path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        let steps = self.registry.import(&source, path);
        let doing = Doing::Import { into: into.clone(), source };
        self.follow(name, doing, steps, cx, move |library, imported, cx| {
            let mut linked = false;
            let mut unplaced = None;
            if !imported.duplicate {
                match into {
                    ImportInto::NoGroup => {}
                    ImportInto::Game(game) => linked = library.link_trainer(&game, Some(Choice::imported(&imported)), cx),
                    ImportInto::Group(id) => {
                        match library.selections.change_tables(TableAction::Move(Some(id)), &[&imported], &library.holds) {
                            Ok(change) if change.running.is_empty() => library.relink(cx),
                            Ok(_) => unplaced = Some(Failure::new(FailureKind::Refused)),
                            Err(error) => unplaced = Some(error.into()),
                        }
                    }
                }
            }
            Done::Imported { imported, linked, unplaced }
        });
    }

    pub fn check_file(&mut self, trainer: Ref, path: PathBuf, cx: &mut Context<Self>) {
        let name = path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        let file = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
        let steps = self.registry.check_import(&trainer, path);
        self.follow(name, Doing::Replace(trainer), steps, cx, move |_, draft, _| {
            let changes = Changes::of(&draft, file);
            Done::Checked(draft, changes)
        });
    }

    /// The checked file takes its import's place, even if its dialog closes meanwhile.
    pub fn commit_replace(&mut self, cx: &mut Context<Self>) {
        let Some(importing) = &mut self.importing else { return };
        let Some(Ok(Done::Checked(draft, _))) = importing.ended.take() else { return };
        importing.committing = true;
        let replaced = self.replace(draft);
        cx.spawn(async move |library, cx| {
            let replaced = replaced.await;
            library
                .update(cx, |library, cx| {
                    // Its dialog closed, or a newer import has it: no one to tell.
                    if library.importing.as_ref().is_some_and(|importing| importing.committing) {
                        library.end(replaced.map(Done::Replaced), cx);
                    }
                })
                .ok();
        })
        .detach();
        cx.emit(LibraryEvent::ImportChanged);
    }

    pub fn importing(&self) -> Option<&Importing> {
        self.importing.as_ref()
    }

    /// Its dialog closed: what is under way stops, what ended is let go.
    pub fn end_import(&mut self, cx: &mut Context<Self>) {
        if self.importing.take().is_some() {
            cx.emit(LibraryEvent::ImportChanged);
        }
    }

    fn follow<T: 'static>(
        &mut self,
        name: String,
        doing: Doing,
        mut steps: BoxStream<'static, ImportStep<T>>,
        cx: &mut Context<Self>,
        done: impl FnOnce(&mut Self, T, &mut Context<Self>) -> Done + 'static,
    ) {
        let work = cx.spawn(async move |library, cx| {
            // Cut short (its source turned off) it ends with no answer.
            let mut ended = Err(Failure::new(FailureKind::Unsupported));
            while let Some(step) = steps.next().await {
                match step {
                    ImportStep::Stage(stage) => library.update(cx, |library, cx| library.staged(stage, cx)).ok(),
                    ImportStep::Done(result) => {
                        ended = result;
                        break;
                    }
                };
            }
            library
                .update(cx, |library, cx| {
                    let ended = ended.map(|value| done(library, value, cx));
                    library.end(ended, cx);
                })
                .ok();
        });
        self.importing = Some(Importing { batch: None, name, doing, stages: Vec::new(), ended: None, committing: false, _work: work });
        cx.emit(LibraryEvent::Importing);
    }

    /// A stage again (a copy's progress) takes its own place.
    fn staged(&mut self, stage: ImportStage, cx: &mut Context<Self>) {
        let Some(importing) = &mut self.importing else { return };
        match importing.stages.last_mut().filter(|last| last.name == stage.name) {
            Some(last) => *last = stage,
            None => importing.stages.push(stage),
        }
        cx.emit(LibraryEvent::ImportChanged);
    }

    fn end(&mut self, ended: Result<Done, Failure>, cx: &mut Context<Self>) {
        if let Some(importing) = &mut self.importing {
            importing.ended = Some(ended);
            cx.emit(LibraryEvent::ImportChanged);
        }
    }
}

/// Imports `file` (asked for when `None`) through `source` as `id`'s trainer (as no game's for `None`); its dialog
/// tells how it goes. Nothing once `source` is gone.
pub fn import(library: &Entity<Library>, id: Option<GameId>, source: SourceId, file: Option<PathBuf>, cx: &mut App) {
    if let Some(file) = file {
        library.update(cx, |library, cx| library.import_files(source, vec![file], id.map_or(ImportInto::NoGroup, ImportInto::Game), cx));
        return;
    }
    pick_many(library, source, id.map_or(client::library::ImportInto::NoGroup, client::library::ImportInto::Game), cx);
}

/// The file picker on `source`'s kind of file, then `then` with the one picked; nothing when cancelled or the kind is
/// gone.
pub(super) fn pick_file(
    library: &Entity<Library>,
    source: &SourceId,
    then: impl FnOnce(&mut Library, PathBuf, &mut Context<Library>) + 'static,
    cx: &mut App,
) {
    let Some((_, kind)) = library.read(cx).import_kinds().iter().find(|(kind, _)| kind == source) else { return };
    let filter = FileFilter { name: text(cx, &kind.name), extensions: kind.extensions.iter().cloned().map(SharedString::from).collect() };
    let picked = ask_paths(Pick::File, key::LIBRARY_IMPORT_PICK, Some(filter), cx);
    let library = library.downgrade();
    cx.spawn(async move |cx| {
        let Some(file) = picked.await.pop() else { return };
        library.update(cx, |library, cx| then(library, file, cx)).ok();
    })
    .detach();
}

pub fn pick_many(library: &Entity<Library>, source: SourceId, into: client::library::ImportInto, cx: &mut App) {
    let Some((_, kind)) = library.read(cx).import_kinds().iter().find(|(kind, _)| *kind == source) else { return };
    let filter = FileFilter { name: text(cx, &kind.name), extensions: kind.extensions.iter().cloned().map(SharedString::from).collect() };
    let picked = ask_paths(Pick::Files, key::LIBRARY_IMPORT_PICK, Some(filter), cx);
    let library = library.downgrade();
    cx.spawn(async move |cx| {
        let files = picked.await;
        if !files.is_empty() {
            _ = library.update(cx, |library, cx| library.import_files(source, files, into, cx));
        }
    })
    .detach();
}
