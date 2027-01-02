//! A view with its words in place: read once per change of what it reads, never while drawing. A list's rows are read as
//! they come into sight.

use std::{collections::HashSet, rc::Rc, sync::Arc};

use gpui_kit::SharedString;
use model::panels::{
    Align, Body, Button, Choice, Control, Empty, Expr, Glyph, Group, Hint, INPUT, Kind, List, Listed, Look, Node, Note, Options, Pad, Path,
    Press, Prose, Range, Role, Scalar, Scope, Sizing, Tile, Tone, Typed,
};
use serde_json::Value;

const BADGE: usize = 24;

pub(super) struct Drawn {
    pub key: SharedString,
    pub size: Sizing,
    pub face: Face,
}

pub(super) enum Face {
    Group(Group, Vec<Drawn>),
    Card {
        nodes: Vec<Drawn>,
        gap: f32,
        press: Option<Pressed>,
        selected: bool,
    },
    List,
    Space,
    Divider(Option<SharedString>),
    Text {
        text: SharedString,
        role: Role,
        tone: Tone,
        lines: u8,
        align: Align,
    },
    Stat {
        label: SharedString,
        value: SharedString,
        line: bool,
        tone: Tone,
    },
    Markdown(SharedString),
    Picture {
        picture: SharedString,
        alt: SharedString,
        ratio: Option<f32>,
        whole: bool,
        plain: bool,
    },
    Icon {
        glyph: Glyph,
        tone: Tone,
        alt: Option<SharedString>,
    },
    Badge {
        label: SharedString,
        tone: Tone,
        outline: bool,
        icon: Option<Glyph>,
    },
    /// Of an unknown length without a value.
    Progress {
        label: Option<SharedString>,
        value: Option<f32>,
        number: bool,
    },
    Empty(EmptyFace),
    Callout {
        tone: Tone,
        title: Option<SharedString>,
        text: Option<SharedString>,
        button: Option<ButtonFace>,
    },
    Tile(TileFace),
    Button(ButtonFace),
    Control(ControlFace),
}

#[derive(Clone)]
pub(super) struct Pressed {
    pub action: Arc<str>,
    pub value: Value,
    pub disabled: bool,
    pub reason: Option<SharedString>,
}

pub(super) struct ButtonFace {
    pub press: Pressed,
    pub label: Option<SharedString>,
    pub icon: Option<Glyph>,
    /// How it is called, whatever it shows.
    pub name: SharedString,
    pub look: Look,
    pub bad: bool,
    pub busy: bool,
}

pub(super) struct EmptyFace {
    pub icon: Option<Glyph>,
    pub title: SharedString,
    pub text: Option<SharedString>,
    pub buttons: Vec<ButtonFace>,
}

pub(super) struct TileFace {
    pub picture: Option<SharedString>,
    pub ratio: f32,
    pub title: SharedString,
    pub note: Option<NoteFace>,
    pub corner: Option<NoteFace>,
    pub press: Option<Pressed>,
    pub selected: bool,
}

pub(super) struct NoteFace {
    pub icon: Option<Glyph>,
    pub text: Option<SharedString>,
    pub tone: Tone,
}

pub(super) struct ControlFace {
    pub action: Option<Arc<str>>,
    pub label: Option<SharedString>,
    pub hint: Option<SharedString>,
    pub value: Scalar,
    pub readout: SharedString,
    pub disabled: bool,
    pub reason: Option<SharedString>,
    pub kind: KindFace,
}

