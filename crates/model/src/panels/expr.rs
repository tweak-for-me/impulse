//! What a screen's words, conditions and values are read from: paths into the topics and into a list's row.

use std::{cell::Cell, collections::BTreeMap, sync::Arc};

use serde::Serialize;
use serde_json::Value;

pub const MAX_TEXT: usize = 1024;
/// Of a markdown text, in characters.
pub const MAX_PROSE: usize = 20_000;
pub(super) const MAX_SAFE_INTEGER: u64 = (1 << 53) - 1;

pub fn valid_text(text: &str) -> bool {
    text.len() <= MAX_TEXT && !text.contains(char::is_control)
}

pub fn valid_prose(text: &str) -> bool {
    text.chars().take(MAX_PROSE + 1).count() <= MAX_PROSE && !text.contains(|c: char| c.is_control() && !matches!(c, '\n' | '\t'))
}

/// The granted topics at one moment, each its own shared copy: replacing one leaves the others where they are.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Snapshot(BTreeMap<&'static str, Arc<Value>>);

impl Snapshot {
    pub fn get(&self, topic: &str) -> Option<&Value> {
        self.0.get(topic).map(AsRef::as_ref)
    }

    pub fn set(&mut self, topic: &'static str, value: Value) {
        self.share(topic, Arc::new(value));
    }

    pub fn share(&mut self, topic: &'static str, value: Arc<Value>) {
        self.0.insert(topic, value);
    }

    pub(super) fn shares(&self, other: &Self, topic: &str) -> bool {
        self.0.get(topic).map(Arc::as_ptr) == other.0.get(topic).map(Arc::as_ptr)
    }
}

impl FromIterator<(&'static str, Value)> for Snapshot {
    fn from_iter<I: IntoIterator<Item = (&'static str, Value)>>(topics: I) -> Self {
        Self(topics.into_iter().map(|(topic, value)| (topic, Arc::new(value))).collect())
    }
}

/// The rows one bind may walk to count them or look for one among them: a list kept by a list grows as their product.
pub const WALKS: usize = 2_000_000;

#[derive(Clone, Copy)]
pub struct Scope<'a> {
    pub(super) topics: &'a Snapshot,
    pub(super) row: Option<&'a Value>,
    walks: Option<&'a Cell<usize>>,
}

impl<'a> Scope<'a> {
    pub fn new(topics: &'a Snapshot) -> Self {
        Self { topics, row: None, walks: None }
    }

    /// What is read past the `walks` left is missing.
    pub fn within(self, walks: &'a Cell<usize>) -> Self {
        Self { walks: Some(walks), ..self }
    }

    fn walk(self, rows: &[Value]) -> Option<&[Value]> {
        if let Some(walks) = self.walks {
            walks.set(walks.get().checked_sub(rows.len())?);
        }
        Some(rows)
    }

    /// The same topics over a row.
    pub fn of(self, row: &'a Value) -> Self {
        Self { row: Some(row), ..self }
    }

    pub fn topic(self, name: &str) -> Option<&'a Value> {
        self.topics.get(name)
    }

    pub fn visible(self, when: &Option<Expr>) -> bool {
        when.as_ref().is_none_or(|expr| expr.read(self).is_true())
    }

    pub fn disabled(self, disabled: &Option<Expr>) -> bool {
        disabled.as_ref().is_some_and(|expr| expr.read(self) != Scalar::Bool(false))
    }
}

#[derive(Debug, PartialEq)]
pub struct Path {
    pub row: bool,
    pub parts: Vec<Part>,
}

#[derive(Debug, PartialEq)]
pub enum Part {
    Name(String),
    /// What another path has: a row of one topic finds its value in another.
    At(Path),
}

