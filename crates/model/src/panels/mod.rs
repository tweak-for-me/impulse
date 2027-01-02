//! What a plugin's screen is made of: boxes, pictures, words and controls, and lists that name the rows they read and
//! never copy them.

mod expr;
mod list;
#[cfg(test)]
mod tests;
mod visit;

use std::sync::Arc;

pub use expr::{Comparison, Expr, Format, MAX_PROSE, MAX_TEXT, Math, Part, Path, Scalar, Scope, Snapshot, WALKS, valid_prose, valid_text};
pub use list::{Lay, Lead, List, MAX_ROWS, RowId, Rows, Sort};

/// The roots a screen has beside the topics: its own state, the chosen row of each list, what each field holds, and the
/// clock (`time.now`, in seconds), which redraws only a screen that reads it.
pub const STATE: &str = "state";
/// What the plugin keeps (`Guest::kept`), the same in every screen of it.
pub const STORAGE: &str = "storage";
pub const FOCUS: &str = "focus";
/// The key of the control with the focus, in `FOCUS`; no node has it for its own.
pub const HERE: &str = "here";
pub const INPUT: &str = "input";
pub const TIME: &str = "time";

/// Impulse's glyphs a plugin may name. An author's own drawing is a picture.
pub const GLYPHS: [&str; 49] = [
    "auto",
    "bell",
    "bug",
    "camera",
    "check",
    "clock",
    "close",
    "cloud",
    "code",
    "coins",
    "compass",
    "crosshair",
    "crown",
    "download",
    "edit",
    "external",
    "eye",
    "file",
    "flame",
    "folder",
    "gem",
    "ghost",
    "heart",
    "help",
    "info",
    "keyboard",
    "layers",
    "lock",
    "map",
    "minus",
    "mods",
    "palette",
    "pin",
    "play",
    "plus",
    "rocket",
    "search",
    "settings",
    "shield",
    "skull",
    "star",
    "swords",
    "sync",
    "table",
    "trash",
    "undo",
    "volume",
    "warn",
    "zap",
];

#[derive(Debug)]
pub struct View {
    /// Seen from afar, moved by a controller or a thumb.
    pub large: bool,
    /// What Esc and B ask for in place of leaving the screen.
    pub back: Option<Arc<str>>,
    /// The key of what is in focus at first.
    pub focus: Option<Arc<str>>,
    pub hints: Vec<Hint>,
    pub root: Node,
}

