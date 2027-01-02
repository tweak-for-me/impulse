use client::library::{Choice, Game, GameId, Support, Tab};
use gpui_kit::SharedString;
use model::{EngineId, Offer, Ref, SourceId};
use tweak_ui::Role;

use super::{Engine, Look, Mark, Run, Words, marks};

fn engine(id: &str, tag: &str, role: Role) -> Engine {
    Engine { id: EngineId::new(id).unwrap(), tag: tag.into(), role }
}

fn words() -> Words {
    Words { live: "Live".into(), waiting: "Waiting".into(), outdated: "May not work".into(), no_trainer: "No trainer".into() }
}

/// A tab of `engine` holding `held` trainers.
fn tab(engine: &str, held: usize) -> Tab {
    let choice = |at: usize| {
        let id = Ref::new(&SourceId::new("src").unwrap(), &format!("{engine}{at}"));
        let offer = Offer { id, engine: EngineId::new(engine).unwrap(), cheats: 1, builds: None, revision: None, retired: false };
        Choice { offer, name: "T".into(), record: None, asset: None }
    };
    Tab { engine: EngineId::new(engine).unwrap(), current: Some(choice(0)), kept: (1..held).map(choice).collect() }
}

fn game(tabs: Vec<Tab>, in_use: Option<&str>, support: Support) -> Game {
    Game {
        id: GameId::parse("exe:c:/g.exe").unwrap(),
        name: "G".into(),
        search: "g".into(),
        store: None,
        support,
        mods: 0,
        stamp: Default::default(),
        cover: None,
        hero: None,
        spare: None,
        thumbnail: None,
        record: None,
        engine: in_use.map(|id| EngineId::new(id).unwrap()),
        tabs,
        releases: Vec::new(),
        parts: Vec::new(),
        picked: None,
        process: None,
        install: None,
        other: None,
        page: None,
        stores: Vec::new(),
    }
}

fn shown(game: &Game, run: Run, engines: &[Engine], alone_marked: bool) -> (Vec<(String, Role, bool)>, bool) {
    let words = words();
    let look = Look { engines, words: &words, alone_marked };
    let (marks, faint) = marks(game, run, &look, |tag, held| SharedString::from(format!("{tag} {held}")));
    (marks.into_iter().map(|Mark { word, role, framed }| (word.to_string(), role, framed)).collect(), faint)
}

fn both() -> [Engine; 2] {
    [engine("wand", "Wand", Role::Mark), engine("tables", "CE", Role::Info)]
}

#[test]
fn the_run_comes_first_then_the_engine_in_use_washed_then_the_others_framed() {
    let game = game(vec![tab("wand", 1), tab("tables", 2)], Some("tables"), Support::Ready);
    let (marks, faint) = shown(&game, Run::Live, &both(), false);
    let expected = [("Live", Role::Accent, false), ("CE 2", Role::Info, false), ("Wand", Role::Mark, true)];
    assert_eq!(marks, expected.map(|(word, role, framed)| (word.to_owned(), role, framed)));
    assert!(!faint);
}

#[test]
fn a_waiting_run_and_an_outdated_trainer_come_before_the_engines() {
    let game = game(vec![tab("wand", 1)], Some("wand"), Support::UpdatePending);
    let (marks, _) = shown(&game, Run::Waiting, &both(), false);
    let words: Vec<_> = marks.iter().map(|(word, _, framed)| (word.as_str(), *framed)).collect();
    assert_eq!(words, [("Waiting", true), ("May not work", false), ("Wand", false)]);
}

#[test]
fn a_retired_trainer_is_not_marked_outdated() {
    let mut game = game(vec![tab("wand", 1)], Some("wand"), Support::UpdatePending);
    game.tabs[0].current.as_mut().unwrap().offer.retired = true;
    let (marks, _) = shown(&game, Run::Idle, &both(), false);
    assert_eq!(marks, [("Wand".to_owned(), Role::Mark, false)]);
}

#[test]
fn no_trainer_shows_as_words_only_and_the_name_goes_faint() {
    let game = game(Vec::new(), None, Support::NoTrainer);
    assert_eq!(shown(&game, Run::Idle, &both(), false), (vec![("No trainer".to_owned(), Role::Neutral, true)], true));
}

#[test]
fn an_engine_off_counts_for_nothing() {
    let game = game(vec![tab("tables", 1)], None, Support::NoTrainer);
    let wand = [engine("wand", "Wand", Role::Mark)];
    assert_eq!(shown(&game, Run::Idle, &wand, false), (vec![("No trainer".to_owned(), Role::Neutral, true)], true));
}

#[test]
fn one_engine_on_marks_its_games_only_without_a_catalog() {
    let game = game(vec![tab("tables", 1)], Some("tables"), Support::NoTrainer);
    let tables = [engine("tables", "CE", Role::Info)];
    assert_eq!(shown(&game, Run::Idle, &tables, true).0, [("CE".to_owned(), Role::Info, false)]);
    assert_eq!(shown(&game, Run::Idle, &tables, false), (Vec::new(), false));
}
