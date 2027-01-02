//! The commands on a game: its row's right-click menu in the list, and the open game's in the search.

use std::{path::Path, rc::Rc};

use client::library::{Game, GameId};
use gpui_kit::{App, Entity, SharedString};
use i18n::Key;
use tweak_ui::widgets::Item;

use super::list::toggle_hidden;
use crate::{
    library::{Actions, Commands, Favorite, Library, hide_face},
    run::{Ask, Runs},
    search,
    trainer::Trainers,
    ui::{
        Run,
        assets::Icon,
        key,
        text::{english, t},
    },
};

struct GameCommand {
    /// Its caption, and what tells it from the others.
    key: Key,
    icon: &'static str,
    enabled: bool,
    /// Starts a group.
    apart: bool,
    run: Run,
}

/// What the commands act through.
#[derive(Clone)]
struct GameCommands {
    library: Entity<Library>,
    trainers: Entity<Trainers>,
    runs: Entity<Runs>,
    ask: Entity<Ask>,
    star: Favorite,
}

/// The commands' two faces: a row's right-click menu with its star, and the search's.
pub(super) fn actions(library: Entity<Library>, trainers: Entity<Trainers>, runs: Entity<Runs>, ask: Entity<Ask>) -> (Actions, Commands) {
    let star: Favorite = {
        let trainers = trainers.clone();
        Rc::new(move |id: &GameId, cx: &mut App| trainers.update(cx, |trainers, cx| trainers.toggle_favorite(id, cx)))
    };
    let menu = GameCommands { library, trainers, runs, ask, star: star.clone() };
    let search = menu.clone();
    (Actions { menu: Box::new(move |id, cx| menu.menu(id, cx)), favorite: star }, Box::new(move |cx| search.searched(cx)))
}

impl GameCommands {
    fn menu(&self, id: &GameId, cx: &App) -> Vec<Item> {
        let item = |command: GameCommand| {
            let item = Item::new(t(cx, command.key)).icon(command.icon).disabled(!command.enabled);
            let item = item.on_pick(move |window, cx| (command.run)(window, cx));
            if command.apart { item.rule() } else { item }
        };
        self.of(id, cx).into_iter().map(item).collect()
    }

    /// The open game's enabled ones, tagged with its name.
    fn searched(&self, cx: &App) -> Vec<search::Item> {
        let Some(game) = self.library.read(cx).opened() else { return Vec::new() };
        let tag = SharedString::from(&game.name);
        let item = |command: GameCommand| {
            let run = self.still_offered(game.id.clone(), command.key);
            search::Item::command(t(cx, command.key), english(cx, command.key), tag.clone(), command.icon, run)
        };
        self.of(&game.id, cx).into_iter().filter(|command| command.enabled).map(item).collect()
    }

    /// The search keeps its rows while open: a pick runs the command as it is then, only while the game is still open and
    /// the command still offered (a Star picked after a phone starred it does nothing).
    fn still_offered(&self, id: GameId, key: Key) -> Run {
        let commands = self.clone();
        Rc::new(move |window, cx| {
            // A reload keeps the open id while no game is open.
            if commands.library.read(cx).opened().is_none_or(|game| game.id != id) {
                return;
            }
            if let Some(command) = commands.of(&id, cx).into_iter().find(|now| now.key == key && now.enabled) {
                (command.run)(window, cx);
            }
        })
    }

    /// LAUNCH + ATTACH (the game opens: only the open game's trainer loads), PLAY with no trainer, the star, its folder,
    /// hiding it. A starred game not installed has the star only.
    fn of(&self, id: &GameId, cx: &App) -> Vec<GameCommand> {
        let command = |key, icon: &'static str, enabled, run| GameCommand { key, icon, enabled, apart: false, run };
        let profile = self.trainers.read(cx).game_profile(id);
        let (caption, icon) = if profile.favorite { (key::PAGE_UNSTAR, Icon::StarOff) } else { (key::PAGE_STAR, Icon::Star) };
        let star = GameCommand { apart: true, ..command(caption, icon.path(), true, self.toggle_star(id)) };
        let Some(game) = self.library.read(cx).game(id) else { return vec![star] };
        let runs = self.runs.read(cx);
        let folder = game.location();
        let play = if game.trained() { key::RUN_PLAY_ALONE } else { key::RUN_PLAY };
        let (hide, eye) = hide_face(profile.hidden);
        let mut commands = vec![
            command(key::RUN_LAUNCH, Icon::Play.path(), runs.launchable(game) && game.trained(), self.launch(game)),
            command(play, Icon::PlayOutline.path(), runs.plays_alone(game), self.play_alone(id)),
            star,
            command(key::PAGE_FOLDER, Icon::Folder.path(), folder.is_some(), reveal(folder)),
            command(hide, eye, true, self.toggle_hidden(id)),
        ];
        let lib = self.library.read(cx);
        if let Some((source, _)) = game.engine.as_ref().and_then(|e| lib.import_kind(e)) {
            let free = !lib.held(id);
            let (l, g) = (self.library.clone(), id.clone());
            commands.push(command(
                key::PAGE_TABLES_CHOOSE,
                Icon::Table.path(),
                free && lib.can_choose(),
                Rc::new(move |w, cx| crate::library::choose_for(&l, &g, w, cx)),
            ));
            let (l, g) = (self.library.clone(), id.clone());
            let find = if lib.sites().next().is_some() { key::TABLES_FIND } else { key::TABLES_GET_FINDER };
            commands.push(command(find, Icon::Search.path(), free, Rc::new(move |w, cx| crate::library::find_for(&l, &g, w, cx))));
            let (l, g, source) = (self.library.clone(), id.clone(), source.clone());
            commands.push(command(
                key::PAGE_TABLE_IMPORT,
                Icon::FileImport.path(),
                free,
                Rc::new(move |_, cx| crate::library::import(&l, Some(g.clone()), source.clone(), None, cx)),
            ));
        }
        commands
    }

    fn launch(&self, game: &Game) -> Run {
        let Self { library, runs, ask, .. } = self.clone();
        let (id, stamp, support) = (game.id.clone(), game.stamp.clone(), game.support);
        Rc::new(move |window, cx| {
            let Some(game) = library.read(cx).game(&id) else { return };
            if game.stamp == stamp && runs.read(cx).launchable(game) {
                ask.update(cx, |ask, cx| ask.launch(id.clone(), support, window, cx));
            }
        })
    }

    fn play_alone(&self, id: &GameId) -> Run {
        let (ask, id) = (self.ask.clone(), id.clone());
        Rc::new(move |window, cx| ask.update(cx, |ask, cx| ask.play_alone(&id, window, cx)))
    }

    fn toggle_star(&self, id: &GameId) -> Run {
        let (star, id) = (self.star.clone(), id.clone());
        Rc::new(move |_, cx| star(&id, cx))
    }

    fn toggle_hidden(&self, id: &GameId) -> Run {
        let (library, trainers, id) = (self.library.clone(), self.trainers.clone(), id.clone());
        Rc::new(move |window, cx| toggle_hidden(&library, &trainers, &id, window, cx))
    }
}

fn reveal(folder: Option<&Path>) -> Run {
    let folder = folder.map(Path::to_owned);
    Rc::new(move |_, cx| {
        if let Some(folder) = &folder {
            cx.open_with_system(folder);
        }
    })
}
