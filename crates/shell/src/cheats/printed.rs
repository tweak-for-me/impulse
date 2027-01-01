//! The open game's trainer as the cheat list prints it: its rows, its number fields and the controls it has.

use std::{collections::HashMap, rc::Rc};

use client::{
    bindings::{self, ValueKey},
    library::GameId,
    trainer::{Sheet, SheetId},
};
use gpui_kit::{App, Context, Entity, Focusable, SharedString, Subscription, Window, component::input::InputState};
use i18n::Arg;
use model::{Cheat, Chord, Kind};

use crate::{
    run::RunId,
    ui::{
        key,
        text::{number, t, text, tf},
    },
};

// Room for the largest amounts trainers take.
const INPUT_CHARS: usize = 12;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Bindings {
    None,
    Inline,
    Menu,
}

impl Bindings {
    fn for_row(slots: usize, hosted: bool) -> Self {
        match (slots, hosted) {
            (0, false) => Self::None,
            (1, false) => Self::Inline,
            _ => Self::Menu,
        }
    }
}

/// What a cheat row prints, made once so a frame allocates nothing for it.
pub struct Row {
    pub name: SharedString,
    search: String,
    pub freeze: Option<usize>,
    pub bindings: Bindings,
    /// Its section's name, when it is the first row there.
    pub section: SharedString,
    /// One cap per hotkey slot.
    pub keys: Vec<SharedString>,
    /// Each value key's line ("Set to 2") and cap, in `Sheet::value_keys`' order.
    pub values: Vec<(SharedString, SharedString)>,
    /// How many keys it has (`Sheet::keys_bound`); none while no key is bound.
    pub bound: Option<SharedString>,
    pub tip: Option<SharedString>,
    pub options: Rc<[SharedString]>,
    /// An action's label on its value's row.
    label: Option<SharedString>,
    /// What a cheat that cannot be set is.
    pub unsupported: Option<SharedString>,
}

impl Row {
    pub fn action_label(&self) -> SharedString {
        self.label.as_ref().unwrap_or(&self.name).clone()
    }
}

pub(super) struct Field {
    pub input: Entity<InputState>,
    pub shown: f64,
    pub once: bool,
    pub mounted: bool,
    pub staged: bool,
    pub _typed: Subscription,
}

pub(super) struct Draft {
    pub text: SharedString,
    once: bool,
}

impl Draft {
    fn capture(text: SharedString, once: bool, staged: bool) -> Option<Self> {
        let keep = if once { !text.is_empty() } else { staged };
        keep.then_some(Self { text, once })
    }
}

pub struct Printed {
    pub game: GameId,
    pub sheet: SheetId,
    /// The attempt its fields and staged picks were made under.
    pub run: Option<RunId>,
    pub rows: Vec<Row>,
    pub(super) results: Option<(SharedString, Vec<bool>)>,
    pub(super) fields: HashMap<usize, Field>,
    pub(super) drafts: HashMap<usize, Draft>,
    pub(super) picks: HashMap<usize, usize>,
    /// Controls with an apply button need their own width.
    pub shapes: Vec<(Kind, bool)>,
    pub nested: bool,
    pub unsupported: String,
    /// The trainer's notes, markdown.
    pub notes: Option<SharedString>,
}