/// What a button of a controller does here. Only X and Y are the screen's to give an action.
#[derive(Debug)]
pub struct Hint {
    pub pad: Pad,
    pub label: Expr,
    pub when: Option<Expr>,
    pub press: Option<Press>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pad {
    A,
    B,
    X,
    Y,
    /// LB and RB: through the tabs.
    Bumpers,
}

#[derive(Debug)]
pub struct Node {
    pub key: Arc<str>,
    pub when: Option<Expr>,
    pub size: Sizing,
    pub body: Body,
}

/// Where nothing is said, by its kind: words, pictures and buttons as they are, a field and a list as wide as the box.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sizing {
    pub width: Option<Length>,
    pub height: Option<Length>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Length {
    Fit,
    /// What the others leave.
    Fill,
    Px(f32),
    /// Of the box it is in, 0 to 1.
    Part(f32),
}

#[derive(Debug)]
pub enum Body {
    Group(Group, Vec<Node>),
    Card { nodes: Vec<Node>, gap: f32, press: Option<Press>, selected: Option<Expr> },
    List(Arc<List>),
    Space,
    Divider { label: Option<Expr> },
    Text { text: Expr, role: Role, tone: Tone, lines: u8, align: Align },
    Stat { label: Expr, value: Expr, line: bool, tone: Tone },
    Markdown(Prose),
    Picture { picture: Expr, alt: Expr, ratio: Option<f32>, whole: bool, plain: bool },
    Icon { glyph: Glyph, tone: Tone, alt: Option<Expr> },
    Badge { label: Expr, tone: Tone, outline: bool, icon: Option<Glyph> },
    Progress { label: Option<Expr>, value: Option<Expr>, number: bool },
    Empty(Empty),
    Callout { tone: Tone, title: Option<Expr>, text: Option<Expr>, button: Option<Button> },
    Tile(Tile),
    Button(Button),
    Control(Box<Control>),
}

/// One of `GLYPHS`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Glyph(pub &'static str);

#[derive(Debug)]
pub enum Prose {
    Said(Arc<str>),
    Read(Path),
}

/// What a press tells. A value that is named and missing leaves it out of reach.
#[derive(Debug)]
pub struct Press {
    pub action: Arc<str>,
    pub value: Option<Expr>,
    pub disabled: Option<Expr>,
    /// Why it is disabled.
    pub reason: Option<Expr>,
}

#[derive(Debug)]
pub struct Button {
    pub press: Press,
    pub label: Option<Expr>,
    pub icon: Option<Glyph>,
    /// Its name when it has no label.
    pub alt: Option<Expr>,
    pub look: Look,
    pub bad: bool,
    pub busy: Option<Expr>,
}

#[derive(Debug)]
pub struct Empty {
    pub icon: Option<Glyph>,
    pub title: Expr,
    pub text: Option<Expr>,
    pub buttons: Vec<Button>,
}

/// A cover with its name; the whole of it is one button.
#[derive(Debug)]
pub struct Tile {
    pub picture: Option<Expr>,
    pub ratio: f32,
    pub title: Expr,
    /// The first that shows is the second line.
    pub notes: Vec<Note>,
    /// The first that shows is over the picture, at its top right.
    pub corners: Vec<Note>,
    pub press: Option<Press>,
    pub selected: Option<Expr>,
}

#[derive(Debug)]
pub struct Note {
    pub when: Option<Expr>,
    pub icon: Option<Glyph>,
    pub text: Option<Expr>,
    pub tone: Tone,
}

/// What holds a value: a switch, a number, a choice, a text. It tells the new one, never changes what it reads.
#[derive(Debug)]
pub struct Control {
    /// None: what is chosen stays the screen's own, under `input.<key>`.
    pub action: Option<Arc<str>>,
    pub label: Option<Expr>,
    pub hint: Option<Expr>,
    pub value: Option<Expr>,
    pub disabled: Option<Expr>,
    pub reason: Option<Expr>,
    pub kind: Kind,
}

#[derive(Debug)]
pub enum Kind {
    Toggle,
    Slider(Range),
    Steps(Range),
    Tabs(Options),
    Segmented(Options),
    Select { options: Options, placeholder: Option<Expr> },
    Input { typed: Typed, placeholder: Option<Expr>, error: Option<Expr>, limit: u16 },
}

#[derive(Debug)]
pub struct Range {
    pub min: Expr,
    pub max: Expr,
    pub step: Expr,
    pub unit: Option<Expr>,
}

#[derive(Debug)]
pub struct Options {
    /// Before those a topic has.
    pub said: Vec<Choice>,
    pub read: Option<Listed>,
    pub most: usize,
}

/// Rows of a topic as options; each path but `items` is of the row.
#[derive(Debug)]
pub struct Listed {
    pub items: Path,
    pub id: Path,
    pub label: Path,
    pub count: Option<Path>,
}

#[derive(Debug)]
pub struct Choice {
    pub id: Arc<str>,
    pub label: Expr,
    pub count: Option<Expr>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Typed {
    Text,
    Number,
    Search,
}

/// A box of others.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Group {
    pub flow: Flow,
    pub gap: f32,
    /// Above and below, then at the sides.
    pub pad: [f32; 2],
    /// Left to right.
    pub align: Align,
    /// Top to bottom.
    pub stand: Align,
    /// Scrolls by itself; the rest of the screen then stays in place.
    pub scroll: bool,
    /// Fades into the page below, so words read over a picture.
    pub shade: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flow {
    Column,
    Row,
    /// A row that goes on below when it is full.
    Wrap,
    /// One over another, each as large as the box.
    Stack,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Start,
    Center,
    End,
    /// Across the flow each is as large as the box; along it the room goes between them.
    Spread,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Title,
    Heading,
    Body,
    Hint,
    Label,
    Figure,
    Code,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tone {
    #[default]
    Normal,
    Quiet,
    Accent,
    Good,
    Warning,
    Bad,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Look {
    Main,
    #[default]
    Usual,
    Quiet,
}
