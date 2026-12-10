//! The open game's trainer as the cheat list prints it: its rows, its number fields and the controls it has.

use std::collections::HashMap;

use client::{bindings, library::GameId, trainer::Sheet};
use gpui_kit::{App, AppContext as _, Entity, SharedString, Subscription, Window, component::input::InputState};
use model::{Cheat, Chord, Kind};

use crate::ui::text::text;

// Room for the largest amounts trainers take.
const INPUT_CHARS: usize = 12;

/// What a cheat row prints, made once so a frame allocates nothing for it.
pub struct Row {
    pub name: SharedString,
    pub search: String,
    pub category: SharedString,
    /// One cap per hotkey slot.
    pub keys: Vec<SharedString>,
    /// Per slot: another slot of the game holds the same keys.
    pub shared: Vec<bool>,
    pub tip: Option<SharedString>,
    pub options: Vec<SharedString>,
    /// The name of the cheat it waits on.
    pub parent: Option<SharedString>,
}

pub struct Printed {
    pub game: GameId,
    pub rows: Vec<Row>,
    /// The number and slider cheats' text fields, by cheat index.
    pub inputs: HashMap<usize, Entity<InputState>>,
    /// What the fields without a button send on Enter or blur.
    pub typed: Vec<Subscription>,
    /// Each kind of control here once (a number with a button is its own): the control column is as wide as the widest.
    pub shapes: Vec<(Kind, bool)>,
    /// The trainer's notes, markdown.
    pub notes: Option<SharedString>,
}

impl Printed {
    pub fn new(game: GameId, sheet: &Sheet, window: &mut Window, cx: &mut App) -> Self {
        let inputs = sheet
            .cheats()
            .iter()
            .enumerate()
            .filter(|(_, cheat)| matches!(cheat.kind, Kind::Number | Kind::Slider))
            .map(|(index, _)| {
                let input = cx.new(|cx| {
                    InputState::new(window, cx)
                        .validate(|text, _| text.len() <= INPUT_CHARS && text.bytes().all(|b| b.is_ascii_digit() || b == b'-' || b == b'.'))
                        .default_value(number(sheet.values[index]))
                });
                (index, input)
            })
            .collect();
        let shared = bindings::shared(&sheet.hotkeys);
        Self {
            game,
            rows: sheet
                .cheats()
                .iter()
                .zip(&sheet.hotkeys)
                .zip(shared)
                .enumerate()
                .map(|(index, ((cheat, slots), shared))| {
                    let parent = sheet.parent(index).map(|at| sheet.cheats()[at].name.clone().into());
                    Row { parent, ..row(cheat, slots, shared, cx) }
                })
                .collect(),
            shapes: sheet.cheats().iter().map(|cheat| (cheat.kind, cheat.args.button)).fold(Vec::new(), |mut shapes, shape| {
                if !shapes.contains(&shape) {
                    shapes.push(shape);
                }
                shapes
            }),
            inputs,
            typed: Vec::new(),
            notes: sheet.notes.clone().map(SharedString::from),
        }
    }

    pub fn recap(&mut self, sheet: &Sheet) {
        let shared = bindings::shared(&sheet.hotkeys);
        for (((row, cheat), slots), shared) in self.rows.iter_mut().zip(sheet.cheats()).zip(&sheet.hotkeys).zip(shared) {
            row.keys = caps(cheat.kind, slots);
            row.shared = shared;
        }
    }

    /// A cheat's text field follows its value.
    pub fn put(&self, index: usize, value: f64, window: &mut Window, cx: &mut App) {
        if let Some(input) = self.inputs.get(&index) {
            input.update(cx, |input, cx| input.set_value(number(value), window, cx));
        }
    }

    /// Every field follows the sheet's `values` (a reset, a collection set at rest).
    pub fn refill(&self, values: &[f64], window: &mut Window, cx: &mut App) {
        for &index in self.inputs.keys() {
            self.put(index, values[index], window, cx);
        }
    }
}

const UNBOUND: &str = "-";

fn caps(kind: Kind, slots: &[Option<Chord>]) -> Vec<SharedString> {
    let body = |chord: &Option<Chord>| chord.map_or_else(|| UNBOUND.to_owned(), |chord| chord.to_string());
    slots.iter().enumerate().map(|(slot, chord)| bindings::cap(kind, slot, &body(chord)).into()).collect()
}

/// A cheat's section as printed: the source's worded name, else its id.
pub fn category(cheat: &Cheat, cx: &App) -> SharedString {
    cheat.category_name.as_ref().map_or_else(|| cheat.category.clone().into(), |name| text(cx, name))
}

fn row(cheat: &Cheat, slots: &[Option<Chord>], shared: Vec<bool>, cx: &App) -> Row {
    Row {
        name: cheat.name.clone().into(),
        search: cheat.name.to_lowercase(),
        category: category(cheat, cx),
        keys: caps(cheat.kind, slots),
        shared,
        tip: cheat.instructions.clone().or_else(|| cheat.description.clone()).filter(|text| !text.is_empty()).map(SharedString::from),
        options: cheat.args.options.iter().cloned().map(SharedString::from).collect(),
        parent: None,
    }
}

/// `3`, `0.5`, `0.25`: the value's own decimals, four at most, so a field left as shown sends nothing.
pub fn number(value: f64) -> String {
    let text = format!("{value:.4}");
    match text.trim_end_matches('0').trim_end_matches('.') {
        "-0" => "0".to_owned(),
        text => text.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use model::{Chord, Kind};

    use super::{caps, number};

    #[test]
    fn a_value_prints_its_own_decimals_up_to_four() {
        assert_eq!([3., 0.5, 0.25, -1.5, 100., 0.1 + 0.2, -0.].map(number), ["3", "0.5", "0.25", "-1.5", "100", "0.3", "0"]);
    }

    #[test]
    fn every_slot_gets_a_cap_with_its_pair_arrow() {
        let chords = |all: &[&[u16]]| all.iter().map(|vks| Chord::from_vks(vks)).collect::<Vec<_>>();
        assert_eq!(caps(Kind::Number, &chords(&[&[18, 117], &[]])), ["↓ ALT+F6", "↑ -"]);
        assert_eq!(caps(Kind::Selection, &chords(&[&[112], &[113]])), ["← F1", "→ F2"]);
        assert_eq!(caps(Kind::Toggle, &chords(&[&[112]])), ["F1"]);
    }
}