impl Printed {
    pub fn new(game: GameId, sheet: &Sheet, cx: &App) -> Self {
        let mut rows: Vec<Row> = sheet
            .cheats()
            .iter()
            .zip(&sheet.hotkeys)
            .zip(&sheet.value_keys)
            .enumerate()
            .map(|(index, ((cheat, slots), keys))| {
                let mut row = row(cheat, slots, keys, cx);
                if !sheet.unsupported(index) {
                    row.freeze = sheet.actions(index).find(|&i| sheet.cheats()[i].kind == Kind::Toggle);
                    let hosted = sheet.actions(index).any(|at| !sheet.hotkeys[at].is_empty());
                    row.bindings = Bindings::for_row(row.keys.len(), hosted);
                    row.bound = bound(sheet, index);
                }
                row
            })
            .collect();
        index_rows(&mut rows, sheet);
        Self {
            game,
            sheet: sheet.id,
            run: None,
            unsupported: kinds_of(rows.iter().filter_map(|r| r.unsupported.as_deref())),
            nested: (0..rows.len()).any(|i| sheet.branch(i).is_some()),
            results: None,
            rows,
            // Actions sit on their value's body line, and what cannot be set has no control.
            shapes: distinct(
                sheet
                    .cheats()
                    .iter()
                    .enumerate()
                    .filter(|&(i, _)| sheet.primary(i) && !sheet.unsupported(i))
                    .map(|(_, cheat)| (cheat.kind, cheat.args.button.is_some() || (cheat.kind == Kind::Number && cheat.args.once))),
            ),
            fields: HashMap::new(),
            drafts: HashMap::new(),
            picks: HashMap::new(),
            notes: sheet.notes.clone().map(SharedString::from),
        }
    }

    pub fn trail(&self, sheet: &Sheet, index: usize) -> SharedString {
        sheet.trail(index, |i| &self.rows[i].section).into()
    }

    pub fn filter(&mut self, sheet: &Sheet, query: SharedString) {
        if query.trim().is_empty() {
            self.results = None;
        } else if self.results.as_ref().is_none_or(|(last, _)| *last != query) {
            let lower = query.to_lowercase();
            let words: Vec<_> = lower.split_whitespace().collect();
            let matches = sheet.search(&words, |i| &self.rows[i].section, |i| &self.rows[i].search);
            self.results = Some((query, matches));
        }
    }

    pub fn attempt(&mut self, run: Option<RunId>) {
        self.run = run;
        self.fields.clear();
        self.picks.clear();
        self.drafts.clear();
    }

    pub fn recap(&mut self, sheet: &Sheet, cx: &App) {
        self.results = None;
        let cheats = sheet.cheats().iter().zip(&sheet.hotkeys).zip(&sheet.value_keys);
        for (index, (row, ((cheat, slots), keys))) in self.rows.iter_mut().zip(cheats).enumerate() {
            row.keys = caps(cheat.kind, slots);
            row.values = values(cheat, keys, cx);
            row.bound = bound(sheet, index);
        }
        index_rows(&mut self.rows, sheet);
    }

    pub fn input(&self, index: usize) -> Option<&Entity<InputState>> {
        self.fields.get(&index).map(|field| &field.input)
    }

    /// The field's text, or the draft kept while its row is away.
    pub fn text(&self, index: usize, cx: &App) -> Option<SharedString> {
        match self.input(index) {
            Some(input) => Some(input.read(cx).value()),
            None => self.drafts.get(&index).map(|draft| draft.text.clone()),
        }
    }

    /// Keep a field through the next prepaint for blur. Without a host only drafts survive.
    pub fn recycle(&mut self, host: Option<&Window>, cx: &App) {
        self.fields.retain(|&index, field| {
            if host.is_some_and(|window| std::mem::take(&mut field.mounted) || field.input.focus_handle(cx).is_focused(window)) {
                return true;
            }
            if let Some(draft) = Draft::capture(field.input.read(cx).value(), field.once, field.staged) {
                self.drafts.insert(index, draft);
            }
            false
        });
    }

    /// A one-time write holds the user's text alone until the session takes it.
    pub fn put(&mut self, index: usize, value: f64, window: &mut Window, cx: &mut App) {
        if self.drafts.get(&index).is_some_and(|draft| !draft.once) {
            self.drafts.remove(&index);
        }
        if let Some(field) = self.fields.get_mut(&index) {
            field.put(value, window, cx);
        }
    }
}