pub(super) enum KindFace {
    Toggle,
    Slider(Steps),
    Steps(Steps),
    Tabs(Choices),
    Segmented(Choices),
    Select { options: Choices, placeholder: Option<SharedString> },
    Input { typed: Typed, placeholder: Option<SharedString>, error: Option<SharedString>, limit: u16 },
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Steps {
    pub min: f64,
    pub max: f64,
    pub step: f64,
    pub unit: Option<SharedString>,
}

pub(super) struct Choices {
    pub rows: Rc<[Picked]>,
    pub labels: Rc<[SharedString]>,
    pub current: Option<usize>,
}

pub(super) struct Picked {
    pub id: Arc<str>,
    pub label: SharedString,
    pub count: Option<SharedString>,
}

pub(super) struct HintFace {
    pub pad: Pad,
    pub label: SharedString,
    pub press: Option<Pressed>,
}

fn words(expr: &Expr, scope: Scope<'_>) -> SharedString {
    visible(expr.read(scope).text())
}

/// Only what is read: an id keeps every character it has.
fn visible(text: Arc<str>) -> SharedString {
    if text.contains(model::unseen) { text.replace(model::unseen, "").into() } else { text.into() }
}

/// Nothing to say is nothing drawn.
fn said(expr: &Option<Expr>, scope: Scope<'_>) -> Option<SharedString> {
    expr.as_ref().map(|expr| words(expr, scope)).filter(|text| !text.is_empty())
}

fn on(expr: &Option<Expr>, scope: Scope<'_>) -> bool {
    expr.as_ref().is_some_and(|expr| expr.read(scope).is_true())
}

fn glyph_note(notes: &[Note], scope: Scope<'_>) -> Option<NoteFace> {
    let note = notes.iter().find(|note| scope.visible(&note.when))?;
    Some(NoteFace { icon: note.icon, text: said(&note.text, scope), tone: note.tone })
}

impl Drawn {
    /// What one button around it is called: the first words in it.
    pub fn words(&self) -> Option<SharedString> {
        match &self.face {
            Face::Text { text: words, .. } | Face::Picture { alt: words, .. } | Face::Stat { label: words, .. } => Some(words.clone()),
            Face::Tile(tile) => Some(tile.title.clone()),
            Face::Control(control) => control.label.clone(),
            Face::Group(_, nodes) | Face::Card { nodes, .. } => nodes.iter().find_map(Self::words),
            _ => None,
        }
    }
}

/// Of a grid's first tile; none when it is as the others.
pub(super) fn lead(list: &List, scope: Scope<'_>) -> Option<(SharedString, Option<SharedString>)> {
    let lead = list.lead.as_ref().filter(|lead| scope.visible(&lead.when))?;
    Some((said(&lead.label, scope).unwrap_or_default(), said(&lead.text, scope)))
}

impl Pressed {
    fn bind(press: &Press, scope: Scope<'_>) -> Self {
        let value = press.value.as_ref().map_or(Scalar::Missing, |value| value.read(scope));
        let lost = press.value.is_some() && value == Scalar::Missing;
        Self {
            action: press.action.clone(),
            value: (&value).into(),
            disabled: lost || scope.disabled(&press.disabled),
            reason: said(&press.reason, scope),
        }
    }
}

impl ButtonFace {
    fn bind(button: &Button, scope: Scope<'_>) -> Self {
        let label = said(&button.label, scope);
        Self {
            press: Pressed::bind(&button.press, scope),
            name: label.clone().or_else(|| said(&button.alt, scope)).unwrap_or_default(),
            label,
            icon: button.icon,
            look: button.look,
            bad: button.bad,
            busy: on(&button.busy, scope),
        }
    }
}

impl EmptyFace {
    pub fn bind(empty: &Empty, scope: Scope<'_>) -> Self {
        Self {
            icon: empty.icon,
            title: words(&empty.title, scope),
            text: said(&empty.text, scope),
            buttons: empty.buttons.iter().map(|button| ButtonFace::bind(button, scope)).collect(),
        }
    }
}

impl TileFace {
    fn bind(tile: &Tile, scope: Scope<'_>) -> Self {
        Self {
            picture: said(&tile.picture, scope),
            ratio: tile.ratio,
            title: words(&tile.title, scope),
            note: glyph_note(&tile.notes, scope),
            corner: glyph_note(&tile.corners, scope),
            press: tile.press.as_ref().map(|press| Pressed::bind(press, scope)),
            selected: on(&tile.selected, scope),
        }
    }
}

impl Steps {
    /// None when a bound is missing or they leave nothing between them.
    fn bind(range: &Range, scope: Scope<'_>) -> Option<Self> {
        let number = |expr: &Expr| match expr.read(scope) {
            Scalar::Number(n) => Some(n),
            _ => None,
        };
        let (min, max, step) = (number(&range.min)?, number(&range.max)?, number(&range.step)?);
        (min < max && step > 0.).then(|| Self { min, max, step, unit: said(&range.unit, scope) })
    }

