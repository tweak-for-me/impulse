//! The pin card's GROUP: the map's groups, then the user's, found by a search, with the ways to make one. It acts on the
//! pin whose card it opened on (`Target`).

use client::map::state::{Group, Link};
use gpui_kit::{
    AnyElement, App, Context, Div, Entity, IntoElement, Render, SharedString, Stateful, Subscription, Window,
    component::{
        input::{InputEvent, InputState},
        v_flex,
    },
    div,
    prelude::*,
    px, rgb,
};
use i18n::Arg;
use tweak_ui::{
    Role, Text, tokens,
    widgets::{ListBox, Popover, PopoverHandle, Press, badge, clipped, eyebrow, list_option, rule, text, text_field},
};

use super::editor::GroupEditor;
use crate::{
    map::board::{Board, Target},
    ui::{
        input::input,
        key,
        menu::menu_add,
        select::{self, Picker, select_face},
        text::{t, tf},
    },
};

pub struct GroupPicker {
    board: Entity<Board>,
    query: Entity<InputState>,
    // The focus a dialog gives back: the card's, as the popover's own controls are gone by then.
    back: Entity<InputState>,
    // While open: the pin it acts on, and the handle to close it.
    target: Option<Target>,
    handle: Option<PopoverHandle>,
    editor: Option<Entity<GroupEditor>>,
    _typed: Subscription,
}

impl GroupPicker {
    /// `back`: a field of the card, which takes the focus back from a dialog.
    pub fn new(board: Entity<Board>, back: Entity<InputState>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let (query, relabel) = input(key::MAP_GROUP_SEARCH, window, cx);
        let typed = cx.subscribe(&query, |_, _, _: &InputEvent, cx| cx.notify());
        Self { board, query, back, target: None, handle: None, editor: None, _typed: Subscription::join(typed, relabel) }
    }

    /// The group select, `shown` on its face, and the picker it opens, with an empty search, for the pin whose card is open.
    pub fn popover(picker: &Entity<Self>, shown: impl IntoElement, cx: &App) -> Popover {
        select::picker(picker, t(cx, key::MAP_GROUP_PICK), select_face("map-group", shown, cx))
    }

    /// Closes the popover and the dialog: the card they were for is gone or shows another pin.
    pub fn dismiss(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.close(window, cx);
        if let Some(editor) = self.editor.take() {
            editor.update(cx, |editor, cx| editor.close(window, cx));
        }
    }

    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(handle) = self.handle.take() {
            handle.close(window, cx);
        }
        self.target = None;
    }

    fn pick(&mut self, group: Option<Link>, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(target) = self.target.clone() {
            self.board.update(cx, |board, cx| board.regroup(&target, group, cx));
        }
        self.close(window, cx);
    }

    /// NEW GROUP in `category` (`None`: a new one): the popover gives way to the dialog.
    fn make(&mut self, category: Option<Link>, window: &mut Window, cx: &mut Context<Self>) {
        let Some(target) = self.target.clone() else { return };
        self.close(window, cx);
        // Where the dialog gives the focus back.
        self.back.update(cx, |back, cx| back.focus(window, cx));
        let board = self.board.clone();
        let editor = cx.new(|cx| GroupEditor::new(board, target, category, window, cx));
        editor.update(cx, |editor, cx| editor.open(window, cx));
        self.editor = Some(editor);
    }

    /// A group to pick, of its color, marked Mine when it is the user's; `None`, the pins of no group.
    fn option(&self, slot: usize, group: Option<&Group>, picked: bool, cx: &Context<Self>) -> Stateful<Div> {
        let tk = tokens(cx);
        let name: SharedString = group.map_or_else(|| t(cx, key::MAP_GROUP_NONE), |group| group.name.clone().into());
        let (link, color) = (group.map(|group| group.id.clone()), group.map(|group| group.color));
        let tag = group.filter(|group| matches!(group.id, Link::Own(_))).map(|_| badge(t(cx, key::MAP_MINE), Role::Accent, cx));
        list_option(("map-group-option", slot), name.clone(), picked, cx)
            .h(px(30.))
            .px(tk.u(2.5))
            .gap(tk.u(2.5))
            .child(div().size(px(10.)).flex_none().rounded_full().when_some(color, |dot, color| dot.bg(rgb(color))))
            .child(clipped(("map-group-option-name", slot), Text::Name, name).flex_1().min_w_0())
            .children(tag)
            .on_activate(cx.listener(move |picker, _, window, cx| picker.pick(link.clone(), window, cx)))
    }

    fn action(&self, id: &'static str, name: SharedString, category: Option<Link>, cx: &Context<Self>) -> impl IntoElement {
        menu_add(id, name, cx).on_press(cx.listener(move |picker, _, window, cx| picker.make(category.clone(), window, cx)))
    }
}

