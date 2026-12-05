//! A table's records as cheats: what the sheet lists, and what each cheat sets in CE. Built in one pass, so the run
//! sets exactly what the sheet shows.

#[cfg(test)]
mod tests;

use std::collections::{HashMap, HashSet, hash_map::Entry};

use icu_normalizer::ComposingNormalizerBorrowed;
use model::{Args, Cheat, Chord, Kind, Text};

use crate::engine::{Hotkey, Record};

const SCRIPT: &str = "vtAutoAssembler";
/// Past 2^53 an f64 skips integers.
const EXACT: f64 = 9_007_199_254_740_992.;

pub struct Mapped {
    pub cheats: Vec<Cheat>,
    /// By `Cheat::key`.
    pub bindings: HashMap<String, Binding>,
}

/// What setting a cheat does to its record.
#[derive(Debug, PartialEq)]
pub enum Binding {
    /// Activation: a hook on or off, a value frozen.
    Active(i64),
    /// The value, an integer unless `float`; CE reads it in hex when the record shows hex.
    Value { record: i64, float: bool, hex: bool },
    /// The value: the list's entry at the index sent.
    Choice { record: i64, values: Vec<String> },
    /// The value one of the table's hotkeys sets, as the table wrote it.
    Preset { record: i64, value: String },
}

/// Where a record shows.
struct Place {
    /// The innermost plain group's id, with the groups' names outer first.
    category: Option<(i64, String)>,
    /// The nearest hook above: its activation comes first.
    parent: Option<i64>,
}

/// `freeze` names a value's freeze from the value's name, when the table names none.
pub fn map(records: &[Record], freeze: impl Fn(&str) -> String) -> Mapped {
    // The first of a repeated id stands for it everywhere.
    let mut seen = HashSet::new();
    let unique: Vec<&Record> = records.iter().filter(|record| seen.insert(record.id)).collect();
    let by_id: HashMap<i64, &Record> = unique.iter().map(|&record| (record.id, record)).collect();
    let lua = lua(&unique, &by_id);
    let mut mapped = Mapped { cheats: Vec::new(), bindings: HashMap::new() };
    for &record in &unique {
        let Some(place) = place(record, &by_id) else { continue };
        let row = |id: String, name: String, kind: Kind| Cheat {
            key: None,
            id,
            name,
            category: place.category.as_ref().map_or_else(String::new, |(id, _)| id.to_string()),
            category_name: place.category.as_ref().map(|(_, name)| Text::Plain(name.clone())),
            kind,
            args: Args::default(),
            hotkeys: Vec::new(),
            instructions: None,
            description: None,
            parent: place.parent.map(|id| id.to_string()),
        };
        let (id, name, runs_lua) = (record.id.to_string(), name(record), lua.contains(&record.id));
        let toggle = action(record, "mrhToggleActivation");
        if hook(record) && !runs_lua {
            mapped.add(Cheat { hotkeys: vec![chord(toggle)], ..row(id, name, Kind::Toggle) }, Binding::Active(record.id));
        } else if record.group && !runs_lua {
            // A category: its name is on its records.
        } else if let Some(value) = (!runs_lua).then(|| value(record)).flatten() {
            let main = row(id.clone(), name.clone(), Kind::Unknown);
            mapped.add(Cheat { kind: value.kind, args: value.args, hotkeys: value.hotkeys, ..main }, value.binding);
            let named = toggle.map(|hotkey| clean(&hotkey.name)).filter(|named| !named.is_empty());
            let frozen = row(format!("{id}/freeze"), named.unwrap_or_else(|| freeze(&name)), Kind::Toggle);
            mapped.add(Cheat { hotkeys: vec![chord(toggle)], ..frozen }, Binding::Active(record.id));
            for preset in record.hotkeys.iter().filter(|hotkey| hotkey.action == "mrhSetValue") {
                let named = Some(clean(&preset.name)).filter(|named| !named.is_empty());
                let button =
                    row(format!("{id}/hotkey/{}", preset.id), named.unwrap_or_else(|| format!("{name} = {}", preset.value)), Kind::Button);
                let args = Args { pressed: 1., ..Args::default() };
                let binding = Binding::Preset { record: record.id, value: preset.value.clone() };
                mapped.add(Cheat { args, hotkeys: vec![chord(Some(preset))], ..button }, binding);
            }
        } else {
            // Listed so the user sees what the table holds, never set.
            mapped.cheats.push(row(id, name, Kind::Unknown));
        }
    }
    mapped
}

impl Mapped {
    /// A row that sets something, keyed by its id; a repeat (a hotkey id twice in a damaged table) is dropped.
    fn add(&mut self, cheat: Cheat, binding: Binding) {
        if let Entry::Vacant(slot) = self.bindings.entry(cheat.id.clone()) {
            slot.insert(binding);
            self.cheats.push(Cheat { key: Some(cheat.id.clone()), ..cheat });
        }
    }
}

/// Records whose activation runs a `{$lua}` script: their own, or one CE activates along with them.
fn lua(records: &[&Record], by_id: &HashMap<i64, &Record>) -> HashSet<i64> {
    let mut lua = HashSet::new();
    for &record in records.iter().filter(|record| record.lua) {
        let mut next = Some(record);
        // Ends: an id is marked once.
        while let Some(up) = next.filter(|up| lua.insert(up.id)) {
            next = up.parent.and_then(|id| by_id.get(&id).copied()).filter(|parent| has(parent, "moActivateChildrenAsWell"));
        }
    }
    lua
}

