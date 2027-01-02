//! Each topic as its owners have it now. Targets are handles; an id, a path, a source or a failure's text never goes in, and
//! a name the user typed only where an operation needs it: a collection's.

use std::{
    collections::HashMap,
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};

use client::{
    library::{Game, Support},
    trainer::Sheet,
};
use gpui_kit::App;
use model::{
    Cheat, Image, Kind,
    automation::{self, Switch},
};
use serde_json::{Value, json};

use super::{Target, Topics};
use crate::ui::text::{lately, spent};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Topic {
    Run,
    Game,
    Games,
    Sheet,
    Values,
    Map,
    Player,
    Settings,
}

impl Topic {
    pub const ALL: [Self; 8] = [Self::Run, Self::Game, Self::Games, Self::Sheet, Self::Values, Self::Map, Self::Player, Self::Settings];

    pub fn permission(self) -> &'static str {
        match self {
            Self::Run => automation::READ_RUN,
            Self::Game => automation::READ_GAME,
            Self::Games => automation::READ_GAMES,
            Self::Sheet => automation::READ_SHEET,
            Self::Values => automation::READ_VALUES,
            Self::Map => automation::READ_MAP,
            Self::Player => automation::READ_PLAYER,
            Self::Settings => automation::READ_SETTINGS,
        }
    }

    /// Its key in the snapshot.
    pub fn key(self) -> &'static str {
        self.permission().trim_start_matches("read.")
    }
}

impl Topics {
    pub(super) fn read(&mut self, topic: Topic, cx: &App) -> Value {
        match topic {
            Topic::Run => self.run(cx),
            Topic::Game => self.opened(cx).map(|game| self.game(game, cx)).unwrap_or_default(),
            Topic::Games => self.games(cx),
            Topic::Sheet => self.sheet(cx).unwrap_or_default(),
            Topic::Values => self.values(cx).unwrap_or_default(),
            Topic::Map => self.map(cx).unwrap_or_default(),
            Topic::Player => self.place(cx).unwrap_or_default(),
            Topic::Settings => {
                let prefs = self.settings.read(cx).prefs();
                json!({ "with-trainer-only": prefs.is_on(Switch::WithTrainerOnly), "banner": prefs.is_on(Switch::Banner) })
            }
        }
    }

    fn run(&mut self, cx: &App) -> Value {
        let runs = self.runs.read(cx);
        let state = if runs.live_game().is_some() {
            "live"
        } else if runs.is_stopping() {
            "stopping"
        } else if runs.is_active() {
            "starting"
        } else {
            "idle"
        };
        let live: Vec<u64> = runs.live_slots().map(|slot| self.handles.of(Target::Run(slot.id))).collect();
        let game = runs.game().map(|game| self.handles.of(Target::Game(game.clone())));
        // A name is a game's: for those who may read one.
        let named = self.shows(&[Topic::Game, Topic::Games]);
        let name = runs.game().filter(|_| named).and_then(|game| self.library.read(cx).game(game)).map(|game| &*game.name);
        // Seconds since 1970, as `time.now` is.
        let since = runs.since().and_then(|since| SystemTime::now().checked_sub(since.elapsed())?.duration_since(UNIX_EPOCH).ok());
        let since = since.map(|since| since.as_secs_f64().round());
        json!({ "active": runs.is_active(), "state": state, "game": game, "name": name, "since": since, "live": live })
    }

