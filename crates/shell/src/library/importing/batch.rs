use std::{collections::HashMap, path::PathBuf, rc::Rc};

use client::library::{GameId, GroupId, ImportEnd, ImportInto, TableAction};
use futures::{StreamExt, channel::mpsc::UnboundedSender};
use gpui_kit::{App, Context, Entity, SharedString, Window};
use model::{Failure, FailureKind, ImportStage, ImportStep, SourceId};

use super::{Doing, Importing, Library, LibraryEvent, pick_many};
use crate::ui::{key, text::t};

pub struct File {
    pub name: SharedString,
    pub stage: Option<ImportStage>,
    pub end: Option<ImportEnd>,
}

pub struct Batch {
    pub files: Vec<File>,
    pub imported: usize,
    pub ended: usize,
    pub unplaced: usize,
    /// Where they can go: the game itself while it has no group, the groups, no group.
    pub groups: Rc<[SharedString]>,
    pub selected: usize,
    pub game: Option<GameId>,
    places: Vec<ImportInto>,
    positions: HashMap<Option<GroupId>, usize>,
    source: SourceId,
    send: UnboundedSender<PathBuf>,
}

impl Batch {
    pub fn group_name(&self, group: Option<GroupId>) -> Option<&str> {
        self.positions.get(&group).map(|&at| self.groups[at].as_ref())
    }

    pub fn destination(&self) -> &ImportInto {
        &self.places[self.selected]
    }

    pub fn more(library: &Entity<Library>, cx: &mut App) {
        if let Some(batch) = library.read(cx).importing().and_then(|i| i.batch.as_ref()) {
            pick_many(library, batch.source.clone(), batch.destination().clone(), cx);
        }
    }

    fn append(&mut self, paths: Vec<PathBuf>) {
        for path in paths {
            let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned().into();
            if self.send.unbounded_send(path).is_ok() {
                self.files.push(File { name, stage: None, end: None });
            }
        }
    }

    fn finish(&mut self, at: usize, end: ImportEnd) {
        self.ended += 1;
        self.imported += usize::from(matches!(end, ImportEnd::Imported { .. } | ImportEnd::Unplaced { .. }));
        self.unplaced += usize::from(matches!(end, ImportEnd::Unplaced { .. }));
        self.files[at].stage = None;
        self.files[at].end = Some(end);
    }
}

impl Library {
    pub fn import_files(&mut self, source: SourceId, mut paths: Vec<PathBuf>, into: ImportInto, cx: &mut Context<Self>) {
        if paths.is_empty() {
            return;
        }
        if let Some(batch) = self.importing.as_mut().and_then(|i| i.batch.as_mut()) {
            if batch.source == source {
                batch.append(paths);
                cx.emit(LibraryEvent::ImportChanged);
            }
            return;
        }
        if paths.len() == 1 {
            self.import_one(into, source, paths.pop().unwrap(), cx);
            return;
        }
        let (send, mut steps) = self.registry.import_many(&source);
        let groups = self.selections.groups();
        let mut options = groups.iter().map(|(id, g)| (ImportInto::Group(id), SharedString::from(g.name.clone()))).collect::<Vec<_>>();
        options.sort_by_cached_key(|(_, name)| name.to_lowercase());
        options.push((ImportInto::NoGroup, t(cx, key::GROUP_NONE)));
        let (group, game) = match &into {
            ImportInto::Group(id) => (Some(*id), groups.get(*id).and_then(|g| g.game.clone())),
            ImportInto::Game(game) => (groups.for_game(game), Some(game.clone())),
            ImportInto::NoGroup => (None, None),
        };
        if let (None, Some(own)) = (group, game.as_ref().and_then(|id| self.game(id))) {
            options.insert(0, (into.clone(), own.name.clone().into()));
        }
        let (mut places, names): (Vec<_>, Vec<_>) = options.into_iter().unzip();
        let positions: HashMap<_, _> = places.iter().enumerate().filter_map(|(at, place)| Some((place.group()?, at))).collect();
        let selected = if group.is_none() && game.is_some() { 0 } else { positions[&group] };
        // In a game's own group a table is also used for the game.
        places[selected] = into.clone();
        let mut batch = Batch {
            files: vec![],
            imported: 0,
            ended: 0,
            unplaced: 0,
            groups: names.into(),
            selected,
            game,
            positions,
            places,
            source: source.clone(),
            send,
        };
        batch.append(paths);
        let work = cx.spawn(async move |library, cx| {
            while let Some((at, step)) = steps.next().await {
                if library
                    .update(cx, |lib, cx| {
                        let into = lib.importing.as_ref().and_then(|i| i.batch.as_ref()).map(Batch::destination);
                        let gone = matches!(into, Some(ImportInto::Game(game)) if lib.game(game).is_none());
                        let Some(batch) = lib.importing.as_mut().and_then(|i| i.batch.as_mut()) else { return };
                        match step {
                            ImportStep::Stage(stage) => batch.files[at].stage = Some(stage),
                            ImportStep::Done(result) => {
                                let into = if gone { &ImportInto::NoGroup } else { batch.destination() };
                                let mut end = lib.selections.finish_import(result, into, &lib.holds);
                                if gone && let ImportEnd::Imported { table, .. } = end {
                                    end = ImportEnd::Unplaced { table, reason: Failure::new(FailureKind::GameNotFound) };
                                }
                                let joined = match &mut end {
                                    ImportEnd::Imported { undo, .. } => undo.take().is_some(),
                                    _ => false,
                                };
                                batch.finish(at, end);
                                if joined {
                                    lib.relink(cx);
                                }
                            }
                        }
                        cx.emit(LibraryEvent::ImportChanged);
                    })
                    .is_err()
                {
                    break;
                }
            }
        });
        self.importing = Some(Importing {
            batch: Some(batch),
            name: String::new(),
            doing: Doing::Import { into, source },
            stages: vec![],
            ended: None,
            committing: false,
            _work: work,
        });
        cx.emit(LibraryEvent::Importing);
    }

