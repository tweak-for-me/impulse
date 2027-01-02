//! Search everywhere (Ctrl+K): one field over what its providers list as it opens (games, the open game's actions,
//! Settings, HELP), ranked as one. A provider is a slice's; `Page` gives them in the order their groups show.

mod palette;

use gpui_kit::{App, SharedString};

pub use palette::Search;

use crate::ui::{Credit, Run};

/// Which row comes first among equal matches: what the user has, then Settings, what they could get, how it works.
#[derive(Clone, Copy)]
pub enum Tier {
    /// A listed game, the open game's commands, the library's actions.
    Library,
    Settings,
    /// A title with a trainer not in the library.
    Catalog,
    Help,
}

/// A row of the search.
pub struct Item {
    pub name: SharedString,
    /// Lower case: its name, then what else it is found by (aliases, a hint, its section), a line each.
    pub search: String,
    /// The same in English while the user reads another language, else empty.
    pub english: String,
    /// Where it is or whose it is: a store, a game, a Settings page. Not shown under a head that says the same.
    pub tag: SharedString,
    /// Words before the tag: a trainer's mod count.
    pub meta: Option<SharedString>,
    pub icon: Option<&'static str>,
    /// The plugin it is from: its picture is in place of an icon.
    pub credit: Option<Credit>,
    pub tier: Tier,
    /// Runs once the search closed; it checks itself that what it acts on is still there.
    pub run: Run,
}

impl Item {
    /// A row that does something, found by its name, its tag (the game it acts on) and its English (`ui::text::english`).
    pub fn command(name: SharedString, english: String, tag: SharedString, icon: &'static str, run: Run) -> Self {
        Self {
            search: format!("{name}\n{tag}").to_lowercase(),
            name,
            english,
            tag,
            meta: None,
            icon: Some(icon),
            credit: None,
            tier: Tier::Library,
            run,
        }
    }

    /// A plugin's row, found by `about` (what it acts on) too.
    pub fn credited(name: SharedString, about: &str, credit: &Credit, run: Run) -> Self {
        let search = format!("{name}\n{}\n{about}", credit.name).to_lowercase();
        let (tag, credit) = (credit.name.clone(), Some(credit.clone()));
        Self { search, name, english: String::new(), tag, meta: None, icon: None, credit, tier: Tier::Library, run }
    }
}

/// What a provider lists as the search opens.
#[derive(Default)]
pub struct Found {
    pub items: Vec<Item>,
    /// Before anything is typed: a head over some of `items`, by index.
    pub groups: Vec<(SharedString, Vec<usize>)>,
}

/// A slice's share of the search, asked each time it opens.
pub trait Provider {
    fn find(&self, cx: &App) -> Found;
}