/// Rebuilt only with the sheet or bindings, never when a row scrolls into view.
fn index_rows(rows: &mut [Row], sheet: &Sheet) {
    for index in (0..rows.len()).filter(|&i| sheet.primary(i)) {
        let row = &rows[index];
        let mut search = row.name.to_string();
        let slots = sheet
            .on_row(index)
            .flat_map(|i| sheet.hotkeys[i].iter().zip(&rows[i].keys).filter_map(|(key, cap)| key.is_some().then_some(cap)));
        let values = sheet.value_keys[index].iter().zip(&row.values).filter_map(|(key, (_, cap))| key.chord.is_some().then_some(cap));
        let actions = sheet.actions(index).flat_map(|i| std::iter::once(&rows[i].name).chain(&rows[i].label));
        for part in slots.chain(values).chain(row.tip.iter()).chain(actions) {
            search.push('\n');
            search.push_str(part);
        }
        rows[index].search = search.to_lowercase();
    }
}

impl Field {
    pub(super) fn put(&mut self, value: f64, window: &mut Window, cx: &mut App) {
        if !self.once {
            self.shown = value;
            self.staged = false;
            self.input.update(cx, |input, cx| input.set_value(field_number(value), window, cx));
        }
    }
}

/// A field that takes a text, or hex `bytes`: as many as `size` allows, which the source checks exactly.
pub(super) fn text_input(bytes: bool, size: Option<u32>, window: &mut Window, cx: &mut Context<InputState>) -> InputState {
    let size = size.map(|size| size as usize);
    InputState::new(window, cx).validate(move |text, _| match bytes {
        // Two digits and a space a byte.
        true => text.bytes().all(|b| b.is_ascii_hexdigit() || b == b' ' || b == b'?') && size.is_none_or(|size| text.len() <= size * 3),
        false => size.is_none_or(|size| text.chars().count() <= size),
    })
}

/// Keep editable decimals intact, but not a floating-point tail that would not fit the field.
pub(super) fn field_number(value: f64) -> String {
    let exact = value.to_string();
    if exact.len() <= INPUT_CHARS && exact != "-0" { exact } else { number(value) }
}

/// A field that takes a number as a trainer does.
pub(super) fn number_input(window: &mut Window, cx: &mut Context<InputState>) -> InputState {
    InputState::new(window, cx)
        .validate(|text, _| text.len() <= INPUT_CHARS && text.bytes().all(|b| b.is_ascii_digit() || b == b'-' || b == b'.'))
}

// A long dash: a hyphen is too short to sit centered in a cap.
const UNBOUND: &str = "—";

pub(super) fn body(chord: &Option<Chord>) -> String {
    chord.map_or_else(|| UNBOUND.to_owned(), |chord| chord.to_string())
}

fn bound(sheet: &Sheet, index: usize) -> Option<SharedString> {
    Some(sheet.keys_bound(index)).filter(|&count| count > 0).map(|count| count.to_string().into())
}

fn caps(kind: Kind, slots: &[Option<Chord>]) -> Vec<SharedString> {
    slots.iter().enumerate().map(|(slot, chord)| bindings::cap(kind, slot, &body(chord)).into()).collect()
}

/// A selection's value key sets an option: it is named by it.
fn values(cheat: &Cheat, keys: &[ValueKey], cx: &App) -> Vec<(SharedString, SharedString)> {
    let label = |value: f64| match cheat.kind {
        Kind::Selection => cheat.args.option_index(value).map(|at| cheat.args.options[at].clone()).unwrap_or_else(|| value.to_string()),
        _ => value.to_string(),
    };
    keys.iter()
        .map(|key| {
            let first = label(key.value);
            let line = match key.alternate {
                Some(second) => tf(cx, key::HOTKEYS_TOGGLE_VALUES, &[("first", Arg::Str(&first)), ("second", Arg::Str(&label(second)))]),
                None => tf(cx, key::HOTKEYS_SET_TO, &[("value", Arg::Str(&first))]),
            };
            (line, body(&key.chord).into())
        })
        .collect()
}

/// An unsupported line's kinds ("Lua, text"): each once, in the order its rows come.
pub fn kinds_of<'a>(said: impl Iterator<Item = &'a str>) -> String {
    distinct(said).join(", ")
}

