//! A shortcut sets one value or switches between two, independent of how the current value was set.

use model::Cheat;

use super::{Keys, Sheet, settle, takes_value_keys};

/// Both ends must still exist and differ after the control clamps or rounds them.
pub fn settle_key(cheat: &Cheat, value: f64, alternate: Option<f64>) -> Option<(f64, Option<f64>)> {
    if !takes_value_keys(cheat.kind) {
        return None;
    }
    let value = settle(cheat, value)?;
    let alternate = match alternate {
        Some(other) => Some(settle(cheat, other).filter(|&other| other != value)?),
        None => None,
    };
    Some((value, alternate))
}

impl Sheet {
    /// The keys bound for the cheat's row: its own, its actions' and its value keys.
    pub fn keys_bound(&self, index: usize) -> usize {
        let slots = self.actions(index).chain([index]).flat_map(|at| &self.hotkeys[at]).flatten().count();
        slots + self.value_keys[index].iter().filter(|key| key.chord.is_some()).count()
    }

    /// An option a new trainer dropped stays in the store but cannot fire.
    pub fn lay(&mut self, (hotkeys, mut value_keys): Keys) {
        for (cheat, keys) in self.cheats.iter().zip(&mut value_keys) {
            keys.retain_mut(|key| {
                let Some(pair) = settle_key(cheat, key.value, key.alternate) else { return false };
                (key.value, key.alternate) = pair;
                true
            });
        }
        (self.hotkeys, self.value_keys) = (hotkeys, value_keys);
    }

    /// Use the latest request even before its write returns. Slider ticks may differ by a rounding error.
    pub fn value_key(&self, index: usize, id: u64, reported: Option<f64>) -> Option<f64> {
        let keys = self.value_keys.get(index)?;
        let key = &keys[keys.binary_search_by_key(&id, |key| key.id).ok()?];
        let cheat = &self.cheats[index];
        let reported = reported.and_then(|value| self.reported(index, value));
        if let Some(other) = key.alternate
            && (!cheat.args.once || self.pending[index] || self.sent[index] || reported.is_some())
            && settle(cheat, reported.unwrap_or(self.values[index])) == Some(key.value)
        {
            return Some(other);
        }
        Some(key.value)
    }
}

#[cfg(test)]
mod tests {
    use model::{Args, Chord, Kind, Shown, Text};

    use super::*;
    use crate::trainer::{
        Span, Step, ValueKey,
        tests::{cheat, sheet_with},
    };

    fn key(value: f64, alternate: Option<f64>) -> ValueKey {
        ValueKey { id: 1, value, alternate, chord: None, block: false }
    }

    fn bound(kind: Kind, args: Args, keys: Vec<ValueKey>) -> Sheet {
        let mut sheet = sheet_with(vec![cheat("x", kind, args)], 1, &Default::default());
        sheet.lay((sheet.hotkeys.clone(), vec![keys]));
        sheet
    }

    #[test]
    fn single_sets_repeat_and_pairs_follow_the_current_value() {
        let single = key(3., None);
        let pair = ValueKey { id: 2, ..key(1., Some(3.)) };
        let mut sheet = bound(Kind::Slider, Args { min: Some(1.), max: Some(5.), step: Some(0.5), ..Args::default() }, vec![single, pair]);
        assert_eq!(sheet.value_key(0, pair.id, None), Some(3.));
        let write = sheet.set(0, 3.).unwrap();
        assert_eq!(sheet.value_key(0, single.id, None), Some(3.));
        assert_eq!(sheet.value_key(0, pair.id, None), Some(1.));
        sheet.answered(0, write, 3., false);
        assert_eq!(sheet.value_key(0, pair.id, None), Some(3.));
        assert_eq!(sheet.step(0, 1, None), Some(Step::Set(1.5)));
        sheet.set(0, 1.5);
        assert_eq!(sheet.value_key(0, pair.id, None), Some(1.));
        assert_eq!(sheet.value_key(0, single.id, None), Some(3.));
    }

    #[test]
    fn fresh_reports_drive_pairs_but_a_pending_request_wins() {
        let pair = key(1., Some(3.));
        let mut sheet = bound(Kind::Slider, Args::default(), vec![pair]);
        assert_eq!(sheet.value_key(0, pair.id, Some(1.)), Some(3.));
        let first = sheet.set(0, 1.).unwrap();
        let second = sheet.set(0, 3.).unwrap();
        sheet.answered(0, first, 1., true);
        assert_eq!(sheet.value_key(0, pair.id, Some(1.)), Some(1.));
        sheet.answered(0, second, 3., true);
        assert_eq!(sheet.value_key(0, pair.id, Some(1.)), Some(3.));
    }

