//! The first season in range at startup gets the seasonal card. All others stay out of the picker.

use chrono::{Datelike, NaiveDate};
use i18n::Key;
use tweak_theme::PRESETS;

use crate::ui::key;

pub(super) struct Season {
    pub preset: &'static str,
    pub name: Key,
    from: (u32, u32),
    through: (u32, u32),
}

const SEASONS: &[Season] = &[Season { preset: "winter", name: key::LOOK_PRESET_WINTER, from: (12, 15), through: (1, 14) }];

/// The start year keeps a choice made in December valid in January.
fn start(season: &Season, date: NaiveDate) -> Option<i32> {
    let day = (date.month(), date.day());
    if season.from <= season.through {
        (season.from..=season.through).contains(&day).then_some(date.year())
    } else if day >= season.from {
        Some(date.year())
    } else if day <= season.through {
        Some(date.year() - 1)
    } else {
        None
    }
}

pub(super) fn current(date: NaiveDate) -> Option<(&'static Season, i32)> {
    SEASONS.iter().find_map(|season| Some((season, start(season, date)?)))
}

pub(in crate::settings) fn regular() -> impl Iterator<Item = &'static str> {
    PRESETS.into_iter().map(|(id, _)| id).filter(|&id| !SEASONS.iter().any(|season| season.preset == id))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_season_has_one_builtin_preset_and_no_regular_card() {
        for season in SEASONS {
            assert!(PRESETS.iter().any(|&(id, _)| id == season.preset));
            assert_eq!(SEASONS.iter().filter(|s| s.preset == season.preset).count(), 1);
        }
        assert!(regular().any(|id| id == tweak_theme::BASE));
        assert!(!regular().any(|id| id == "winter"));
    }

    #[test]
    fn a_season_can_cross_new_year_or_stay_in_one_month() {
        let days = [(2026, 12, 14), (2026, 12, 15), (2026, 12, 31), (2027, 1, 1), (2027, 1, 14), (2027, 1, 15)];
        let years = days.map(|(y, m, d)| current(NaiveDate::from_ymd_opt(y, m, d).unwrap()).map(|(_, year)| year));
        assert_eq!(years, [None, Some(2026), Some(2026), Some(2026), Some(2026), None]);

        let october = Season { preset: "halloween", from: (10, 24), through: (10, 31), ..SEASONS[0] };
        let days = [(10, 23), (10, 24), (10, 31), (11, 1)];
        assert_eq!(days.map(|(m, d)| start(&october, NaiveDate::from_ymd_opt(2026, m, d).unwrap())), [None, Some(2026), Some(2026), None]);
    }
}