impl Path {
    pub(super) fn get<'a>(&self, scope: Scope<'a>) -> Option<&'a Value> {
        let (root, fields) =
            if self.row { (scope.row?, self.parts.as_slice()) } else { (scope.topics.get(self.topic()?)?, &self.parts[1..]) };
        fields.iter().try_fold(root, |at, part| {
            let found;
            let key = match part {
                Part::Name(name) => name.as_str(),
                Part::At(path) => {
                    found = path.scalar(scope).text();
                    &*found
                }
            };
            match at {
                Value::Array(items) => items.get(key.parse::<usize>().ok()?),
                _ => at.get(key),
            }
        })
    }

    fn topic(&self) -> Option<&str> {
        match self.parts.first() {
            Some(Part::Name(topic)) if !self.row => Some(topic),
            _ => None,
        }
    }

    fn any(&self, test: &dyn Fn(&str) -> bool) -> bool {
        let within = |part: &Part| matches!(part, Part::At(path) if path.any(test));
        self.topic().is_some_and(test) || self.parts.iter().any(within)
    }

    pub(super) fn changed(&self, old: &Snapshot, new: &Snapshot) -> bool {
        self.any(&|topic| !new.shares(old, topic))
    }

    pub(super) fn reads(&self, topic: &str) -> bool {
        self.any(&|root| root == topic)
    }

    /// A whole text of many lines.
    pub fn prose<'a>(&self, scope: Scope<'a>) -> Option<&'a str> {
        self.get(scope)?.as_str().filter(|text| valid_prose(text))
    }

    /// Every row of a list; none of anything else.
    pub fn rows<'a>(&self, scope: Scope<'a>) -> &'a [Value] {
        self.get(scope).and_then(Value::as_array).map_or(&[], Vec::as_slice)
    }

    pub fn scalar(&self, scope: Scope<'_>) -> Scalar {
        self.get(scope).map_or(Scalar::Missing, Scalar::of)
    }
}

