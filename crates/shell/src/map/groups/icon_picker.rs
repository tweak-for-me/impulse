//! An icon to wear: Default, the map's groups' icons found by a search, My icons and UPLOAD…. It acts on what its
//! owner aims it at as it opens (`Target`) through the owner's `choose`.

use std::rc::Rc;

use client::map::state::{Face, IconRef, Link};
use gpui_kit::{
    AnyElement, App, Context, Div, Entity, IntoElement, PathPromptOptions, Render, SharedString, Stateful, Subscription, Toggled, Window,
    component::{
        h_flex,
        input::{InputEvent, InputState},
        v_flex,
    },
    div,
    prelude::*,
    px,
};
use tweak_ui::{
    Role, tokens,
    widgets::{Popover, PopoverHandle, Press, Size, Tipped, Variant, WithTip, button, eyebrow, pressable, text_field, tip, toggle},
};

use crate::{
    map::{
        board::{Board, Target},
        markers::{Images, legible},
    },
    ui::{
        input::input,
        key,
        select::{self, Picker, select_face},
        text::t,
    },
};

const WIDTH: f32 = 284.;
const TILE: f32 = 32.;
const GLYPH: f32 = 18.;

type Aim = Box<dyn Fn(&Board) -> Option<Target>>;
type Choose = Rc<dyn Fn(&Target, Option<IconRef>, &mut App)>;
type Shown = Box<dyn Fn(&Target, &App) -> Option<IconRef>>;

pub struct IconPicker {
    board: Entity<Board>,
    query: Entity<InputState>,
    /// What a pick is for, taken as it opens; `choose` puts the pick where its owner keeps it, `shown` reads it back.
    aim: Aim,
    choose: Choose,
    shown: Shown,
    // Kept through the popover's exit, which still draws them: dropped as it opens again, or with the picker.
    images: Images,
    // While open: the pin it acts on, and the handle to close it.
    target: Option<Target>,
    handle: Option<PopoverHandle>,
    // Counts the picks: an upload that finds a later one leaves it be.
    picks: u64,
    _typed: Subscription,
}

impl IconPicker {
    pub fn new(
        board: Entity<Board>,
        aim: impl Fn(&Board) -> Option<Target> + 'static,
        choose: impl Fn(&Target, Option<IconRef>, &mut App) + 'static,
        shown: impl Fn(&Target, &App) -> Option<IconRef> + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let (query, relabel) = input(key::MAP_ICON_SEARCH, window, cx);
        let typed = cx.subscribe(&query, |_, _, _: &InputEvent, cx| cx.notify());
        cx.on_release_in(window, |picker: &mut Self, window, _| drop_images(&mut picker.images, window)).detach();
        let (aim, choose, shown, images) = (Box::new(aim), Rc::new(choose), Box::new(shown), Images::default());
        let typed = Subscription::join(typed, relabel);
        Self { board, query, aim, choose, shown, images, target: None, handle: None, picks: 0, _typed: typed }
    }

    /// The icon select, `shown` on its face, and the picker it opens, for the pin whose card is open.
    pub fn popover(picker: &Entity<Self>, shown: impl IntoElement, cx: &App) -> Popover {
        select::picker(picker, t(cx, key::MAP_ICON_PICK), select_face("map-icon", shown, cx))
    }

    /// Closes the popover: the card it was for is gone or shows another pin.
    pub fn dismiss(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(handle) = self.handle.take() {
            handle.close(window, cx);
        }
        self.target = None;
    }

    fn pick(&mut self, icon: Option<IconRef>, window: &mut Window, cx: &mut Context<Self>) {
        self.picks += 1;
        if let Some(target) = self.target.clone() {
            (self.choose)(&target, icon, cx);
        }
        self.dismiss(window, cx);
    }

    /// The popover gives way to the file prompt; the icon, once kept, goes to the pin asked for.
    fn upload(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(target) = self.target.clone() else { return };
        self.dismiss(window, cx);
        self.picks += 1;
        let (picks, board) = (self.picks, self.board.downgrade());
        let prompt = Some(t(cx, key::MAP_ICON_UPLOAD));
        let picked = cx.prompt_for_paths(PathPromptOptions { files: true, directories: false, multiple: false, prompt, filter: None });
        cx.spawn(async move |picker, cx| {
            let Ok(Ok(Some(mut files))) = picked.await else { return };
            let Some(file) = files.pop() else { return };
            let Ok(kept) = board.update(cx, |board, cx| board.import_icon(target.clone(), file, cx)) else { return };
            let Some(icon) = kept.await else { return };
            _ = picker.update(cx, |picker, cx| {
                if picker.picks == picks {
                    (picker.choose)(&target, Some(icon), cx);
                }
            });
        })
        .detach();
    }

