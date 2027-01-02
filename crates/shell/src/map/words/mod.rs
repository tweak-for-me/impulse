//! How the map words what it shows: a position, a pin's kind, a region's name.

mod reading;

use client::map::state::{Layers, UserPin};
use gpui_kit::{App, SharedString};
use i18n::Arg;
use model::{Group, Map, Pin, Region};
use rustc_hash::FxHashMap;

use crate::ui::{
    key,
    text::{t, tf},
};
pub use reading::{Reading, reading};

/// A game position: X, Y and Z, each as `number` writes it.
pub(super) fn position_text(position: [f64; 3], number: fn(f64) -> String, cx: &App) -> String {
    let [ax, ay, az] = key::MAP_AXES.map(|axis| t(cx, axis));
    let [x, y, z] = position.map(number);
    format!("{ax} {x}  {ay} {y}  {az} {z}")
}

/// As the map prints a position.
pub(super) fn whole(value: f64) -> String {
    format!("{value:.0}")
}

/// As typed: two decimals at most, no trailing zeros.
pub(super) fn axis(value: f64) -> String {
    let text = format!("{value:.2}");
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

/// A typed number, `,` as the decimal point too; never infinite.
pub(super) fn decimal(typed: &str) -> Option<f64> {
    typed.trim().replace(',', ".").parse::<f64>().ok().filter(|value| value.is_finite())
}

pub(super) fn group<'a>(map: &'a Map, pin: &Pin) -> &'a Group {
    &map.categories[pin.group.0].groups[pin.group.1]
}

/// `Category / Group` of a group by its category and place in it.
pub(super) fn kind(layers: &Layers, (category, group): (usize, usize)) -> String {
    let category = &layers.categories[category];
    format!("{} / {}", category.name, category.groups[group].name)
}

/// The map's named regions, one per name (a region in parts): its first part and the ids of all.
pub(super) fn named_regions(map: &Map) -> Vec<(&Region, Vec<String>)> {
    let mut by_name = FxHashMap::default();
    let mut regions = Vec::new();
    for region in map.regions.iter().filter(|region| !region.name.is_empty()) {
        let index = *by_name.entry(&region.name).or_insert_with(|| {
            regions.push((region, Vec::new()));
            regions.len() - 1
        });
        regions[index].1.push(region.id.clone());
    }
    regions
}

pub(super) fn mark_name(number: usize, mark: &UserPin, cx: &App) -> SharedString {
    if mark.name.trim().is_empty() {
        tf(cx, key::MAP_PIN_NAME, &[("number", Arg::Str(&number.to_string())), ("count", Arg::Num(number as f64))])
    } else {
        mark.name.clone().into()
    }
}
