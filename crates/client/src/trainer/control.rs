//! One cheat's control: where it starts, the values it takes, what a hotkey steps it to.

use model::{Args, Cheat, Kind};

/// What a hotkey does to a cheat.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    Set(f64),
    /// At this value already, the last that way: nothing to send.
    Stay(f64),
    /// A button's press: sent, kept nowhere.
    Press,
}

/// A slider's bounds; trainers may leave any of them out.
#[derive(Clone, Copy)]
pub struct Span {
    pub(crate) min: f64,
    pub(crate) max: f64,
    pub(crate) step: f64,
}

impl Span {
    pub fn of(args: &Args) -> Self {
        let min = args.min.unwrap_or(0.);
        Self { min, max: args.max.filter(|max| *max > min).unwrap_or(min + 100.), step: args.stride() }
    }

    /// Where `value` sits, 0 at the start to 1 at the end.
    pub fn share(self, value: f64) -> f64 {
        (value - self.min) / (self.max - self.min)
    }

    /// Where `value` sits among the `stops`, 0 to the last: a slider's own f32 would round a large value.
    pub fn position(self, value: f64) -> f32 {
        (self.share(value) * f64::from(self.stops() - 1)) as f32
    }

    /// The value at a position among the `stops`, snapped; endpoints stay exact even when `max - min` is not a multiple of `step`.
    pub fn value(self, position: f32) -> f64 {
        if position <= 0. {
            return self.min;
        }
        if position >= f32::from(self.stops() - 1) {
            return self.max;
        }
        self.snap(self.min + (self.max - self.min) * f64::from(position) / f64::from(self.stops() - 1))
    }

    /// A slider's stops, ends included: each step, at most ten, so a coarse step never rounds back to where it was.
    pub fn stops(self) -> u8 {
        ((self.max - self.min) / self.step).round().clamp(1., 9.) as u8 + 1
    }

    /// Steps count from `min`, not from zero; values at or past the bounds keep the exact bound.
    fn snap(self, value: f64) -> f64 {
        if value >= self.max {
            return self.max;
        }
        if value <= self.min {
            return self.min;
        }
        (self.min + ((value - self.min) / self.step).round() * self.step).clamp(self.min, self.max)
    }
}

/// Whether a cheat of `kind` takes value keys: a toggle already flips, a button already applies.
pub fn takes_value_keys(kind: Kind) -> bool {
    matches!(kind, Kind::Number | Kind::Slider | Kind::Selection)
}

/// Where the control starts. Not necessarily a value that may be written.
pub fn initial(cheat: &Cheat) -> f64 {
    let args = &cheat.args;
    args.initial.unwrap_or_else(|| if args.once { args.clamp(0.) } else { args.min.unwrap_or(0.) })
}

/// A selection takes only its options' exact values; any other kind takes any value here.
pub(super) fn in_options(cheat: &Cheat, value: f64) -> bool {
    cheat.kind != Kind::Selection || cheat.args.option_index(value).is_some()
}

/// A typed or a device's `value` for `cheat`, as its control could set it; `None` when it cannot be one.
pub fn settle(cheat: &Cheat, value: f64) -> Option<f64> {
    let args = &cheat.args;
    match cheat.kind {
        _ if !value.is_finite() => None,
        Kind::Toggle => Some(if value == 0. { 0. } else { 1. }),
        Kind::Number => Some(args.clamp(value)),
        // Any value as precise as the step, not only its multiples: an integer step takes any integer. A bound off the
        // step's grid stays exact, as the window's track reaches it.
        Kind::Slider => {
            let span = Span::of(args);
            let inside = value > span.min && value < span.max;
            Some(if inside { round_to(value, args, span.step).clamp(span.min, span.max) } else { value.clamp(span.min, span.max) })
        }
        Kind::Selection => {
            let choice = if args.presets.is_empty() { value.round() } else { value };
            args.option_index(choice).map(|_| choice)
        }
        Kind::Readout | Kind::Button | Kind::Text | Kind::Unknown => None,
    }
}

/// Reject impossible reports rather than inventing a choice or clipping a GAME readout.
pub(super) fn report(cheat: &Cheat, value: f64) -> Option<f64> {
    if !value.is_finite() {
        return None;
    }
    let args = &cheat.args;
    match cheat.kind {
        Kind::Number | Kind::Readout if args.options.is_empty() => Some(value),
        Kind::Slider => {
            let span = Span::of(args);
            Some(value.clamp(span.min, span.max))
        }
        Kind::Selection | Kind::Readout => {
            if args.presets.is_empty() && value == -1. {
                return Some(value);
            }
            args.option_index(value).map(|_| value)
        }
        _ => settle(cheat, value),
    }
}

/// Positional choices wrap. Numeric presets follow the declared order and stop at either end.
pub(super) fn step(cheat: &Cheat, value: f64, slot: usize) -> Option<Step> {
    if slot >= cheat.kind.slots() {
        return None;
    }
    let args = &cheat.args;
    let up = slot == 1;
    let next = match cheat.kind {
        Kind::Toggle => {
            if value == 0. {
                1.
            } else {
                0.
            }
        }
        Kind::Button => return Some(Step::Press),
        Kind::Number | Kind::Slider => {
            let step = args.stride();
            settle(cheat, round_to(if up { value + step } else { value - step }, args, step))?
        }
        Kind::Selection => {
            let last = args.options.len().checked_sub(1)?;
            let at = match (args.option_index(value), up) {
                (Some(i), true) if i < last => i + 1,
                (Some(i), false) if i > 0 => i - 1,
                (Some(_), _) if !args.presets.is_empty() => return Some(Step::Stay(value)),
                (_, true) => 0,
                (_, false) => last,
            };
            args.option_value(at)?
        }
        Kind::Readout | Kind::Text | Kind::Unknown => return None,
    };
    Some(if next != value || args.once { Step::Set(next) } else { Step::Stay(value) })
}