    /// `pick`, ringed while it is `current`, named by its tip.
    fn tile(
        &self,
        id: (&'static str, usize),
        name: SharedString,
        image: AnyElement,
        pick: IconRef,
        current: Option<&IconRef>,
        cx: &Context<Self>,
    ) -> Tipped<Stateful<Div>> {
        let picked = current == Some(&pick);
        let (variant, role) = if picked { (Variant::Soft, Role::Accent) } else { (Variant::Ghost, Role::Neutral) };
        pressable(id, name.clone(), variant, role, Size::Sm, cx)
            .w(px(TILE))
            .px_0()
            .aria_toggled(if picked { Toggled::True } else { Toggled::False })
            .child(image)
            .on_press(cx.listener(move |picker, _, window, cx| picker.pick(Some(pick.clone()), window, cx)))
            .tip(tip(name))
    }
}

/// What `icon` is called: Default, the built-in group's name, or My icon.
pub fn named(board: &Board, icon: Option<&IconRef>, cx: &App) -> SharedString {
    let layers = &board.layers;
    match icon {
        Some(IconRef::Group(id)) => {
            layers.at(&Link::Map(id.clone())).map_or_else(|| t(cx, key::MAP_ICON_DEFAULT), |at| layers.group(at).name.clone().into())
        }
        Some(IconRef::Own(_)) => t(cx, key::MAP_MY_ICON),
        None => t(cx, key::MAP_ICON_DEFAULT),
    }
}

pub fn drop_images(images: &mut Images, window: &mut Window) {
    for image in images.clear() {
        let _ = window.drop_image(image);
    }
}

impl Picker for IconPicker {
    fn keep(&mut self, handle: PopoverHandle) {
        self.handle = Some(handle);
    }

    fn opened(&mut self, open: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.target = open.then(|| (self.aim)(self.board.read(cx))).flatten();
        if open {
            self.query.update(cx, |query, cx| query.set_value("", window, cx));
            drop_images(&mut self.images, window);
        } else {
            self.handle = None;
        }
    }
}

impl Render for IconPicker {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tk = tokens(cx);
        let board = self.board.read(cx);
        let current = self.target.as_ref().and_then(|target| (self.shown)(target, cx));
        let query = self.query.read(cx).value().to_lowercase();
        let found = |name: &str| name.to_lowercase().contains(&query);
        let mut built_in = Vec::new();
        for category in board.layers.categories.iter().filter(|category| matches!(category.id, Link::Map(_))) {
            for group in category.groups.iter().filter(|group| found(&group.name) || found(&category.name)) {
                let (Some(face), Link::Map(id)) = (&group.face, &group.id) else { continue };
                let image = self.images.glyph(board.icon(Some(face), cx), legible(group.color, cx), GLYPH, window, cx);
                let (slot, pick) = (("map-icon-built-in", built_in.len()), IconRef::Group(id.clone()));
                built_in.push(self.tile(slot, group.name.clone().into(), image, pick, current.as_ref(), cx));
            }
        }
        let mine: Vec<_> = (board.saved.my_icons().enumerate())
            .map(|(slot, icon)| {
                let face = Face::Mine(icon.media.clone());
                let image = self.images.glyph(board.icon(Some(&face), cx), tk.color.text_2, GLYPH, window, cx);
                let pick = IconRef::Own(icon.id.clone());
                self.tile(("map-icon-mine", slot), t(cx, key::MAP_MY_ICON), image, pick, current.as_ref(), cx)
            })
            .collect();
        let default = toggle("map-icon-default", t(cx, key::MAP_ICON_DEFAULT), current.is_none(), Size::Sm, cx)
            .on_press(cx.listener(|picker, _, window, cx| picker.pick(None, window, cx)));
        let upload = button("map-icon-upload", t(cx, key::MAP_ICON_UPLOAD), Variant::Ghost, Role::Neutral, Size::Sm, cx)
            .on_press(cx.listener(|picker, _, window, cx| picker.upload(window, cx)));
        let grid = || h_flex().flex_wrap().gap(tk.u(1.));
        let section = |caption, cx: &App| eyebrow(t(cx, caption), cx).pt(tk.u(1.5));
        v_flex()
            .w(px(WIDTH))
            .p(tk.u(1.5))
            .gap(tk.u(1.5))
            .child(text_field(&self.query, t(cx, key::MAP_ICON_SEARCH)).dense())
            .child(h_flex().child(default))
            .when(!built_in.is_empty(), |list| {
                list.child(section(key::MAP_BUILT_IN, cx))
                    .child(div().id("map-icons-built-in").max_h(px(200.)).overflow_y_scroll().child(grid().children(built_in)))
            })
            .child(section(key::MAP_MY_ICONS, cx))
            .child(grid().children(mine).child(upload))
    }
}