    /// Not a catalog game the user browses: no operation reaches one.
    fn opened<'a>(&self, cx: &'a App) -> Option<&'a Arc<Game>> {
        let library = self.library.read(cx);
        library.game(library.open_id()?)
    }

    fn game(&mut self, game: &Game, cx: &App) -> Value {
        let profile = self.trainers.read(cx).game_profile(&game.id);
        let mut row = game_row(self.handles.of(Target::Game(game.id.clone())), game, profile.favorite);
        if profile.sessions > 0 {
            let told = json!({ "at": profile.played_at, "when": lately(cx, profile.played_at), "seconds": profile.played, "spent": spent(cx, profile.played) });
            row["played"] = told;
        }
        row
    }

    /// The picture a row names (`game_row`), for those who may read one: a run tells its game's handle to any.
    pub fn art(&self, name: &str, cx: &App) -> Option<Image> {
        if !self.shows(&[Topic::Game, Topic::Games]) {
            return None;
        }
        let (handle, kind) = name.split_once(':')?;
        let Target::Game(id) = self.handles.get(handle.parse().ok()?)? else { return None };
        let game = self.library.read(cx).game(id)?;
        match kind {
            "cover" => &game.cover,
            "hero" => &game.hero,
            "icon" => &game.thumbnail,
            _ => return None,
        }
        .clone()
    }

    /// Without the hidden ones, as every list has it.
    fn games(&mut self, cx: &App) -> Value {
        let trainers = self.trainers.read(cx);
        let listed = self.library.read(cx).games().iter().filter(|game| !trainers.game_profile(&game.id).hidden);
        listed.map(|game| self.game(game, cx)).collect()
    }

    fn sheet(&mut self, cx: &App) -> Option<Value> {
        let game = &self.opened(cx)?.id;
        let trainers = self.trainers.read(cx);
        let sheet = trainers.sheet(game)?;
        let kept = trainers.profiles().trainer(&sheet.trainer).collections.iter();
        let mut within: HashMap<&str, Vec<u64>> = HashMap::new();
        for kept in kept.clone() {
            let handle = self.collection(sheet, kept.id);
            kept.mods.keys().chain(&kept.bare).for_each(|id| within.entry(id).or_default().push(handle));
        }
        let cheats = sheet.cheats().iter().enumerate();
        let cheats: Vec<Value> = cheats
            .map(|(at, cheat)| {
                let mut row = cheat_row(at, cheat, sheet.parent(at), sheet.collects(at));
                row["in"] = within.get(&*cheat.id).cloned().into();
                row
            })
            .collect();
        let collections: Vec<Value> = kept
            .map(|kept| json!({ "collection": self.collection(sheet, kept.id), "name": kept.name, "mods": kept.mods.len() + kept.bare.len() }))
            .collect();
        let run = self.runs.read(cx).live_id(game, cx).map(|run| self.handles.of(Target::Run(run)));
        Some(json!({ "run": run, "game": self.handles.of(Target::Game(game.clone())), "cheats": cheats, "collections": collections }))
    }

    /// As asked for, by cheat, and which are on: reading the game's own would keep asking the trainer.
    fn values(&mut self, cx: &App) -> Option<Value> {
        let game = &self.opened(cx)?.id;
        let sheet = self.trainers.read(cx).sheet(game)?;
        let run = self.runs.read(cx).live_id(game, cx);
        let values: Vec<Option<f64>> = (0..).zip(&sheet.values).map(|(at, value)| sheet.collects(at).then_some(*value)).collect();
        // One taken away leaves its mods on.
        let kept = &self.trainers.read(cx).profiles().trainer(&sheet.trainer).collections;
        let on = sheet.activated().filter(|on| run.is_some() && kept.iter().any(|kept| kept.id == on.collection));
        let on = on.map(|active| self.collection(sheet, active.collection));
        let active: Vec<usize> = (0..sheet.values.len()).filter(|&at| sheet.is_on(at)).collect();
        Some(json!({ "run": run.map(|run| self.handles.of(Target::Run(run))), "values": values, "on": active, "collection": on }))
    }

    fn collection(&mut self, sheet: &Sheet, id: u32) -> u64 {
        self.handles.of(Target::Collection(sheet.trainer.clone(), id))
    }

    fn map(&mut self, cx: &App) -> Option<Value> {
        let (map, name, tally) = self.maps.read(cx).progress(cx)?;
        Some(json!({ "map": self.handles.of(Target::Map(map)), "name": name, "found": tally.found, "total": tally.total }))
    }

    /// In the trainer's coordinates, only while a map asks for the place anyway. An axis the trainer does not tell is null.
    fn place(&self, cx: &App) -> Option<Value> {
        let (_, run) = self.runs.read(cx).live_run()?;
        let tracker = run.location_tracker()?.read(cx);
        let [x, y, z] = tracker.place().filter(|_| tracker.wanted())?;
        Some(json!({ "x": x, "y": y, "z": z }))
    }
}

/// A picture is a name only its own screens can show: an address may hold an account's or a folder's name.
pub(super) fn game_row(handle: u64, game: &Game, favorite: bool) -> Value {
    let state = match game.support {
        Support::Ready | Support::Unverified | Support::NotChecked => "ready",
        Support::UpdatePending => "update",
        Support::NoTrainer => "none",
    };
    let art = |kind: &str, image: &Option<Image>| image.as_ref().map(|_| format!("art:{handle}:{kind}"));
    json!({
        "game": handle,
        "name": &*game.name,
        "favorite": favorite,
        "mods": game.mods,
        "state": state,
        "store": game.store.as_deref(),
        "cover": art("cover", &game.cover),
        "hero": art("hero", &game.hero),
        "icon": art("icon", &game.thumbnail),
        "played": null,
    })
}

pub(super) fn cheat_row(at: usize, cheat: &Cheat, parent: Option<usize>, settable: bool) -> Value {
    let kind = match cheat.kind {
        Kind::Toggle => "toggle",
        Kind::Number => "number",
        Kind::Slider => "slider",
        Kind::Button => "button",
        Kind::Selection => "selection",
        Kind::Readout => "readout",
        Kind::Text => "text",
        Kind::Unknown => "unknown",
    };
    let args = &cheat.args;
    let option = |(at, label): (usize, &String)| json!({ "value": args.option_value(at), "label": label });
    let options: Vec<Value> = args.options.iter().enumerate().map(option).collect();
    json!({
        "cheat": at,
        "name": cheat.name,
        "kind": kind,
        "note": cheat.description.as_deref().and_then(|note| note.lines().next()),
        "category": cheat.category,
        "parent": parent,
        "settable": settable,
        "min": args.min,
        "max": args.max,
        "step": args.step,
        "options": options,
    })
}
