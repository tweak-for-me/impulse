//! A table's records as cheats: what the sheet lists, and what each cheat sets in CE. Built in one pass, so the run
//! sets exactly what the sheet shows.

mod place;
#[cfg(test)]
mod tests;
mod value;

use std::collections::{HashMap, HashSet};

use icu_normalizer::ComposingNormalizerBorrowed;
use model::{Args, Cheat, Chord, Kind, Shown, Text};

use crate::{
    engine::{Hotkey, Record},
    texts::{FREEZE, UNSUPPORTED_LUA, UNSUPPORTED_OTHER, text},
};
use place::{Place, blocks, kids, notes, place, switcher};
use value::{Plain, Value, lua_values, value, writes};

/// A table's records as CE read them, and whether its file has a start script, which a read never runs.
#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Records {
    #[serde(rename = "records")]
    pub list: Vec<Record>,
    #[serde(default)]
    pub script: bool,
}

pub struct Mapped {
    pub cheats: Vec<Cheat>,
    /// By `Cheat::key`.
    pub bindings: HashMap<String, Binding>,
    /// The names of the listed records that run Lua, whether or not the table is trusted.
    pub lua: Vec<String>,
    /// The file's start script, run only when the table is trusted.
    pub script: bool,
}

/// What setting a cheat does to its record.
#[derive(Debug, PartialEq)]
pub enum Binding {
    /// Activation: a hook on or off, a value frozen.
    Active(i64),
    /// A script that switches itself off again: on, after off if CE has not switched it off yet.
    Press(i64),
    /// The value, an integer unless `float`; CE reads it in hex when the record shows hex.
    Value { record: i64, float: bool, hex: bool },
    /// The value: the list's entry at the index sent.
    Choice { record: i64, values: Vec<String> },
    /// One of the table's hotkeys, run by CE as its key would: it sets or steps the value in the game.
    Hotkey { record: i64, hotkey: i64 },
    /// A text the user types, at most `size` of its form's units.
    Text { record: i64, form: Form, size: Option<u32> },
}

/// How CE stores a text.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Form {
    /// Counted in UTF-8 bytes: CE writes an ANSI string's text so.
    Utf8,
    /// Counted in UTF-16 units.
    Utf16,
    /// Hex bytes, `??` for one kept; CE reads them in hex only when the record shows hex.
    Bytes { hex: bool },
}

/// `trusted`: the user let the table's Lua run, so its Lua records map as the rest.
pub fn map(records: &Records, trusted: bool) -> Mapped {
    // The first of a repeated id stands for it everywhere.
    let mut seen = HashSet::new();
    let unique: Vec<&Record> = records.list.iter().filter(|record| seen.insert(record.id)).collect();
    let by_id: HashMap<i64, &Record> = unique.iter().map(|&record| (record.id, record)).collect();
    let runs = lua(&unique, &by_id);
    let places: Vec<Option<Place>> = unique.iter().map(|record| place(record, &by_id)).collect();
    // A hook something waits on keeps its state, even one that switches itself off.
    let waited: HashSet<i64> = places.iter().flatten().filter_map(|place| place.parent).collect();
    let kids = kids(&unique);
    let mut blocks = blocks(&kids);
    let mut mapped = Mapped { cheats: Vec::new(), bindings: HashMap::new(), lua: Vec::new(), script: records.script };
    for (&record, place) in unique.iter().zip(places) {
        let Some(place) = place else { continue };
        let (runs_lua, valued) = (runs.contains(&record.id), lua_values(record));
        if runs_lua || valued {
            mapped.lua.push(author_name(record));
        }
        let runs_lua = runs_lua && !trusted;
        // A category: its name is on its records.
        if record.group && !record.hook && !runs_lua {
            continue;
        }
        let first = mapped.cheats.len();
        let mapping = Mapping { place: &place, by_id: &by_id, trusted, waited: waited.contains(&record.id) };
        if runs_lua || !mapped.sets(record, &mapping) {
            // Listed so the user sees what the table holds, never set.
            let unknown = place.cheat(record.id.to_string(), name(record), Kind::Unknown);
            let unsupported = Some(unsupported(runs_lua || valued && !trusted));
            mapped.cheats.push(Cheat { shown: Shown { unsupported, ..unknown.shown }, ..unknown });
        }
        // The record's own row is the first added.
        if let Some(main) = mapped.cheats.get_mut(first) {
            main.instructions = notes(record, &kids);
            main.shown.block = blocks.remove(&record.id);
        }
    }
    mapped
}

impl Mapped {
    /// The cheats that set something: one without a key is shown only.
    pub fn setting(&self) -> impl Iterator<Item = &Cheat> {
        self.cheats.iter().filter(|cheat| cheat.key.is_some())
    }

    pub fn count(&self) -> u32 {
        self.setting().count() as u32
    }

