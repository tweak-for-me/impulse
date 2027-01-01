//! How the map words what it shows: a position, a pin's kind, a region's name, a description as plain text.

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

/// Personal and pack notes are literal text, not markdown.
pub(super) fn note_preview(mark: &UserPin) -> SharedString {
    first_line(&mark.description).to_owned().into()
}

fn first_line(text: &str) -> &str {
    text.lines().map(str::trim).find(|line| !line.is_empty()).unwrap_or_default()
}

/// The first paragraph of markdown as plain text.
pub(super) fn plain(markdown: &str) -> String {
    let mut rest = first_line(markdown);
    // Links keep their text.
    let mut text = String::new();
    while let Some(at) = rest.find("](") {
        text.push_str(&rest[..at]);
        rest = closing(&rest[at + 1..]).map_or("", |end| &rest[at + end + 2..]);
    }
    text.push_str(rest);
    // An underscore between letters is the text's own (`red_key`); one at a word's edge marks emphasis.
    let chars: Vec<char> = text.chars().collect();
    let inner = |at: usize| at > 0 && chars[at - 1].is_alphanumeric() && chars.get(at + 1).is_some_and(|next| next.is_alphanumeric());
    let kept = chars.iter().enumerate().filter(|&(at, &c)| if c == '_' { inner(at) } else { !"*#>`[".contains(c) });
    kept.map(|(_, c)| c).collect::<String>().trim().to_owned()
}

/// The `)` closing the `(` that `text` starts with, past pairs inside it.
fn closing(text: &str) -> Option<usize> {
    let mut depth = 0;
    text.char_indices().find_map(|(at, c)| {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            _ => {}
        }
        (depth == 0).then_some(at)
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn plain_text_keeps_what_links_say() {
        assert_eq!(
            super::plain(
                "
**Read** [Fallout](https://w/Fallout_(series)) or [Gate](pin:a).
More"
            ),
            "Read Fallout or Gate."
        );
        assert_eq!(super::plain("Use the red_key, _not_ this"), "Use the red_key, not this");
    }
}