/// A whole step from a fractional start must keep the fraction.
fn round_to(value: f64, args: &Args, step: f64) -> f64 {
    let decimals = |x: f64| x.to_string().split_once('.').map_or(0, |(_, fraction)| fraction.len());
    let precision = decimals(step).max(args.min.map_or(0, decimals)).max(args.initial.map_or(0, decimals));
    let scale = 10_f64.powi(precision as i32);
    let rounded = (value * scale).round() / scale;
    // Far past f64's range the scale overflows: the step is then too coarse to drift.
    if rounded.is_finite() { rounded } else { value }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::trainer::tests::cheat;

    #[test]
    fn a_pair_steps_by_its_step_and_stops_at_the_ends() {
        let speed = cheat("speed", Kind::Slider, Args { min: Some(0.5), max: Some(2.5), step: Some(1.), ..Args::default() });
        assert_eq!(step(&speed, 0.5, 1), Some(Step::Set(1.5)));
        assert_eq!(step(&speed, 1.5, 0), Some(Step::Set(0.5)));
        assert_eq!(step(&speed, 2.5, 1), Some(Step::Stay(2.5)));
        assert_eq!(step(&speed, 0.5, 0), Some(Step::Stay(0.5)));
        let unstepped = cheat("gold", Kind::Number, Args { step: Some(0.), ..Args::default() });
        assert_eq!(step(&unstepped, 3., 1), Some(Step::Set(4.)));
    }

    #[test]
    fn a_selection_wraps_and_an_empty_one_does_nothing() {
        let pick = cheat("pick", Kind::Selection, Args { options: vec!["a".into(), "b".into(), "c".into()], ..Args::default() });
        assert_eq!(step(&pick, 2., 1), Some(Step::Set(0.)));
        assert_eq!(step(&pick, 0., 0), Some(Step::Set(2.)));
        assert_eq!(step(&cheat("none", Kind::Selection, Args::default()), 0., 1), None);
    }

    #[test]
    fn a_toggle_flips_a_button_presses_and_an_unknown_does_nothing() {
        assert_eq!(step(&cheat("god", Kind::Toggle, Args::default()), 0., 0), Some(Step::Set(1.)));
        assert_eq!(step(&cheat("god", Kind::Toggle, Args::default()), 1., 0), Some(Step::Set(0.)));
        assert_eq!(step(&cheat("heal", Kind::Button, Args { pressed: 7., ..Args::default() }), 0., 0), Some(Step::Press));
        assert_eq!(step(&cheat("odd", Kind::Unknown, Args::default()), 0., 0), None);
    }

    #[test]
    fn hotkey_steps_keep_the_origin_and_do_not_drift() {
        let half = Args { min: Some(0.5), ..Args::default() };
        assert_eq!(round_to(0.5 + 1., &half, 1.), 1.5);
        assert_eq!(round_to(0.2 + 0.1, &Args::default(), 0.1), 0.3);
    }

    #[test]
    fn steps_count_from_min_and_a_coarse_one_is_every_stop() {
        let span = Span { min: 3., max: 21., step: 2. };
        assert_eq!((span.snap(4.2), span.snap(30.), span.stops()), (5., 21., 10));
        assert_eq!(Span { min: 0., max: 10., step: 5. }.stops(), 3);
        assert_eq!(Span { min: 0., max: 100., step: 0.1 }.stops(), 10);
        let large = Span { min: 1e8, max: 1e8 + 4., step: 1. };
        assert_eq!((large.position(1e8 + 2.), large.value(4.), large.value(1.)), (2., 1e8 + 4., 1e8 + 1.));
        let odd = Span { min: 0., max: 10., step: 3. };
        assert_eq!((odd.stops(), odd.value(3.), odd.snap(10.)), (4, 10., 10.));
    }

    #[test]
    fn a_typed_value_settles_as_its_control_sets_it() {
        let selection = cheat("c", Kind::Selection, Args { options: vec!["A".into(), "B".into()], ..Args::default() });
        assert_eq!([0.6, 2., -1.].map(|value| settle(&selection, value)), [Some(1.), None, None]);
        assert_eq!(settle(&cheat("d", Kind::Slider, Args::default()), 250.), Some(100.));
        let slider = cheat("s", Kind::Slider, Args { min: Some(1.), max: Some(5.), step: Some(0.5), ..Args::default() });
        assert_eq!([2.2, 2.34, 9., 0.].map(|value| settle(&slider, value)), [Some(2.2), Some(2.3), Some(5.), Some(1.)]);
        // Halves away from zero, as the phone panel's.
        let signed = cheat("h", Kind::Slider, Args { min: Some(-5.), max: Some(5.), step: Some(0.1), ..Args::default() });
        assert_eq!([1.15, -1.15].map(|value| settle(&signed, value)), [Some(1.2), Some(-1.2)]);
        let coarse = cheat("r", Kind::Slider, Args { min: Some(0.), max: Some(1000.), step: Some(20.), ..Args::default() });
        assert_eq!([150., 150.4, -5.].map(|value| settle(&coarse, value)), [Some(150.), Some(150.), Some(0.)]);
        let off_grid = cheat("g", Kind::Slider, Args { min: Some(0.), max: Some(2.34), step: Some(0.5), ..Args::default() });
        assert_eq!([2.34, 3., 2.33].map(|value| settle(&off_grid, value)), [Some(2.34), Some(2.34), Some(2.3)], "the max stays exact");
        assert_eq!(settle(&cheat("e", Kind::Toggle, Args::default()), f64::NAN), None);
    }
}
