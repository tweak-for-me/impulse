//! What an author has to mend, with its place in the file: a field nothing reads, a value that is wrong, a script's
//! exception.

mod json;

use std::fmt;

use anyhow::Result;
use model::{Mistake, Wrong};
use serde::{
    Deserializer,
    de::{DeserializeOwned, Error, Visitor},
};
use serde_json::Value;

pub use json::{Lines, elements, locate};

/// Lines of the file shown before and after the one that is wrong.
const AROUND: usize = 2;
/// A line past this (a minified script's) is not shown.
const WIDE: usize = 240;
/// What the engine names every script.
const SCRIPT: &str = "plugin.js";

/// Where in a JSON file something is: keys and places in lists, from its root.
pub type Path = Vec<String>;

/// The place an error is about.
#[derive(Debug)]
pub struct At(pub Path);

impl fmt::Display for At {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0.join("."))
    }
}

pub trait Located<T> {
    /// Says where the error is: `path` by its dots.
    fn at(self, path: &str) -> Result<T>;
}

impl<T> Located<T> for Result<T> {
    fn at(self, path: &str) -> Result<T> {
        self.map_err(|e| e.context(At(path.split('.').map(str::to_owned).collect())))
    }
}

/// A field nothing reads.
pub struct Unread {
    at: Path,
    near: Option<&'static str>,
}

/// `json` as a `T`; each field `T` has no place for is added to `unread` under `at`.
pub fn known<'de, T: DeserializeOwned, D: Deserializer<'de>>(json: D, at: &str, unread: &mut Vec<Unread>) -> Result<T, D::Error> {
    serde_ignored::deserialize(json, |path| {
        let path = path.to_string();
        // `?` stands for an `Option` on the way.
        let inside: Vec<_> = path.split('.').filter(|step| *step != "?").collect();
        let near = if let [name] = inside[..] { nearest(name, fields::<T>()) } else { None };
        unread.push(Unread { at: at.split('.').filter(|step| !step.is_empty()).chain(inside).map(str::to_owned).collect(), near });
    })
}

/// The fields nothing read, as mistakes of `file`.
pub fn unread(file: &str, text: &str, unread: Vec<Unread>) -> Vec<Mistake> {
    let lines = Lines::of(text);
    let mistake = |Unread { at, near }| {
        let name = at.last().cloned().unwrap_or_default();
        let (line, column) = lines.at(locate(text, &at));
        placed(file, text, Wrong::Field { name: cut(&name), near }, line, column)
    };
    unread.into_iter().map(mistake).collect()
}

/// `error` about the JSON `text` of `file`, where it says it is.
pub fn said(file: &str, text: &str, error: &anyhow::Error) -> Mistake {
    let json = error.downcast_ref::<serde_json::Error>().or_else(|| error.chain().find_map(|e| e.downcast_ref()));
    if let Some(at) = error.downcast_ref::<At>() {
        let why = error.chain().skip(1).map(ToString::to_string).collect::<Vec<_>>().join(": ");
        let (line, column) = Lines::of(text).at(locate(text, &at.0));
        return placed(file, text, Wrong::Said(cut(&format!("{at}: {why}"))), line, column);
    }
    if let Some(json) = json.filter(|json| json.line() > 0) {
        let why = json.to_string();
        let why = why.rsplit_once(" at line ").map_or(why.as_str(), |(why, _)| why);
        return placed(file, text, Wrong::Said(cut(why)), json.line(), json.column().max(1));
    }
    plain(file, format!("{error:#}"))
}

/// A mistake of `file` with no place in it.
pub fn plain(file: &str, why: String) -> Mistake {
    Mistake { file: file.to_owned(), at: None, what: Wrong::Said(cut(&why)), around: Vec::new(), stack: Vec::new() }
}

/// An exception of the script `file`, from the engine's one line: its words, then the calls it came through.
pub fn thrown(file: &str, text: &str, message: &str) -> Mistake {
    let (why, calls) = told(message);
    let stack: Vec<_> = calls.iter().map(|call| call.replace(SCRIPT, file)).collect();
    let place = calls.iter().find_map(|call| {
        let (_, at) = call.split_once(SCRIPT)?;
        let mut numbers = at.trim_start_matches(':').split(|c: char| !c.is_ascii_digit()).map(str::parse);
        Some((numbers.next()?.ok()?, numbers.next().and_then(Result::ok).unwrap_or(1)))
    });
    let what = Wrong::Said(cut(why));
    match place {
        Some((line, column)) => Mistake { stack, ..placed(file, text, what, line, column) },
        None => Mistake { file: file.to_owned(), at: None, what, around: Vec::new(), stack },
    }
}

/// The engine's line cut into what was thrown and the calls, the innermost first.
fn told(message: &str) -> (&str, Vec<&str>) {
    let mut parts = message.split("    at ").map(str::trim);
    let why = parts.next().unwrap_or_default();
    (why, parts.filter(|call| !call.is_empty()).collect())
}