#[derive(Debug, PartialEq)]
pub enum Expr {
    Literal(Scalar),
    Read(Path),
    /// How many a list has.
    Count(Path),
    /// How many of its rows the flag holds for.
    Tally(Path, Box<Expr>),
    Show(Box<Expr>, Format),
    Math(Math, Box<[Expr; 2]>),
    /// The second while the first holds, else the third.
    If(Box<[Expr; 3]>),
    Compare(Comparison, Box<[Expr; 2]>),
    And(Vec<Expr>),
    Or(Vec<Expr>),
    Not(Box<Expr>),
    /// The texts one after another; what is missing is left out.
    Join(Vec<Expr>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Comparison {
    Eq,
    Lt,
    Gt,
    /// The first text has the second in it, whatever the case, or the first is a list and the second one of it. What is
    /// not typed yet is in everything.
    Has,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Math {
    Add,
    Sub,
    Mul,
    Div,
}

/// A number in words.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Whole,
    Decimal,
    Percent,
    /// Seconds as 01:14, from an hour on as 1:02:14.
    Clock,
}

impl Format {
    fn words(self, n: f64) -> String {
        match self {
            Self::Whole => format!("{n:.0}"),
            Self::Decimal => format!("{n:.2}"),
            Self::Percent => format!("{:.0}%", n * 100.),
            Self::Clock => {
                let seconds = n.max(0.) as u64;
                let (hours, minutes, seconds) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
                if hours > 0 { format!("{hours}:{minutes:02}:{seconds:02}") } else { format!("{minutes:02}:{seconds:02}") }
            }
        }
    }
}

/// Collections and absent paths never become strings or action payloads.
#[derive(Debug, Clone, PartialEq)]
pub enum Scalar {
    Missing,
    Bool(bool),
    Number(f64),
    Text(Arc<str>),
}

impl Scalar {
    fn of(value: &Value) -> Self {
        match value {
            Value::Bool(on) => Self::Bool(*on),
            Value::String(text) if valid_text(text) => Self::Text(text.as_str().into()),
            _ => Self::number(value).unwrap_or(Self::Missing),
        }
    }

    pub fn is_true(&self) -> bool {
        matches!(self, Self::Bool(true))
    }

    pub fn text(self) -> Arc<str> {
        match self {
            Self::Text(text) => text,
            Self::Bool(value) => value.to_string().into(),
            Self::Number(n) => n.to_string().into(),
            Self::Missing => Arc::default(),
        }
    }

    pub fn number(value: &Value) -> Option<Self> {
        value.as_f64().filter(|n| n.abs() <= MAX_SAFE_INTEGER as f64).map(Self::Number)
    }
}

/// As an action carries it: nothing bound is `null`.
impl From<&Scalar> for Value {
    fn from(scalar: &Scalar) -> Self {
        match scalar {
            Scalar::Missing => Self::Null,
            Scalar::Bool(on) => Self::from(*on),
            Scalar::Number(n) if n.fract() == 0. && n.abs() <= MAX_SAFE_INTEGER as f64 => Self::from(*n as i64),
            Scalar::Number(n) => Self::from(*n),
            Scalar::Text(text) => Self::from(&**text),
        }
    }
}

impl Expr {
    pub(super) fn any(&self, test: &dyn Fn(&Path) -> bool) -> bool {
        match self {
            Self::Literal(_) => false,
            Self::Read(path) | Self::Count(path) => test(path),
            Self::Tally(path, flag) => test(path) || flag.any(test),
            Self::Compare(_, args) | Self::Math(_, args) => args.iter().any(|arg| arg.any(test)),
            Self::If(args) => args.iter().any(|arg| arg.any(test)),
            Self::And(args) | Self::Or(args) | Self::Join(args) => args.iter().any(|arg| arg.any(test)),
            Self::Not(arg) | Self::Show(arg, _) => arg.any(test),
        }
    }

    pub fn read(&self, scope: Scope<'_>) -> Scalar {
        use Scalar::{Bool, Missing, Number, Text};

        match self {
            Self::Literal(scalar) => scalar.clone(),
            Self::Read(path) => path.scalar(scope),
            Self::Count(path) => path.get(scope).and_then(Value::as_array).map_or(Missing, |items| Number(items.len() as f64)),
            Self::Tally(path, flag) => {
                let rows = path.get(scope).and_then(Value::as_array).and_then(|rows| scope.walk(rows));
                rows.map_or(Missing, |rows| Number(rows.iter().filter(|row| flag.read(scope.of(row)).is_true()).count() as f64))
            }
            Self::Show(value, format) => match value.read(scope) {
                Number(n) => Text(format.words(n).into()),
                _ => Missing,
            },
            Self::Math(op, pair) => {
                let (Number(a), Number(b)) = (pair[0].read(scope), pair[1].read(scope)) else { return Missing };
                let n = match op {
                    Math::Add => a + b,
                    Math::Sub => a - b,
                    Math::Mul => a * b,
                    Math::Div => a / b,
                };
                if n.abs() <= MAX_SAFE_INTEGER as f64 { Number(n) } else { Missing }
            }
            Self::If(args) => args[if args[0].read(scope).is_true() { 1 } else { 2 }].read(scope),
            Self::Compare(Comparison::Has, pair)
                if let Self::Read(path) = &pair[0]
                    && let Some(Value::Array(items)) = path.get(scope) =>
            {
                let wanted = pair[1].read(scope).text();
                if wanted.is_empty() {
                    return Bool(true);
                }
                let is_it = |item: &Value| item.as_str().map_or_else(|| Scalar::of(item).text() == wanted, |text| *text == *wanted);
                scope.walk(items).map_or(Missing, |items| Bool(items.iter().any(is_it)))
            }
            Self::Compare(op, pair) => {
                let (left, right) = (pair[0].read(scope), pair[1].read(scope));
                match (op, left, right) {
                    (Comparison::Has, _, Missing) => Bool(true),
                    (_, Missing, _) | (_, _, Missing) => Missing,
                    (Comparison::Has, a, b) => Bool(a.text().to_lowercase().contains(&b.text().trim().to_lowercase())),
                    (Comparison::Eq, a, b) => Bool(a == b),
                    (Comparison::Lt, Number(a), Number(b)) => Bool(a < b),
                    (Comparison::Gt, Number(a), Number(b)) => Bool(a > b),
                    _ => Missing,
                }
            }
            Self::And(args) | Self::Or(args) => {
                let decisive = matches!(self, Self::Or(_));
                let mut result = Bool(!decisive);
                for arg in args {
                    match arg.read(scope) {
                        Bool(value) if value == decisive => return Bool(value),
                        Bool(_) => {}
                        _ => result = Missing,
                    }
                }
                result
            }
            Self::Not(arg) => match arg.read(scope) {
                Bool(value) => Bool(!value),
                _ => Missing,
            },
            Self::Join(args) => {
                let mut text = String::new();
                args.iter().for_each(|arg| text.push_str(&arg.read(scope).text()));
                Text(text.into())
            }
        }
    }
}