    /// Adds what `record` sets: a hook's toggle or press, or a value with its freeze and hotkey buttons; `false` for
    /// neither.
    fn sets(&mut self, record: &Record, mapping: &Mapping) -> bool {
        let place = mapping.place;
        let (id, name) = (record.id.to_string(), name(record));
        let (toggle, switched) = (action(record, "mrhToggleActivation"), switcher(record, mapping.by_id).is_some());
        if record.hook {
            // One its parent switches has no toggle of its own.
            if !switched {
                let (cheat, binding) = if record.once && !mapping.waited {
                    (Cheat { args: pressed(), ..place.cheat(id, name, Kind::Button) }, Binding::Press(record.id))
                } else {
                    (place.cheat(id, name, Kind::Toggle), Binding::Active(record.id))
                };
                self.add(Cheat { hotkeys: vec![chord(toggle)], ..cheat }, binding);
            }
            return true;
        }
        let Some(Value { kind, args, binding, plain }) = value(record, mapping.trusted) else { return false };
        self.add(Cheat { args, ..place.cheat(id.clone(), name.clone(), kind) }, binding);
        if !switched {
            // Plain text, as the table's own names: most tables are in English.
            let named = toggle.map(|hotkey| clean(&hotkey.name)).filter(|named| !named.is_empty());
            let label = named.clone().map_or_else(|| text(FREEZE), Text::Plain);
            let frozen = place.cheat(format!("{id}/freeze"), named.unwrap_or_else(|| format!("Freeze {name}")), Kind::Toggle);
            let frozen = acting(frozen, &id, label);
            self.add(Cheat { hotkeys: vec![chord(toggle)], ..frozen }, Binding::Active(record.id));
        }
        self.buttons(record, place, &name, plain);
        true
    }

    /// A button per hotkey that writes the value. CE runs the first hotkey of an id, and sets its value as it would a
    /// typed one.
    fn buttons(&mut self, record: &Record, place: &Place, name: &str, plain: Plain) {
        let mut ids = HashSet::new();
        let first = record.hotkeys.iter().filter(|hotkey| ids.insert(hotkey.id));
        let taken = first.filter(|hotkey| plain.accepts(&hotkey.value));
        // A text is set, never stepped.
        let writing = |hotkey: &Hotkey| writes(&hotkey.action).filter(|&sign| sign == '=' || !matches!(plain, Plain::Text));
        for (hotkey, sign) in taken.filter_map(|hotkey| Some((hotkey, writing(hotkey)?))) {
            let named = Some(clean(&hotkey.name)).filter(|named| !named.is_empty());
            let (named, label) = match named {
                Some(named) => (named.clone(), named),
                None => {
                    let label = format!("{sign} {}", hotkey.value);
                    (format!("{name} {label}"), label)
                }
            };
            let button = place.cheat(format!("{}/hotkey/{}", record.id, hotkey.id), named, Kind::Button);
            let button = acting(button, &record.id.to_string(), Text::Plain(label));
            let binding = Binding::Hotkey { record: record.id, hotkey: hotkey.id };
            self.add(Cheat { args: pressed(), hotkeys: vec![chord(Some(hotkey))], ..button }, binding);
        }
    }

    /// A row that sets something, keyed by its id.
    fn add(&mut self, cheat: Cheat, binding: Binding) {
        self.bindings.insert(cheat.id.clone(), binding);
        self.cheats.push(Cheat { key: Some(cheat.id.clone()), ..cheat });
    }
}

/// What mapping a record takes beyond the record.
struct Mapping<'a> {
    place: &'a Place,
    by_id: &'a HashMap<i64, &'a Record>,
    trusted: bool,
    /// A record below waits on its activation.
    waited: bool,
}

/// A button's: what it sends pressed.
fn pressed() -> Args {
    Args { pressed: 1., ..Args::default() }
}

/// `cheat` drawn on the row of the value `value`, as `label`.
fn acting(cheat: Cheat, value: &str, label: Text) -> Cheat {
    Cheat { shown: Shown { action: Some((value.to_owned(), label)), ..cheat.shown }, ..cheat }
}

/// What a record that is never set holds, in words.
fn unsupported(runs_lua: bool) -> Text {
    text(if runs_lua { UNSUPPORTED_LUA } else { UNSUPPORTED_OTHER })
}

/// Records whose activation runs a `{$lua}` script: their own, or one CE activates along with them.
fn lua(records: &[&Record], by_id: &HashMap<i64, &Record>) -> HashSet<i64> {
    let mut lua = HashSet::new();
    for &record in records.iter().filter(|record| record.lua) {
        let mut next = Some(record);
        // Ends: an id is marked once.
        while let Some(up) = next.filter(|up| lua.insert(up.id)) {
            next = switcher(up, by_id);
        }
    }
    lua
}

/// Exact: a freeze that lets the value rise or fall (`...AllowIncrease`) is no plain toggle.
fn action<'a>(record: &'a Record, action: &str) -> Option<&'a Hotkey> {
    record.hotkeys.iter().find(|hotkey| hotkey.action == action)
}

fn chord(hotkey: Option<&Hotkey>) -> Option<Chord> {
    let vks: Option<Vec<u16>> = hotkey?.keys.iter().map(|&vk| u16::try_from(vk).ok()).collect();
    Chord::from_vks(&vks?)
}

fn author_name(record: &Record) -> String {
    Some(clean(&record.name)).filter(|name| !name.is_empty()).unwrap_or_else(|| format!("#{}", record.id))
}

fn name(record: &Record) -> String {
    let original = author_name(record);
    let mut title = original.as_str();
    for &mark in b"=-<>#*~_" {
        let run = [mark; 3];
        if title.as_bytes().starts_with(&run) {
            title = title.trim_start_matches(char::from(mark));
        }
        if title.as_bytes().ends_with(&run) {
            title = title.trim_end_matches(char::from(mark));
        }
    }
    let title = title.trim();
    if title.is_empty() || title.len() == original.len() { original } else { title.to_owned() }
}

/// NFKC: tables write names in math-bold letters our fonts lack.
fn clean(text: &str) -> String {
    ComposingNormalizerBorrowed::new_nfkc().normalize(text).trim().to_owned()
}
