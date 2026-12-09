//! VIEW's list: the built-in views with their counts, the user's with what each keeps, RENAME and DELETE under the one
//! on, each pack's on under its name, and SAVE CURRENT AS VIEW….

use client::map::state::{Builtin, CurrentView, SavedView};
use gpui_kit::{
    App, Context, Div, ElementId, Entity, FocusHandle, IntoElement, Render, SharedString, Stateful, Window,
    component::{h_flex, v_flex},
    div,
    prelude::*,
    px,
};
use tweak_ui::{
    Role, Text, tokens,
    widgets::{ListBox, Popover, PopoverHandle, Press, Size, Variant, button, clipped, eyebrow, list_option, rule},
};

use super::{builtin, editor::ViewEditor, found, groups};
use crate::{
    Load,
    map::board::Board,
    ui::{
        key,
        menu::menu_add,
        select::{self, Picker, select_face},
        text::t,
    },
};

pub struct ViewPicker {
    board: Entity<Board>,
    // Where a dialog gives the focus back: the popover's controls are gone by then.
    back: FocusHandle,
    handle: Option<PopoverHandle>,
    editor: Option<Entity<ViewEditor>>,
    // Just opened: its current row takes the focus, for the arrows.
    entering: bool,
}

#[derive(Clone, Copy)]
enum Pick {
    Builtin(Builtin),
    Own(usize),
    /// The pack at its place in `packs`, and its view.
    Pack(usize, usize),
}

impl ViewPicker {
    pub fn new(board: Entity<Board>, back: FocusHandle) -> Self {
        Self { board, back, handle: None, editor: None, entering: false }
    }

    /// VIEW's select, `shown` on its face.
    pub fn popover(picker: &Entity<Self>, shown: SharedString, cx: &App) -> Popover {
        select::picker(picker, t(cx, key::MAP_VIEW), select_face("map-view", shown, cx))
    }

    /// Closes the list; the sidebar's hiding does too.
    pub fn close(&mut self, window: &mut Window, cx: &mut App) {
        if let Some(handle) = self.handle.take() {
            handle.close(window, cx);
        }
    }

    fn pick(&mut self, pick: Pick, window: &mut Window, cx: &mut Context<Self>) {
        self.board.update(cx, |board, cx| {
            board.views(
                |saved, layers| match pick {
                    Pick::Builtin(view) => saved.view_mut().apply(view, layers),
                    Pick::Own(at) => saved.apply_view(at),
                    Pick::Pack(pack, at) => saved.apply_pack_view(pack, at),
                },
                cx,
            )
        });
        self.close(window, cx);
    }

    /// SAVE VIEW, the popover giving way to the dialog.
    pub fn save_as(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.edit(None, window, cx);
    }

    /// SAVE VIEW, or RENAME VIEW for the view `rename`.
    fn edit(&mut self, rename: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        self.close(window, cx);
        window.focus(&self.back, cx);
        let board = self.board.clone();
        let editor = cx.new(|cx| ViewEditor::new(board, rename, window, cx));
        editor.update(cx, |editor, cx| editor.open(window, cx));
        self.editor = Some(editor);
    }

    /// A view to pick: its name, and under it what it keeps.
    fn option(
        &self,
        id: ElementId,
        name: SharedString,
        about: Option<SharedString>,
        here: bool,
        pick: Pick,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let tk = tokens(cx);
        let words = v_flex()
            .flex_1()
            .min_w_0()
            .child(clipped((id.clone(), "name"), Text::Name, name.clone()))
            .children(about.map(|about| clipped((id.clone(), "about"), Text::Hint, about).text_color(tk.color.text_3)));
        list_option(id, name, here, cx)
            .min_h(px(30.))
            .py(tk.u(1.))
            .px(tk.u(2.5))
            .child(words)
            .on_activate(cx.listener(move |picker, _, window, cx| picker.pick(pick, window, cx)))
    }

    fn action(&self, id: &'static str, name: SharedString, cx: &Context<Self>) -> Stateful<Div> {
        button(id, name, Variant::Ghost, Role::Neutral, Size::Sm, cx)
    }
}

impl Picker for ViewPicker {
    fn keep(&mut self, handle: PopoverHandle) {
        self.handle = Some(handle);
    }

