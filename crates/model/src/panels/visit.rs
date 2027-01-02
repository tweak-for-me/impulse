//! Every path a screen reads, so a topic that changed redraws only what shows it.

use super::{Body, Button, Control, Empty, Expr, Kind, Lead, List, Node, Note, Options, Path, Press, Prose, Range, Snapshot, Tile, View};

type Test<'a> = &'a dyn Fn(&Path) -> bool;

impl View {
    /// Whether anything here reads a topic that `new` has another copy of.
    pub fn changed(&self, old: &Snapshot, new: &Snapshot) -> bool {
        self.any(&|path| path.changed(old, new))
    }

    /// Whether anything here reads the root `topic`.
    pub fn reads(&self, topic: &str) -> bool {
        self.any(&|path| path.reads(topic))
    }

    fn any(&self, test: Test) -> bool {
        let hints =
            || self.hints.iter().any(|hint| hint.label.any(test) || some(&hint.when, test) || hint.press.iter().any(|p| p.any(test)));
        self.root.any(test) || hints()
    }
}

fn some(expr: &Option<Expr>, test: Test) -> bool {
    expr.as_ref().is_some_and(|expr| expr.any(test))
}

impl Expr {
    pub(super) fn changed(&self, old: &Snapshot, new: &Snapshot) -> bool {
        self.any(&|path| path.changed(old, new))
    }
}

impl Node {
    /// This one and those in it, in order; not a list's row, which is drawn as many times as there are rows.
    pub fn walk<'a>(&'a self, f: &mut impl FnMut(&'a Self)) {
        f(self);
        if let Body::Group(_, nodes) | Body::Card { nodes, .. } = &self.body {
            nodes.iter().for_each(|node| node.walk(f));
        }
    }

    pub(super) fn any(&self, test: Test) -> bool {
        some(&self.when, test) || self.body.any(test)
    }
}

impl Body {
    fn any(&self, test: Test) -> bool {
        match self {
            Self::Space | Self::Icon { alt: None, .. } | Self::Markdown(Prose::Said(_)) => false,
            Self::Group(_, nodes) => nodes.iter().any(|node| node.any(test)),
            Self::Card { nodes, press, selected, .. } => {
                nodes.iter().any(|node| node.any(test)) || press.iter().any(|press| press.any(test)) || some(selected, test)
            }
            Self::List(list) => list.any(test),
            Self::Divider { label } | Self::Icon { alt: label, .. } => some(label, test),
            Self::Text { text: label, .. } | Self::Badge { label, .. } => label.any(test),
            Self::Stat { label, value, .. } => label.any(test) || value.any(test),
            Self::Markdown(Prose::Read(path)) => test(path),
            Self::Picture { picture, alt, .. } => picture.any(test) || alt.any(test),
            Self::Progress { label, value, .. } => some(label, test) || some(value, test),
            Self::Empty(empty) => empty.any(test),
            Self::Callout { title, text, button, .. } => some(title, test) || some(text, test) || button.iter().any(|b| b.any(test)),
            Self::Tile(tile) => tile.any(test),
            Self::Button(button) => button.any(test),
            Self::Control(control) => control.any(test),
        }
    }
}

impl List {
    fn any(&self, test: Test) -> bool {
        let lead = || self.lead.iter().flat_map(Lead::said).any(|expr| expr.any(test));
        test(&self.items) || some(&self.keep, test) || self.template.any(test) || self.empty.iter().any(|empty| empty.any(test)) || lead()
    }
}

impl Press {
    fn any(&self, test: Test) -> bool {
        [&self.value, &self.disabled, &self.reason].into_iter().any(|expr| some(expr, test))
    }
}

impl Button {
    fn any(&self, test: Test) -> bool {
        self.press.any(test) || [&self.label, &self.alt, &self.busy].into_iter().any(|expr| some(expr, test))
    }
}

impl Empty {
    fn any(&self, test: Test) -> bool {
        self.title.any(test) || some(&self.text, test) || self.buttons.iter().any(|button| button.any(test))
    }
}

impl Tile {
    fn any(&self, test: Test) -> bool {
        let note = |note: &Note| some(&note.when, test) || some(&note.text, test);
        self.title.any(test)
            || some(&self.picture, test)
            || some(&self.selected, test)
            || self.press.iter().any(|press| press.any(test))
            || self.notes.iter().chain(&self.corners).any(note)
    }
}

impl Control {
    fn any(&self, test: Test) -> bool {
        let Self { label, hint, value, disabled, reason, kind, .. } = self;
        [label, hint, value, disabled, reason].into_iter().any(|expr| some(expr, test))
            || match kind {
                Kind::Toggle => false,
                Kind::Slider(range) | Kind::Steps(range) => range.any(test),
                Kind::Tabs(options) | Kind::Segmented(options) => options.any(test),
                Kind::Select { options, placeholder } => options.any(test) || some(placeholder, test),
                Kind::Input { placeholder, error, .. } => some(placeholder, test) || some(error, test),
            }
    }
}

impl Range {
    fn any(&self, test: Test) -> bool {
        [&self.min, &self.max, &self.step].into_iter().any(|expr| expr.any(test)) || some(&self.unit, test)
    }
}

impl Options {
    fn any(&self, test: Test) -> bool {
        self.said.iter().any(|choice| choice.label.any(test) || some(&choice.count, test))
            || self.read.as_ref().is_some_and(|read| test(&read.items))
    }
}