pub(crate) fn placed(file: &str, text: &str, what: Wrong, line: usize, column: usize) -> Mistake {
    let first = line.saturating_sub(AROUND + 1);
    let shown = text.lines().enumerate().skip(first).take(line + AROUND - first);
    // A tab or a hidden character takes one place, so the column still points under its own.
    let around: Vec<_> = shown.map(|(n, line)| (n as u32 + 1, line.replace(model::unseen, " "))).collect();
    let around = if around.iter().any(|(_, line)| line.chars().count() > WIDE) { Vec::new() } else { around };
    Mistake { file: file.to_owned(), at: Some((line as u32, column as u32)), what, around, stack: Vec::new() }
}

fn cut(text: &str) -> String {
    text.chars().take(WIDE).map(|c| if model::unseen(c) { ' ' } else { c }).collect()
}

/// The field an author most likely meant by `name`.
fn nearest(name: &str, fields: &'static [&'static str]) -> Option<&'static str> {
    let close = |field: &&'static str| (distance(name, field), *field);
    fields.iter().map(close).min().filter(|(far, _)| *far <= 1.max(name.len() / 4)).map(|(_, field)| field)
}

/// How many letters to add, drop or change between two words.
fn distance(a: &str, b: &str) -> usize {
    let b: Vec<_> = b.chars().collect();
    let mut row: Vec<_> = (0..=b.len()).collect();
    for (i, a) in a.chars().enumerate() {
        let mut above = row[0];
        row[0] = i + 1;
        for (j, b) in b.iter().enumerate() {
            let cost = (above + usize::from(a != *b)).min(row[j] + 1).min(row[j + 1] + 1);
            above = std::mem::replace(&mut row[j + 1], cost);
        }
    }
    row[b.len()]
}

/// The names of `T`'s fields, as its `Deserialize` asks for them.
fn fields<T: DeserializeOwned>() -> &'static [&'static str] {
    struct Ask<'a>(&'a mut &'static [&'static str]);

    impl<'de> Deserializer<'de> for Ask<'_> {
        type Error = serde_json::Error;

        fn deserialize_any<V: Visitor<'de>>(self, _: V) -> Result<V::Value, Self::Error> {
            Err(Self::Error::custom("only a struct has fields"))
        }

        fn deserialize_struct<V: Visitor<'de>>(
            self,
            _: &'static str,
            fields: &'static [&'static str],
            _: V,
        ) -> Result<V::Value, Self::Error> {
            *self.0 = fields;
            Err(Self::Error::custom("asked"))
        }

        serde::forward_to_deserialize_any! {
            bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string bytes byte_buf option unit unit_struct
            newtype_struct seq tuple tuple_struct map enum identifier ignored_any
        }
    }

    let mut fields: &'static [&'static str] = &[];
    let _ = T::deserialize(Ask(&mut fields));
    fields
}

/// `list.N` of each of `rows`.
pub fn rows<'a>(list: &'a str, rows: &'a [Value]) -> impl Iterator<Item = (String, &'a Value)> {
    rows.iter().enumerate().map(move |(n, row)| (format!("{list}.{n}"), row))
}

#[cfg(test)]
mod tests {
    use sdk::manifest::Manifest;

    use super::*;

    #[test]
    fn a_misspelt_field_is_told_with_its_line_and_the_one_it_meant() {
        let text = "{\n  \"id\": \"a\",\n  \"permisions\": [],\n  \"colour\": 1\n}";
        let mut found = Vec::new();
        let _ = known::<Manifest, _>(&mut serde_json::Deserializer::from_str(text), "", &mut found);
        let found = unread("manifest.json", text, found);
        assert_eq!(found[0].what, Wrong::Field { name: "permisions".into(), near: Some("permissions") });
        assert_eq!((found[0].at, found[0].around.len()), (Some((3, 3)), 5));
        assert_eq!(found[1].what, Wrong::Field { name: "colour".into(), near: None });
    }

    #[test]
    fn a_value_of_the_wrong_kind_is_told_where_it_stands() {
        let text = "{\n  \"id\": \"a\",\n  \"name\": 3\n}";
        let error = serde_json::from_str::<Manifest>(text).unwrap_err();
        let mistake = said("manifest.json", text, &anyhow::Error::new(error).context("not a manifest"));
        assert_eq!(mistake.at, Some((3, 11)));
        assert_eq!(mistake.what, Wrong::Said("invalid type: integer `3`, expected a string".into()));
    }

    #[test]
    fn an_exception_keeps_its_words_its_place_and_its_calls() {
        let script = "function tile(game) {\n\treturn game.art.cover\n}\n";
        let message = "TypeError: cannot read property 'cover' of undefined     at tile (plugin.js:2:18)     at main (plugin.js:9:3)";
        let mistake = thrown("main.js", script, message);
        assert_eq!(mistake.what, Wrong::Said("TypeError: cannot read property 'cover' of undefined".into()));
        assert_eq!(
            (mistake.at, mistake.stack.as_slice()),
            (Some((2, 18)), ["tile (main.js:2:18)".to_owned(), "main (main.js:9:3)".to_owned()].as_slice())
        );
        assert_eq!(mistake.around[1], (2, " return game.art.cover".into()));
        assert_eq!(thrown("main.js", script, "SyntaxError: oops     at plugin.js:3:1").at, Some((3, 1)));
        assert!(thrown("main.js", &"x".repeat(WIDE + 1), message).around.is_empty());
    }
}