    /// Opened, its current row takes the focus; closed, the handle kept would keep the pop.
    fn opened(&mut self, open: bool, _: &mut Window, _: &mut Context<Self>) {
        match open {
            true => self.entering = true,
            false => self.handle = None,
        }
    }
}

impl Render for ViewPicker {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (tk, entering) = (tokens(cx), std::mem::take(&mut self.entering));
        let board = self.board.read(cx);
        let Load::Ready(map) = &board.map else { return div() };
        let (current, tally, saved) = (board.saved.current(map, &board.layers, board.teleports(map)), board.tally(), &board.saved);
        let views = saved.views();
        // The packs on with views, at their places in `packs`.
        let packs: Vec<_> =
            saved.packs().iter().enumerate().filter(|(_, pack)| saved.pack_on(&pack.about.id) && !pack.views().is_empty()).collect();
        let picked = match current {
            CurrentView::Builtin(view) => Builtin::ALL.iter().position(|each| *each == view),
            CurrentView::Own { at, .. } => Some(Builtin::ALL.len() + at),
            CurrentView::Pack { pack, at, .. } => {
                let before: usize = packs.iter().take_while(|(index, _)| *index != pack).map(|(_, pack)| pack.views().len()).sum();
                Some(Builtin::ALL.len() + views.len() + before + at)
            }
            CurrentView::Custom => None,
        };
        let section = |name, cx: &App| eyebrow(name, cx).px(tk.u(2.5)).pt(tk.u(2.)).pb(tk.u(1.)).into_any_element();
        let options = v_flex().id("map-view-options").max_h(px(360.)).overflow_y_scroll();
        let mut list = ListBox::new(options, t(cx, key::MAP_VIEW), picked).in_pop(entering).child(section(t(cx, key::MAP_BUILT_IN), cx));
        for (slot, view) in Builtin::ALL.into_iter().enumerate() {
            let here = current == CurrentView::Builtin(view);
            list =
                list.rows([self.option(("map-view-builtin", slot).into(), builtin(view, tally, cx), None, here, Pick::Builtin(view), cx)]);
        }
        if !views.is_empty() {
            list = list.child(section(t(cx, key::MAP_MY_VIEWS), cx));
        }
        let about = |view: &SavedView| Some(format!("{} · {}", groups(&view.filters, &board.layers, cx), found(&view.filters, cx)).into());
        for (at, view) in views.iter().enumerate() {
            let here = picked == Some(Builtin::ALL.len() + at);
            list = list.rows([self.option(("map-view-own", at).into(), view.name.clone().into(), about(view), here, Pick::Own(at), cx)]);
            if here {
                let rename = self.action("map-view-rename", t(cx, key::MAP_VIEW_RENAME), cx).on_press({
                    let id = view.id.clone();
                    cx.listener(move |picker, _, window, cx| picker.edit(Some(id.clone()), window, cx))
                });
                let delete =
                    self.action("map-view-delete", t(cx, key::MAP_VIEW_DELETE), cx).on_press(cx.listener(|picker, _, window, cx| {
                        picker.board.update(cx, |board, cx| board.views(|saved, _| saved.delete_view(), cx));
                        picker.close(window, cx);
                    }));
                list = list.child(h_flex().px(tk.u(1.5)).gap(tk.u(1.)).child(rename).child(delete));
            }
        }
        for (index, pack) in packs {
            list = list.child(section(pack.about.name.clone().into(), cx));
            for (at, view) in pack.views().iter().enumerate() {
                let here = matches!(current, CurrentView::Pack { pack, at: on, .. } if pack == index && on == at);
                // Its id is its pack's key: unique across the packs.
                let id = SharedString::from(view.id.clone()).into();
                list = list.rows([self.option(id, view.name.clone().into(), about(view), here, Pick::Pack(index, at), cx)]);
            }
        }
        let save = menu_add("map-view-save", t(cx, key::MAP_VIEW_SAVE_CURRENT), cx)
            .on_press(cx.listener(|picker, _, window, cx| picker.save_as(window, cx)));
        v_flex().child(list).child(rule(cx).my(tk.u(1.))).child(save)
    }
}