    #[test]
    fn fractional_slider_ticks_toggle_at_the_controls_precision() {
        let pair = key(0.3, Some(0.4));
        let args = Args { min: Some(0.1), max: Some(0.5), step: Some(0.1), ..Args::default() };
        let tick = Span::of(&args).value(2.);
        let mut sheet = bound(Kind::Slider, args, vec![pair]);
        sheet.set(0, tick);
        assert_eq!(sheet.value_key(0, pair.id, None), Some(0.4));
    }

    #[test]
    fn selection_pairs_do_not_change_previous_and_next() {
        let pair = key(1., Some(3.));
        let options = ["a", "b", "c", "d"].map(String::from).into();
        let mut sheet = bound(Kind::Selection, Args { options, ..Args::default() }, vec![pair]);
        for (now, next) in [(0., 1.), (1., 3.), (3., 1.), (2., 1.)] {
            sheet.set(0, now);
            assert_eq!(sheet.value_key(0, pair.id, None), Some(next));
        }
        sheet.set(0, 3.);
        assert_eq!(sheet.step(0, 0, None), Some(Step::Set(2.)));
        assert_eq!(sheet.step(0, 1, None), Some(Step::Set(0.)));
        sheet.lay((sheet.hotkeys.clone(), vec![Vec::new()]));
        assert_eq!(sheet.value_key(0, pair.id, None), None);
    }

    #[test]
    fn send_starts_at_the_first_value_and_does_not_count_a_refusal() {
        let pair = key(0., Some(9.));
        let mut sheet = bound(Kind::Number, Args { once: true, ..Args::default() }, vec![pair]);
        assert_eq!(sheet.value_key(0, pair.id, None), Some(0.));
        let first = sheet.set(0, 0.).unwrap();
        assert_eq!(sheet.sent(0), None);
        assert_eq!(sheet.value_key(0, pair.id, None), Some(9.));
        sheet.answered(0, first, 0., false);
        assert_eq!(sheet.value_key(0, pair.id, None), Some(0.));
        let first = sheet.set(0, 0.).unwrap();
        let second = sheet.set(0, 9.).unwrap();
        sheet.answered(0, first, 0., true);
        assert_eq!(sheet.value_key(0, pair.id, None), Some(0.));
        sheet.answered(0, second, 9., false);
        assert_eq!(sheet.value_key(0, pair.id, None), Some(9.));
        sheet.reset();
        assert_eq!(sheet.value_key(0, pair.id, None), Some(0.));
    }

    #[test]
    fn a_row_counts_its_own_keys_its_actions_and_its_value_keys_once_bound() {
        let freeze = Cheat {
            shown: Shown { action: Some(("ammo".into(), Text::Plain("Freeze".into()))), ..Shown::default() },
            ..cheat("freeze", Kind::Toggle, Args::default())
        };
        let mut sheet = sheet_with(vec![cheat("ammo", Kind::Number, Args::default()), freeze], 1, &Default::default());
        assert_eq!(sheet.keys_bound(0), 0);
        let chord = Chord::from_vks(&[112]);
        let values = vec![ValueKey { chord, ..key(5., None) }, key(7., None)];
        sheet.lay((vec![vec![None, chord], vec![chord]], vec![values, Vec::new()]));
        assert_eq!((sheet.keys_bound(0), sheet.keys_bound(1)), (3, 1));
    }

    #[test]
    fn invalid_or_identical_endpoints_never_arm() {
        let pick = Args { options: vec!["a".into(), "b".into()], ..Args::default() };
        let keys = vec![key(0., Some(2.)), key(-1., Some(0.)), key(1., Some(1.))];
        assert!(bound(Kind::Selection, pick, keys).value_keys[0].is_empty());
        let slider = Args { min: Some(1.), max: Some(5.), step: Some(0.5), ..Args::default() };
        let keys = vec![key(2.31, Some(2.32)), key(4., Some(f64::NAN)), key(7., Some(6.)), key(0., Some(9.))];
        assert_eq!(bound(Kind::Slider, slider, keys).value_keys[0], [key(1., Some(5.))]);
        assert!(bound(Kind::Toggle, Args::default(), vec![key(1., None)]).value_keys[0].is_empty());
    }
}
