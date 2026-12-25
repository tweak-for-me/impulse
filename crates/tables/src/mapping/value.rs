//! What a value record sets, and which of its values CE takes as they are.

use model::{Args, Kind};

use super::{Binding, Form, clean};
use crate::engine::{Custom, Record};

/// Past 2^53 an f64 skips integers.
const EXACT: f64 = 9_007_199_254_740_992.;

/// What a value record sets.
pub(super) struct Value {
    pub(super) kind: Kind,
    pub(super) args: Args,
    pub(super) binding: Binding,
    pub(super) plain: Plain,
}

/// Which of a record's values CE takes as they are.
#[derive(Clone, Copy)]
pub(super) enum Plain {
    /// A number of the record's type; another CE would run as Lua, sent only when the table is trusted.
    Number { float: bool, hex: bool, trusted: bool },
    /// Any: CE writes a text as it is.
    Text,
}

impl Plain {
    pub(super) fn accepts(self, value: &str) -> bool {
        match self {
            Self::Text => true,
            Self::Number { float, hex, trusted } => literal(value, float, hex) || trusted && !value.trim().is_empty(),
        }
    }

    /// `value` as CE takes it: a text whole, a number trimmed.
    fn take(self, value: &str) -> Option<String> {
        self.accepts(value).then(|| match self {
            Self::Text => value.to_owned(),
            Self::Number { .. } => value.trim().to_owned(),
        })
    }
}

/// A number or a text (typed, then set) or a list, each value written once: the game's value is never read back.
/// `None` for a kind that is neither, or a list with a value CE would run as Lua in a table not trusted.
pub(super) fn value(record: &Record, trusted: bool) -> Option<Value> {
    let (form, plain) = match text_form(record) {
        Some(_) if record.recursive && !trusted => return None,
        Some((form, size)) => (Some((form, size)), Plain::Text),
        None => {
            let (_, float) = number(record)?;
            (None, Plain::Number { float, hex: record.hex, trusted })
        }
    };
    if !record.choices.is_empty() {
        let options = record.choices.iter().map(|choice| clean(&choice.name)).collect();
        let values = record.choices.iter().map(|choice| plain.take(&choice.value)).collect::<Option<_>>()?;
        let args = Args { options, once: true, ..Args::default() };
        return Some(Value { kind: Kind::Selection, args, binding: Binding::Choice { record: record.id, values }, plain });
    }
    if let Some((form, size)) = form {
        let args = Args { size, bytes: matches!(form, Form::Bytes { .. }), once: true, ..Args::default() };
        return Some(Value { kind: Kind::Text, args, binding: Binding::Text { record: record.id, form, size }, plain });
    }
    let (args, float) = number(record)?;
    let binding = Binding::Value { record: record.id, float, hex: record.hex };
    Some(Value { kind: Kind::Number, args: Args { button: Some(model::Apply::Set), once: true, ..args }, binding, plain })
}

/// How a text record stores its text, and the most it holds; a custom type's text has no bound.
fn text_form(record: &Record) -> Option<(Form, Option<u32>)> {
    // CE writes a NUL after the text and never stops at the size.
    let string = |form| Some((form, record.size.map(|size| size.saturating_sub(1))));
    match (record.kind.as_str(), record.custom) {
        ("vtString", _) if record.unicode => string(Form::Utf16),
        ("vtString", _) => string(Form::Utf8),
        ("vtUnicodeString", _) => string(Form::Utf16),
        ("vtByteArray", _) => Some((Form::Bytes { hex: record.hex }, record.size)),
        ("vtCustom", Some(Custom::Text)) => Some((Form::Utf8, None)),
        _ => None,
    }
}

/// A list's value or a set-value key's that CE would run as Lua: sent only when the table is trusted.
pub(super) fn lua_values(record: &Record) -> bool {
    // Its children's setters take its text too: a number's runs math as Lua.
    if text_form(record).is_some() {
        return record.recursive;
    }
    let Some((_, float)) = number(record) else { return false };
    let lua = |value: &str| !value.trim().is_empty() && !literal(value, float, record.hex);
    record.choices.iter().any(|choice| lua(&choice.value))
        || record.hotkeys.iter().any(|hotkey| writes(&hotkey.action).is_some() && lua(&hotkey.value))
}

/// Whether `text` is a plain number of the record's type: CE runs a value with math or brackets as Lua.
fn literal(text: &str, float: bool, hex: bool) -> bool {
    let text = text.trim();
    match (float, hex) {
        (true, _) => text.parse::<f64>().is_ok_and(f64::is_finite),
        (false, true) => i64::from_str_radix(text, 16).is_ok(),
        (false, false) => text.parse::<i64>().is_ok(),
    }
}

/// A hotkey that writes the value, as its button's name tells it: CE runs it on the value in the game.
pub(super) fn writes(action: &str) -> Option<char> {
    match action {
        "mrhSetValue" => Some('='),
        "mrhIncreaseValue" => Some('+'),
        "mrhDecreaseValue" => Some('-'),
        _ => None,
    }
}

/// The bounds its type holds and whether it is a float; `None` for a type not a number.
fn number(record: &Record) -> Option<(Args, bool)> {
    let (min, max) = match (record.kind.as_str(), record.signed) {
        // Shown in hex, CE would write a float as the bits of a double.
        ("vtSingle" | "vtDouble", _) if !record.hex => return Some((Args::default(), true)),
        ("vtCustom", _) => match record.custom? {
            Custom::Float if !record.hex => return Some((Args::default(), true)),
            Custom::Integer => return Some((Args { step: Some(1.), ..Args::default() }, false)),
            _ => return None,
        },
        // CE reads it in decimal and keeps the low bits.
        ("vtBinary", _) => (0., 2f64.powi(record.size?.min(53) as i32) - 1.),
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
