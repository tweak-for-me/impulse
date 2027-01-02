//! What a screen keeps by itself over any number of its views: what its fields hold, and the chosen row of each list.

use std::{cell::Cell, collections::HashMap, sync::Arc};

use gpui_kit::SharedString;
use model::panels::{Body, Control, FOCUS, HERE, INPUT, Kind, List, Node, RowId, Rows, Scalar, Scope, Snapshot, View, WALKS};
use serde_json::{Map, Value};

use super::page::{Drawn, Face, HintFace};

#[derive(Default)]
pub(super) struct Page {
    pub topics: Arc<Snapshot>,
    pub revision: usize,
    pub root: Option<Drawn>,
    pub hints: Vec<HintFace>,
    pub lists: HashMap<SharedString, Rows>,
}

/// The lists whose chosen rows are kept for a view that has them again.
const LISTS: usize = 64;

#[derive(Default)]
pub(super) struct Kept {
    held: HashMap<SharedString, Held>,
    /// The roots as the last page read them: the same copy while nothing in them has changed.
    input: Arc<Value>,
    focus: Arc<Value>,
    chosen: HashMap<SharedString, (RowId, usize)>,
}

/// A field's value. The view's own, when it says another one, is over the user's.
struct Held {
    said: Scalar,
    value: Arc<str>,
}

impl Kept {
    pub fn value(&self, key: &str) -> Arc<str> {
        self.held.get(key).map(|held| held.value.clone()).unwrap_or_default()
    }

    pub fn holds(&self, key: &str) -> bool {
        self.held.contains_key(key)
    }

    /// Whether it is another one.
    pub fn hold(&mut self, key: &SharedString, value: &str) -> bool {
        let Some(held) = self.held.get_mut(key).filter(|held| &*held.value != value) else { return false };
        held.value = value.into();
        let mut input = self.input.as_object().cloned().unwrap_or_default();
        input.insert(key.to_string(), value.into());
        self.input = Arc::new(Value::Object(input));
        true
    }

    /// What every field holds, as an action carries it.
    pub fn input(&self) -> Arc<Value> {
        self.input.clone()
    }

    pub fn chosen(&self, list: &str) -> Option<usize> {
        self.chosen.get(list).map(|(_, at)| *at)
    }

    /// Whether it is another row.
    pub fn choose(&mut self, list: &SharedString, rows: &Rows, at: usize) -> bool {
        let Some(id) = rows.ids.get(at) else { return false };
        let last = self.chosen.insert(list.clone(), (id.clone(), at));
        last.is_none_or(|(last, _)| last != *id)
    }

    /// The control with the focus. Whether it is another one.
    pub fn stand(&mut self, key: &str) -> bool {
        self.mark(HERE, &key.into())
    }

    fn mark(&mut self, name: &str, value: &Value) -> bool {
        if self.focus.get(name).unwrap_or(&Value::Null) == value {
            return false;
        }
        let mut focus = self.focus.as_object().cloned().unwrap_or_default();
        focus.insert(name.to_owned(), value.clone());
        self.focus = Arc::new(Value::Object(focus));
        true
    }

    fn settle(&mut self, view: &View, scope: Scope<'_>) {
        let mut next = HashMap::new();
        view.root.walk(&mut |node| {
            if let Body::Control(control) = &node.body
                && let Some(first) = first(control)
            {
                let key = SharedString::from(&node.key);
                let said = control.value.as_ref().map_or(Scalar::Missing, |value| value.read(scope));
                // Tabs whose rows came after them had none to begin with.
                let unset = |held: &Held| said == Scalar::Missing && held.value.is_empty();
                let held = self.held.remove(&key).filter(|held| held.said == said && !unset(held));
                let held = held.unwrap_or_else(|| {
                    let value = if said == Scalar::Missing { first(scope) } else { said.clone().text() };
                    Held { said, value }
                });
                next.insert(key, held);
            }
        });
        self.held = next;
        let input = self.held.iter().map(|(key, held)| (key.to_string(), Value::from(&*held.value))).collect::<Map<_, _>>();
        share(&mut self.input, Value::Object(input));
    }