    /// The nearest step to it within the bounds.
    pub fn settle(&self, value: f64) -> f64 {
        // The stepper clamps to the end even when the last interval is shorter.
        if value >= self.max {
            return self.max;
        }
        let steps = ((value - self.min) / self.step).round();
        // Steps such as 0.1 leave a tail a person never typed.
        let value = ((self.min + steps * self.step) * 1e6).round() / 1e6;
        value.clamp(self.min, self.max)
    }

    /// A discrete track includes both ends. An uneven last step cannot use the kit's uniform grid.
    pub fn stops(&self) -> Option<u8> {
        let intervals = (self.max - self.min) / self.step;
        let count = intervals.round();
        ((1. ..=254.).contains(&count) && (intervals - count).abs() < 1e-6).then(|| count as u8 + 1)
    }

    pub fn words(&self, value: f64) -> String {
        let digits = (0..4).find(|digits| (self.step * 10f64.powi(*digits)).fract().abs() < 1e-6).unwrap_or(4) as usize;
        match &self.unit {
            Some(unit) => format!("{value:.digits$} {unit}"),
            None => format!("{value:.digits$}"),
        }
    }
}

pub(super) fn options(options: &Options, scope: Scope<'_>) -> Vec<Picked> {
    let mut seen = HashSet::new();
    let choice = |choice: &Choice| {
        let (label, count) = (words(&choice.label, scope), said(&choice.count, scope));
        Some(Picked { id: choice.id.clone(), label, count })
    };
    let read = options.read.iter().flat_map(|Listed { items, id, label, count }| {
        items.rows(scope).iter().map(move |row| {
            let of = |path: &Path| path.scalar(scope.of(row));
            let text = |scalar: Scalar| Some(scalar.text()).filter(|text| !text.is_empty());
            let count = count.as_ref().and_then(|count| text(of(count))).map(visible);
            Some(Picked { id: text(of(id))?, label: visible(text(of(label))?), count })
        })
    });
    let all = options.said.iter().map(choice).chain(read).flatten();
    all.filter(|option| seen.insert(option.id.clone())).take(options.most).collect()
}

impl ControlFace {
    fn bind(key: &str, control: &Control, scope: Scope<'_>) -> Self {
        let value = control.value.as_ref().map_or(Scalar::Missing, |value| value.read(scope));
        let choices = |of| {
            let rows = options(of, scope);
            let labels = rows.iter().map(|option| option.label.clone()).collect();
            let held = scope.topic(INPUT).and_then(|input| input.get(key)).and_then(Value::as_str);
            let id = held.map(Arc::from).unwrap_or_else(|| value.clone().text());
            let current = rows.iter().position(|option| option.id == id);
            Choices { rows: rows.into(), labels, current }
        };
        let kind = match &control.kind {
            Kind::Toggle => Some(KindFace::Toggle),
            Kind::Slider(range) => Steps::bind(range, scope).map(KindFace::Slider),
            Kind::Steps(range) => Steps::bind(range, scope).map(KindFace::Steps),
            Kind::Tabs(of) => Some(KindFace::Tabs(choices(of))),
            Kind::Segmented(of) => Some(KindFace::Segmented(choices(of))),
            Kind::Select { options: of, placeholder } => {
                Some(KindFace::Select { options: choices(of), placeholder: said(placeholder, scope) })
            }
            Kind::Input { typed, placeholder, error, limit } => {
                let (placeholder, error) = (said(placeholder, scope), said(error, scope));
                Some(KindFace::Input { typed: *typed, placeholder, error, limit: *limit })
            }
        };
        let right = match &kind {
            Some(KindFace::Toggle) => matches!(value, Scalar::Bool(_)),
            Some(KindFace::Slider(_) | KindFace::Steps(_)) => matches!(value, Scalar::Number(_)),
            Some(_) => true,
            None => false,
        };
        let readout = match (&kind, &value) {
            (Some(KindFace::Slider(steps) | KindFace::Steps(steps)), Scalar::Number(n)) => steps.words(*n).into(),
            _ => SharedString::default(),
        };
        Self {
            action: control.action.clone(),
            label: said(&control.label, scope),
            hint: said(&control.hint, scope),
            value,
            readout,
            disabled: !right || scope.disabled(&control.disabled),
            reason: said(&control.reason, scope),
            kind: kind.unwrap_or(KindFace::Steps(Steps { min: 0., max: 1., step: 1., unit: None })),
        }
    }
}

impl Drawn {
    /// None while its `when` does not hold.
    pub fn bind(node: &Node, scope: Scope<'_>) -> Option<Self> {
        if !scope.visible(&node.when) {
            return None;
        }
        let all = |nodes: &[Node]| nodes.iter().filter_map(|node| Self::bind(node, scope)).collect::<Vec<_>>();
        let face = match &node.body {
            Body::Group(group, nodes) => Face::Group(*group, all(nodes)),
            Body::Card { nodes, gap, press, selected } => Face::Card {
                nodes: all(nodes),
                gap: *gap,
                press: press.as_ref().map(|press| Pressed::bind(press, scope)),
                selected: on(selected, scope),
            },
            Body::List(_) => Face::List,
            Body::Space => Face::Space,
            Body::Divider { label } => Face::Divider(said(label, scope)),
            Body::Text { text, role, tone, lines, align } => {
                Face::Text { text: words(text, scope), role: *role, tone: *tone, lines: *lines, align: *align }
            }
            Body::Stat { label, value, line, tone } => {
                Face::Stat { label: words(label, scope), value: words(value, scope), line: *line, tone: *tone }
            }
            Body::Markdown(Prose::Said(text)) => Face::Markdown(model::clean(text).into()),
            Body::Markdown(Prose::Read(path)) => Face::Markdown(model::clean(path.prose(scope).unwrap_or_default()).into()),
            Body::Picture { picture, alt, ratio, whole, plain } => {
                Face::Picture { picture: words(picture, scope), alt: words(alt, scope), ratio: *ratio, whole: *whole, plain: *plain }
            }
            Body::Icon { glyph, tone, alt } => Face::Icon { glyph: *glyph, tone: *tone, alt: said(alt, scope) },
            Body::Badge { label, tone, outline, icon } => {
                let label = words(label, scope);
                let end = label.char_indices().nth(BADGE).map(|(end, _)| end);
                let label = end.map_or(label.clone(), |end| format!("{}…", &label[..end]).into());
                Face::Badge { label, tone: *tone, outline: *outline, icon: *icon }
            }
            Body::Progress { label, value, number } => {
                let value = value.as_ref().and_then(|value| match value.read(scope) {
                    Scalar::Number(n) => Some(n.clamp(0., 1.) as f32),
                    _ => None,
                });
                Face::Progress { label: said(label, scope), value, number: *number }
            }
            Body::Empty(empty) => Face::Empty(EmptyFace::bind(empty, scope)),
            Body::Callout { tone, title, text, button } => Face::Callout {
                tone: *tone,
                title: said(title, scope),
                text: said(text, scope),
                button: button.as_ref().map(|button| ButtonFace::bind(button, scope)),
            },
            Body::Tile(tile) => Face::Tile(TileFace::bind(tile, scope)),
            Body::Button(button) => Face::Button(ButtonFace::bind(button, scope)),
            Body::Control(control) => Face::Control(ControlFace::bind(&node.key, control, scope)),
        };
        Some(Self { key: SharedString::from(&node.key), size: node.size, face })
    }

    pub fn find(&self, key: &str) -> Option<&Face> {
        match &self.face {
            face if self.key == key => Some(face),
            Face::Group(_, nodes) | Face::Card { nodes, .. } => nodes.iter().find_map(|node| node.find(key)),
            _ => None,
        }
    }
}

impl HintFace {
    pub fn bind(hint: &Hint, scope: Scope<'_>) -> Option<Self> {
        let press = hint.press.as_ref().map(|press| Pressed::bind(press, scope));
        scope.visible(&hint.when).then(|| Self { pad: hint.pad, label: words(&hint.label, scope), press })
    }
}
