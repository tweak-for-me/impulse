//! A file dragged over the window: what a drop would do, then the drop. A table imports for the open listed game; a
//! game's `.exe` or shortcut adds it; a plugin goes to inspection, never straight to install.

use std::{
    future::Future,
    path::{Path, PathBuf},
    sync::Arc,
};

use blocking::unblock;
use client::library::{Game, ImportInto, sources::shortcut};
use gpui_kit::{
    App, Context, DragMoveEvent, Entity, ExternalPaths, IntoElement, Render, SharedString, Subscription, Window, div, prelude::*,
};
use i18n::{Arg, Key};
use model::{ImportKind, SourceId};
use tweak_ui::{Role, widgets::drop_target};

use crate::{
    library::{GamePicker, Library, import},
    run::Runs,
    ui::{
        assets::Icon,
        key,
        text::{t, text, tf},
    },
};

/// Whether something covers the page (a dialog, a tour, the game): no target shows then and a drop does nothing.
pub type Covered = Box<dyn Fn(&Window, &App) -> bool>;

pub struct Drops {
    library: Entity<Library>,
    picker: Entity<GamePicker>,
    plugins: Entity<crate::plugins::Plugins>,
    covered: Covered,
    /// The files over the window, or the last ones: the target fades out still saying what it said.
    hover: Option<Hover>,
    over: bool,
    _open: [Subscription; 2],
}

struct Hover {
    paths: ExternalPaths,
    kind: Kind,
    look: Look,
}

struct Look {
    glyph: Icon,
    role: Role,
    title: SharedString,
    detail: Option<SharedString>,
}

#[derive(Clone, Debug, PartialEq)]
enum Kind {
    Import(SourceId, PathBuf),
    Many(SourceId),
    Add(PathBuf),
    Plugin(PathBuf),
    /// A `.lnk` while its target is read: a drop reads it again.
    Shortcut(PathBuf),
    Refused,
}

impl Drops {
    pub fn new(
        library: Entity<Library>,
        runs: Entity<Runs>,
        picker: Entity<GamePicker>,
        plugins: Entity<crate::plugins::Plugins>,
        covered: Covered,
        cx: &mut Context<Self>,
    ) -> Self {
        // Another game may open under the file (from a phone) or start a run: the words follow.
        let _open = [cx.observe(&library, |drops, _, cx| drops.reword(cx)), cx.observe(&runs, |drops, _, cx| drops.reword(cx))];
        Self { library, picker, plugins, covered, hover: None, over: false, _open }
    }

    fn moved(&mut self, event: &DragMoveEvent<ExternalPaths>, _: &mut Window, cx: &mut Context<Self>) {
        let paths = event.drag(cx);
        if self.over && self.hover.as_ref().is_some_and(|hover| hover.paths == *paths) {
            return;
        }
        let (paths, imports) = (paths.clone(), self.library.read(cx).import_kinds().to_vec());
        let kind = kind(paths.paths(), &imports);
        if let Kind::Shortcut(link) = &kind {
            self.resolve(link.clone(), cx);
        }
        if matches!(kind, Kind::Refused)
            && let [file] = paths.paths()
        {
            let file = file.clone();
            cx.spawn(async move |drops, cx| {
                let Some(path) = plugin_folder(file).await else { return };
                _ = drops.update(cx, |drops, cx| {
                    if let Some(hover) = &mut drops.hover
                        && hover.paths.paths() == [path.clone()]
                    {
                        hover.kind = Kind::Plugin(path);
                        drops.reword(cx);
                    }
                });
            })
            .detach();
        }
        let look = self.look(&kind, &imports, cx);
        self.hover = Some(Hover { paths, kind, look });
        self.over = true;
        cx.notify();
    }

    /// The words again for what is open now, while a file is over the window.
    fn reword(&mut self, cx: &mut Context<Self>) {
        let Some(hover) = self.hover.as_ref().filter(|_| self.over) else { return };
        let look = self.look(&hover.kind, self.library.read(cx).import_kinds(), cx);
        if let Some(hover) = &mut self.hover {
            hover.look = look;
        }
        cx.notify();
    }

    /// Reads the shortcut's target for the words: whether it adds a game.
    fn resolve(&self, link: PathBuf, cx: &mut Context<Self>) {
        let target = exe_behind(link.clone());
        cx.spawn(async move |drops, cx| {
            let target = target.await;
            drops
                .update(cx, |drops, cx| {
                    let Some(hover) = drops.hover.as_mut().filter(|hover| matches!(&hover.kind, Kind::Shortcut(own) if *own == link))
                    else {
                        return;
                    };
                    hover.kind = target.map_or(Kind::Refused, Kind::Add);
                    drops.reword(cx);
                })
                .ok();
        })
        .detach();
    }