/// `None` when a record above hides it for good.
fn place(record: &Record, by_id: &HashMap<i64, &Record>) -> Option<Place> {
    let (mut groups, mut parent) = (Vec::new(), None);
    let mut above = record.parent.and_then(|id| by_id.get(&id));
    // Bounded: a chain longer than the table is a loop in a damaged copy.
    for _ in 0..by_id.len() {
        let Some(&up) = above else { break };
        if has(up, "moAlwaysHideChildren") {
            return None;
        }
        if hook(up) {
            parent.get_or_insert(up.id);
        } else if up.group {
            groups.push(up);
        }
        above = up.parent.and_then(|id| by_id.get(&id));
    }
    let names = || groups.iter().rev().map(|group| name(group)).collect::<Vec<_>>().join(" / ");
    Some(Place { category: groups.first().map(|inner| (inner.id, names())), parent })
}

/// A script, or a group that switches its records with it: what lies under it waits on its activation.
fn hook(record: &Record) -> bool {
    record.kind == SCRIPT || record.group && has(record, "moActivateChildrenAsWell")
}

struct Value {
    kind: Kind,
    args: Args,
    hotkeys: Vec<Option<Chord>>,
    binding: Binding,
}

/// A number or a list; `None` for a kind that is neither.
fn value(record: &Record) -> Option<Value> {
    let (args, float) = number(record)?;
    if !record.choices.is_empty() {
        let options = record.choices.iter().map(|choice| clean(&choice.name)).collect();
        let values = record.choices.iter().map(|choice| choice.value.clone()).collect();
        let args = Args { options, ..Args::default() };
        // CE's step keys add to the value, not move along the list: left unbound.
        return Some(Value { kind: Kind::Selection, args, hotkeys: Vec::new(), binding: Binding::Choice { record: record.id, values } });
    }
    let (down, up) = (action(record, "mrhDecreaseValue"), action(record, "mrhIncreaseValue"));
    let amounts: Vec<Option<f64>> = [down, up].into_iter().flatten().map(|hotkey| amount(record, &hotkey.value)).collect();
    // The control steps both ways by one amount: keys that step by two are left unbound.
    let step = amounts.first().copied().flatten().filter(|by| amounts.iter().all(|other| *other == Some(*by)));
    let hotkeys = if step.is_some() { vec![chord(down), chord(up)] } else { Vec::new() };
    let binding = Binding::Value { record: record.id, float, hex: record.hex };
    Some(Value { kind: Kind::Number, args: Args { step: step.or(args.step), ..args }, hotkeys, binding })
}

/// A positive step as CE reads it: in hex when the record shows hex.
fn amount(record: &Record, text: &str) -> Option<f64> {
    let text = text.trim();
    let amount = if record.hex { u32::from_str_radix(text, 16).ok().map(f64::from) } else { text.parse().ok() };
    amount.filter(|amount| *amount > 0.)
}

/// The bounds its type holds and whether it is a float; `None` for a type not a number.
fn number(record: &Record) -> Option<(Args, bool)> {
    let (min, max) = match (record.kind.as_str(), record.signed) {
        ("vtSingle" | "vtDouble", _) => return Some((Args::default(), true)),
        ("vtByte", false) => (0., u8::MAX.into()),
        ("vtByte", true) => (i8::MIN.into(), i8::MAX.into()),
        ("vtWord", false) => (0., u16::MAX.into()),
        ("vtWord", true) => (i16::MIN.into(), i16::MAX.into()),
        ("vtDword", false) => (0., u32::MAX.into()),
        ("vtDword", true) => (i32::MIN.into(), i32::MAX.into()),
        ("vtQword", false) => (0., EXACT),
        ("vtQword", true) => (-EXACT, EXACT),
        _ => return None,
    };
    Some((Args { min: Some(min), max: Some(max), step: Some(1.), ..Args::default() }, false))
}

/// Exact: a freeze that lets the value rise or fall (`...AllowIncrease`) is no plain toggle.
fn action<'a>(record: &'a Record, action: &str) -> Option<&'a Hotkey> {
    record.hotkeys.iter().find(|hotkey| hotkey.action == action)
}

fn chord(hotkey: Option<&Hotkey>) -> Option<Chord> {
    let vks: Option<Vec<u16>> = hotkey?.keys.iter().map(|&vk| u16::try_from(vk).ok()).collect();
    Chord::from_vks(&vks?)
}

fn has(record: &Record, option: &str) -> bool {
    record.options.trim_matches(['[', ']']).split(',').any(|named| named.trim() == option)
}

fn name(record: &Record) -> String {
    Some(clean(&record.name)).filter(|name| !name.is_empty()).unwrap_or_else(|| format!("#{}", record.id))
}

/// NFKC: tables write names in math-bold letters our fonts lack.
fn clean(text: &str) -> String {
    ComposingNormalizerBorrowed::new_nfkc().normalize(text).trim().to_owned()
}