    pub fn destination(&mut self, at: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(batch) = self.importing.as_mut().and_then(|i| i.batch.as_mut()) else { return };
        let Some(into) = batch.places.get(at).filter(|_| at != batch.selected).cloned() else { return };
        let left = batch.destination().clone();
        batch.selected = at;
        batch.game = match &into {
            ImportInto::Game(game) => Some(game.clone()),
            ImportInto::Group(id) => self.selections.groups().get(*id).and_then(|g| g.game.clone()),
            ImportInto::NoGroup => None,
        };
        let receipts: Vec<_> = batch.files.iter().filter_map(|file| Some(file.end.as_ref()?.table()?.clone())).collect();
        if !receipts.is_empty() {
            // A game without a group and a group are no places beside each other: the first is left on its own.
            let leave = match (left, &into) {
                (ImportInto::Game(game), _) => Some(TableAction::Remove(game)),
                (_, ImportInto::Game(_)) => Some(TableAction::Move(None)),
                _ => None,
            };
            if let Some(leave) = leave {
                _ = self.selections.change_tables(leave, &receipts.iter().collect::<Vec<_>>(), &self.holds);
                self.relink(cx);
            }
            let ids = receipts.iter().map(|t| t.offer.id.clone()).collect::<Vec<_>>();
            let group = into.group();
            let action = match into {
                ImportInto::Game(game) => TableAction::Use(game),
                _ => TableAction::Move(group.flatten()),
            };
            let used = self.edit_tables(action, &ids, &receipts, window, cx);
            let groups = self.selections.groups();
            if let Some(batch) = self.importing.as_mut().and_then(|i| i.batch.as_mut()) {
                batch.unplaced = 0;
                for file in &mut batch.files {
                    file.end = match file.end.take() {
                        Some(ImportEnd::Imported { table, .. } | ImportEnd::Unplaced { table, .. }) => {
                            if group.map_or(used, |group| groups.of(&table.offer.id) == group) {
                                Some(ImportEnd::Imported { table, undo: None })
                            } else {
                                batch.unplaced += 1;
                                Some(ImportEnd::Unplaced { table, reason: Failure::new(FailureKind::Refused) })
                            }
                        }
                        other => other,
                    };
                }
            }
        }
        cx.emit(LibraryEvent::ImportChanged);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn appending_keeps_individual_failures_and_does_not_count_duplicates() {
        let (send, _rx) = futures::channel::mpsc::unbounded();
        let mut batch = Batch {
            files: vec![],
            imported: 0,
            ended: 0,
            unplaced: 0,
            groups: Rc::default(),
            selected: 0,
            game: None,
            places: vec![ImportInto::NoGroup],
            positions: HashMap::new(),
            source: SourceId::new("test").unwrap(),
            send,
        };
        batch.append(vec!["bad.txt".into(), "known.ct".into()]);
        batch.finish(0, ImportEnd::NotTable);
        batch.append(vec!["next.ct".into()]);
        batch.finish(1, ImportEnd::AlreadyHere { id: model::Ref::parse("test:old").unwrap(), group: Some(5) });
        assert_eq!((batch.ended, batch.imported), (2, 0));
        assert!(matches!(batch.files[0].end, Some(ImportEnd::NotTable)));
        assert!(matches!(batch.files[1].end, Some(ImportEnd::AlreadyHere { group: Some(5), .. })));
        assert!(batch.files[2].end.is_none());
    }
}