/// Each of `items` once, in the order they first come: for the few kinds of a sheet.
fn distinct<T: PartialEq>(items: impl Iterator<Item = T>) -> Vec<T> {
    let mut kept = Vec::new();
    for item in items {
        if !kept.contains(&item) {
            kept.push(item);
        }
    }
    kept
}

/// A cheat's section as printed: its first group, else the source's worded category, else its id.
pub fn section(cheat: &Cheat, cx: &App) -> SharedString {
    match (cheat.shown.groups.first(), &cheat.category_name) {
        (Some((_, name)), _) => name.clone().into(),
        (None, Some(name)) => text(cx, name),
        (None, None) => cheat.category.clone().into(),
    }
}

/// What a mod at `value` is at, as shown; a selection's as `option` names it.
pub fn worded(cheat: &Cheat, value: f64, option: impl FnOnce(usize) -> SharedString, cx: &App) -> SharedString {
    match cheat.kind {
        Kind::Toggle => t(cx, if value == 0. { key::OFF } else { key::ON }),
        Kind::Selection => cheat.args.option_index(value).map(option).unwrap_or_default(),
        _ => number(value).into(),
    }
}

fn row(cheat: &Cheat, slots: &[Option<Chord>], keys: &[ValueKey], cx: &App) -> Row {
    Row {
        name: cheat.name.clone().into(),
        search: String::new(),
        freeze: None,
        bindings: Bindings::None,
        section: section(cheat, cx),
        keys: caps(cheat.kind, slots),
        values: values(cheat, keys, cx),
        bound: None,
        tip: cheat.instructions.clone().or_else(|| cheat.description.clone()).filter(|text| !text.is_empty()).map(SharedString::from),
        options: cheat.args.options.iter().cloned().map(SharedString::from).collect(),
        label: cheat.shown.action.as_ref().map(|(_, label)| text(cx, label)),
        unsupported: cheat.shown.unsupported.as_ref().map(|what| text(cx, what)),
    }
}

#[cfg(test)]
mod tests {
    use model::{Chord, Kind};

    use super::{Bindings, Draft, caps, field_number};

    #[test]
    fn only_a_single_available_action_binds_inline() {
        for kind in [Kind::Toggle, Kind::Button] {
            assert_eq!(Bindings::for_row(kind.slots(), false), Bindings::Inline);
            assert_eq!(Bindings::for_row(kind.slots(), true), Bindings::Menu);
        }
        for kind in [Kind::Selection, Kind::Number, Kind::Slider] {
            assert_eq!(Bindings::for_row(kind.slots(), false), Bindings::Menu);
        }
        assert_eq!(Bindings::for_row(0, false), Bindings::None);
    }

    #[test]
    fn recycling_keeps_only_user_text_and_never_rounds_a_draft() {
        assert_eq!(field_number(0.00001), "0.00001");
        let rounded = field_number(1e-11);
        assert_eq!(rounded, "0");
        assert!(Draft::capture(rounded.into(), false, false).is_none());
        assert!(Draft::capture("".into(), true, false).is_none());
        for (text, once) in [("0", false), ("0.00001", false), ("", false), ("-", false), ("7.00", true), ("7", true)] {
            assert_eq!(Draft::capture(text.to_owned().into(), once, true).unwrap().text, text);
        }
    }

    #[test]
    fn every_slot_gets_a_cap_with_its_pair_arrow() {
        let chords = |all: &[&[u16]]| all.iter().map(|vks| Chord::from_vks(vks)).collect::<Vec<_>>();
        assert_eq!(caps(Kind::Number, &chords(&[&[18, 117], &[]])), ["↓ ALT+F6", "↑ —"]);
        assert_eq!(caps(Kind::Selection, &chords(&[&[112], &[113]])), ["← F1", "→ F2"]);
        assert_eq!(caps(Kind::Toggle, &chords(&[&[112]])), ["F1"]);
    }
}