impl Picker for GroupPicker {
    fn keep(&mut self, handle: PopoverHandle) {
        self.handle = Some(handle);
    }

    fn opened(&mut self, open: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.target = open.then(|| self.board.read(cx).mark_target()).flatten();
        if open {
            self.query.update(cx, |query, cx| query.set_value("", window, cx));
        } else {
            self.handle = None;
        }
    }
}

impl Render for GroupPicker {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tk = tokens(cx);
        let board = self.board.read(cx);
        let layers = board.layers.clone();
        let current = self.target.as_ref().and_then(|target| board.target_pin(target)).and_then(|pin| layers.group_of(pin));
        let query = self.query.read(cx).value().to_lowercase();
        // Rows to pick, and headings between them.
        let mut entries: Vec<Result<Stateful<Div>, AnyElement>> = vec![Ok(self.option(0, None, current.is_none(), cx))];
        let (mut slot, mut picked, mut mine) = (1, current.is_none().then_some(0), false);
        // A pack's groups stay the pack's.
        for (index, category) in layers.categories.iter().enumerate().filter(|(_, category)| category.id.pack().is_none()) {
            let named = category.name.to_lowercase().contains(&query);
            let offered = |at: &usize| category.groups[*at].id.pack().is_none();
            let found: Vec<usize> = (0..category.groups.len())
                .filter(offered)
                .filter(|&at| named || category.groups[at].name.to_lowercase().contains(&query))
                .collect();
            if found.is_empty() {
                continue;
            }
            // BUILT IN over the map's categories, MY MAP over the user's.
            let own = matches!(category.id, Link::Own(_));
            if slot == 1 || own && !mine {
                mine |= own;
                let section = t(cx, if own { key::MAP_MY_MAP } else { key::MAP_BUILT_IN });
                entries.push(Err(eyebrow(section, cx).px(tk.u(2.5)).pt(tk.u(2.)).into_any_element()));
            }
            let heading = text(Text::Meta, category.name.clone(), cx).px(tk.u(2.5)).pt(tk.u(1.5)).text_color(tk.color.text_3);
            entries.push(Err(heading.into_any_element()));
            for at in found {
                let here = current == Some((index, at));
                picked = picked.or(here.then_some(slot));
                entries.push(Ok(self.option(slot, Some(&category.groups[at]), here, cx)));
                slot += 1;
            }
        }
        let options = v_flex().id("map-group-options").max_h(px(320.)).overflow_y_scroll();
        let list = entries.into_iter().fold(ListBox::new(options, t(cx, key::MAP_GROUP_PICK), picked), |list, entry| match entry {
            Ok(row) => list.rows([row]),
            Err(heading) => list.child(heading),
        });
        // In the picked group's category, else the first that takes one.
        let takes = |index: &usize| layers.categories[*index].takes_groups();
        let home = current.map(|at| at.0).filter(takes).or_else(|| (0..layers.categories.len()).find(takes));
        let new_group = home.map(|index| {
            let category = &layers.categories[index];
            let named = tf(cx, key::MAP_GROUP_NEW_IN, &[("category", Arg::Str(&category.name))]);
            self.action("map-group-new", named, Some(category.id.clone()), cx)
        });
        v_flex()
            .child(div().p(tk.u(1.)).child(text_field(&self.query, t(cx, key::MAP_GROUP_SEARCH)).dense()))
            .child(list)
            .child(rule(cx).my(tk.u(1.)))
            .children(new_group)
            .child(self.action("map-category-new", t(cx, key::MAP_CATEGORY_NEW), None, cx))
    }
}