    /// The kind is read again from the files dropped.
    fn dropped(&mut self, paths: &ExternalPaths, window: &mut Window, cx: &mut Context<Self>) {
        self.over = false;
        cx.notify();
        if (self.covered)(window, cx) {
            return;
        }
        match kind(paths.paths(), self.library.read(cx).import_kinds()) {
            Kind::Import(source, file) => match self.target(&source, cx) {
                Ok(game) => import(&self.library, Some(game.id.clone()), source, Some(file), cx),
                Err(why) if why == key::DROP_OPEN => import(&self.library, None, source, Some(file), cx),
                Err(_) => (),
            },
            Kind::Many(source) => {
                let into = match self.target(&source, cx) {
                    Ok(game) => ImportInto::Game(game.id.clone()),
                    Err(why) if why == key::DROP_OPEN => ImportInto::NoGroup,
                    Err(_) => return,
                };
                self.library.update(cx, |library, cx| library.import_files(source, paths.paths().to_vec(), into, cx));
            }
            Kind::Add(exe) => self.add(exe, window, cx),
            Kind::Shortcut(link) => {
                let exe = exe_behind(link);
                cx.spawn_in(window, async move |drops, cx| {
                    let Some(exe) = exe.await else { return };
                    drops.update_in(cx, |drops, window, cx| drops.add(exe, window, cx)).ok();
                })
                .detach();
            }
            Kind::Plugin(file) => self.plugins.update(cx, |p, cx| p.dropped(file, true, window, cx)),
            Kind::Refused => {
                if let [file] = paths.paths() {
                    let path = file.clone();
                    cx.spawn_in(window, async move |drops, cx| {
                        let Some(folder) = plugin_folder(path).await else { return };
                        _ = drops.update_in(cx, |d, w, cx| {
                            if !(d.covered)(w, cx) {
                                d.plugins.update(cx, |p, cx| p.dropped(folder, false, w, cx));
                            }
                        });
                    })
                    .detach();
                }
            }
        }
    }

    fn add(&self, exe: PathBuf, window: &mut Window, cx: &mut App) {
        self.picker.update(cx, |picker, cx| picker.add_exe(exe, window, cx));
    }

    /// The listed game open now, or what keeps a table from it: none is (a catalog game only browsed takes none), or
    /// a run holds it, as the hero's menu.
    fn target(&self, source: &SourceId, cx: &App) -> Result<Arc<Game>, Key> {
        let library = self.library.read(cx);
        let game = library.opened().filter(|game| library.game(&game.id).is_some()).ok_or(key::DROP_OPEN)?;
        if library.import_kinds().iter().any(|(id, kind)| id == source && library.engine_held(&game.id, &kind.engine)) {
            return Err(key::DROP_BUSY);
        }
        Ok(game.clone())
    }

    fn look(&self, kind: &Kind, imports: &[(SourceId, ImportKind)], cx: &App) -> Look {
        let look = |glyph, role, title, detail| Look { glyph, role, title, detail };
        match kind {
            Kind::Import(source, _) | Kind::Many(source) => {
                let name = imports.iter().find(|(id, _)| id == source).map(|(_, kind)| text(cx, &kind.name)).unwrap_or_default();
                let named = |key, game: &str| tf(cx, key, &[("kind", Arg::Str(&name)), ("game", Arg::Str(game))]);
                match self.target(source, cx) {
                    Ok(game) => {
                        look(Icon::FileImport, Role::Accent, t(cx, key::DROP_IMPORT), Some(named(key::DROP_IMPORT_FOR, &game.name)))
                    }
                    Err(why) if why == key::DROP_OPEN => {
                        look(Icon::FileImport, Role::Accent, t(cx, key::DROP_IMPORT), Some(t(cx, key::GROUP_NONE)))
                    }
                    Err(why) => look(Icon::FileImport, Role::Warning, t(cx, why), Some(named(key::DROP_OPEN_FOR, ""))),
                }
            }
            Kind::Add(file) | Kind::Shortcut(file) => look(Icon::FilePlus, Role::Accent, t(cx, key::DROP_ADD), file_name(file)),
            Kind::Plugin(path) => {
                let file = file_name(path).unwrap_or_default().replace(model::unseen, "");
                look(
                    Icon::FilePlus,
                    Role::Accent,
                    tf(cx, key::PLUGINS_DROP_NOW, &[("file", Arg::Str(&file))]),
                    Some(t(cx, key::PLUGINS_DROP_DETAIL)),
                )
            }
            Kind::Refused => {
                let extensions = imports.iter().flat_map(|(_, kind)| kind.extensions.iter().map(String::as_str));
                let types = ["exe", "lnk", "zip"]
                    .into_iter()
                    .chain(extensions)
                    .map(|extension| format!(".{extension}"))
                    .collect::<Vec<_>>()
                    .join(", ");
                look(Icon::Warn, Role::Warning, tf(cx, key::DROP_REFUSED, &[("types", Arg::Str(&types))]), None)
            }
        }
    }
}