    /// A plugin may name its lists anew in every view.
    fn forget(&mut self, lists: &HashMap<SharedString, Rows>) {
        if self.chosen.len() <= LISTS {
            return;
        }
        self.chosen.retain(|list, _| lists.contains_key(list));
        if let Some(focus) = self.focus.as_object() {
            let left = focus.iter().filter(|(name, _)| *name == HERE || lists.contains_key(name.as_str()));
            self.focus = Arc::new(left.map(|(name, row)| (name.clone(), row.clone())).collect::<Map<_, _>>().into());
        }
    }

    /// The row chosen before, or the one now in its place.
    fn restore(&mut self, key: &SharedString, rows: &Rows) -> Option<usize> {
        let last = rows.ids.len().checked_sub(1)?;
        let at = self.chosen.get(key).map_or(0, |(id, at)| {
            let same = rows.ids.get(*at) == Some(id);
            if same { *at } else { rows.ids.iter().position(|now| now == id).unwrap_or(*at).min(last) }
        });
        self.chosen.insert(key.clone(), (rows.ids[at].clone(), at));
        Some(at)
    }
}

/// What a field of the screen's own starts with; none of them is anything else's.
fn first(control: &Control) -> Option<impl Fn(Scope<'_>) -> Arc<str>> {
    let options = match &control.kind {
        Kind::Tabs(options) | Kind::Segmented(options) => Some(options),
        Kind::Select { .. } | Kind::Input { .. } => None,
        Kind::Toggle | Kind::Slider(_) | Kind::Steps(_) => return None,
    };
    Some(move |scope: Scope<'_>| {
        let first = options.and_then(|of| super::page::options(of, scope).into_iter().next());
        first.map(|choice| choice.id).unwrap_or_default()
    })
}

fn share(kept: &mut Arc<Value>, value: Value) {
    if **kept != value {
        *kept = Arc::new(value);
    }
}

impl Page {
    /// A former view's callbacks may still be queued when the next one arrives: none of them is of this revision.
    pub fn cleared(&self) -> Self {
        Self { revision: self.revision + 1, ..Self::default() }
    }

    /// Fields first, then the lists in their order: a list may read a field and the chosen row of a list above it.
    pub fn next(&self, view: &View, mut topics: Snapshot, kept: &mut Kept) -> Self {
        let mut page = self.cleared();
        let walks = Cell::new(WALKS);
        kept.settle(view, Scope::new(&topics).within(&walks));
        topics.share(INPUT, kept.input.clone());
        topics.share(FOCUS, kept.focus.clone());
        view.root.walk(&mut |node| {
            if let Body::List(list) = &node.body {
                page.list(node, list, (&mut topics, &walks), self, kept);
            }
        });
        kept.forget(&page.lists);
        let scope = Scope::new(&topics).within(&walks);
        page.root = Drawn::bind(&view.root, scope);
        page.hints = view.hints.iter().filter_map(|hint| HintFace::bind(hint, scope)).collect();
        page.topics = Arc::new(topics);
        page
    }

    fn list(&mut self, node: &Node, list: &Arc<List>, (topics, walks): (&mut Snapshot, &Cell<usize>), last: &Self, kept: &mut Kept) {
        let key = SharedString::from(&node.key);
        let scope = Scope::new(topics).within(walks);
        let rows = Rows::read(list, scope, self.revision, last.lists.get(&key).map(|rows| (rows, &*last.topics)));
        let chosen = kept.restore(&key, &rows).and_then(|at| rows.row(topics, at)).unwrap_or(&Value::Null);
        if kept.mark(&key, chosen) {
            topics.share(FOCUS, kept.focus.clone());
        }
        self.lists.insert(key, rows);
    }

    pub fn face(&self, key: &str) -> Option<&Face> {
        self.root.as_ref()?.find(key)
    }

    /// Nothing to show, whatever the boxes around it.
    pub fn is_empty(&self) -> bool {
        fn nothing(drawn: &Drawn, lists: &HashMap<SharedString, Rows>) -> bool {
            match &drawn.face {
                Face::Group(_, nodes) | Face::Card { nodes, .. } => nodes.iter().all(|node| nothing(node, lists)),
                Face::List => lists.get(&drawn.key).is_none_or(|rows| rows.ids.is_empty() && rows.list.empty.is_none()),
                Face::Space | Face::Divider(_) => true,
                _ => false,
            }
        }
        self.root.as_ref().is_none_or(|root| nothing(root, &self.lists))
    }
}