impl Render for Drops {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Under a dialog's scrim no file-drop exit reaches this element: a drag gone ends the target either way.
        self.over &= cx.has_active_drag();
        let over = self.over && !(self.covered)(window, cx);
        let target = self.hover.as_ref().map(|Hover { look, .. }| {
            drop_target("drop-target", over, look.glyph.path(), look.title.clone())
                .role(look.role)
                .when_some(look.detail.clone(), |target, detail| target.detail(detail))
        });
        // The drop is heard before the target is drawn: a quick release still lands.
        div()
            .absolute()
            .size_full()
            .on_drag_move(cx.listener(Self::moved))
            .on_drop(cx.listener(Self::dropped))
            .when(over, |area| area.occlude())
            .children(target)
    }
}

/// The target of the shortcut `link`, if it is an executable (off the UI thread).
fn exe_behind(link: PathBuf) -> impl Future<Output = Option<PathBuf>> {
    unblock(move || shortcut(&link).filter(|target| is(target, "exe")))
}

/// What dropping `paths` does, by the extension: one file only.
fn kind(paths: &[PathBuf], imports: &[(SourceId, ImportKind)]) -> Kind {
    match paths {
        [path] if is(path, "exe") => Kind::Add(path.clone()),
        [path] if is(path, "lnk") => Kind::Shortcut(path.clone()),
        [path] if is(path, "zip") => Kind::Plugin(path.clone()),
        _ => match table_source(paths, imports) {
            Some(source) if paths.len() == 1 => Kind::Import(source, paths[0].clone()),
            Some(source) => Kind::Many(source),
            None => Kind::Refused,
        },
    }
}

pub(crate) fn table_source(paths: &[PathBuf], imports: &[(SourceId, ImportKind)]) -> Option<SourceId> {
    if paths.iter().any(|path| is(path, "exe") || is(path, "lnk")) {
        return None;
    }
    let mut matches = imports.iter().filter(|(_, kind)| paths.iter().any(|path| kind.extensions.iter().any(|ext| is(path, ext))));
    let (source, _) = matches.next()?;
    matches.next().is_none().then(|| source.clone())
}

async fn plugin_folder(path: PathBuf) -> Option<PathBuf> {
    unblock(move || path.join("manifest.json").is_file().then_some(path)).await
}

fn is(path: &Path, extension: &str) -> bool {
    path.extension().is_some_and(|own| own.eq_ignore_ascii_case(extension))
}

fn file_name(path: &Path) -> Option<SharedString> {
    path.file_name().map(|name| name.to_string_lossy().into_owned().into())
}

#[cfg(test)]
mod tests {
    use model::Text;

    use super::*;

    fn tables() -> Vec<(SourceId, ImportKind)> {
        vec![(
            SourceId::new("tables").unwrap(),
            ImportKind {
                name: Text::Plain("Table".into()),
                extensions: vec!["CT".into()],
                engine: model::EngineId::new("ce").unwrap(),
                about: None,
                off: None,
            },
        )]
    }

    #[test]
    fn one_file_is_read_by_its_extension_in_any_case() {
        let one = |name: &str| kind(&[PathBuf::from(name)], &tables());
        assert_eq!(one("Game.EXE"), Kind::Add("Game.EXE".into()));
        assert_eq!(one("Game.lnk"), Kind::Shortcut("Game.lnk".into()));
        assert_eq!(one("a.ct"), Kind::Import(SourceId::new("tables").unwrap(), "a.ct".into()));
        assert_eq!(one("look.ZIP"), Kind::Plugin("look.ZIP".into()));
        assert_eq!(one("Game.url"), Kind::Refused);
        assert_eq!(one("Game"), Kind::Refused);
    }

    #[test]
    fn table_batches_keep_non_tables_for_feedback_but_never_mix_in_launchers() {
        for second in ["b.CT", "notes.txt"] {
            assert_eq!(kind(&["a.CT".into(), second.into()], &tables()), Kind::Many(SourceId::new("tables").unwrap()));
        }
        assert_eq!(kind(&["a.CT".into(), "b.EXE".into()], &tables()), Kind::Refused);
        assert_eq!(kind(&[], &tables()), Kind::Refused);
    }
}
