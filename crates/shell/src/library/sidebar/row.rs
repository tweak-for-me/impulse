//! A game's row: its mark, lead and name, with what it says of the game under the name (text) or as dots in its
//! corner; with text and thumbnails, the thumbnail spans both lines in the mark's place. On the rail, its thumbnail
//! alone with the dots in the cell's corner.

use client::library::GameId;
use gpui_kit::{
    AnyElement, App, Context, Div, ElementId, IntoElement, MouseButton, ObjectFit, Pixels, Role as Aria, SharedString, Stateful, Window,
    component::{h_flex, v_flex},
    div, img,
    prelude::*,
    px,
};
use model::Image;
use tweak_ui::{
    Radius, Role, Text, tokens,
    widgets::{
        Press, Side, Tip, WithTip, badge, clipped, control, dot, eyebrow, flush_row, icon, icon_button, list_row, ring, text, tip, tipped,
    },
};

use super::{CELL, Sidebar, badges::Mark, entries::Entry};
use crate::{
    settings::{Badges, Lead},
    ui::{art, assets::Icon, key, text::t},
};

const GROUP: &str = "library-row";

const TALL: f32 = 52.;
const ROW: f32 = 40.;
pub(super) const TITLE: f32 = 26.;
const STAR: f32 = 24.;
/// A row's mark cell and lead: the badges start under the name.
const MARK: f32 = 8.;
const LEAD: f32 = 22.;
/// A thumbnail beside the name and its badges.
const BIG: f32 = 36.;
const DOT: f32 = 5.;
/// The live game's edge.
const EDGE: f32 = 3.;

/// What a row shows of its game.
struct Face<'a> {
    game: &'a GameId,
    away: Option<&'a model::Ref>,
    name: SharedString,
    /// Its accessible name: the name and its marks' words.
    label: SharedString,
    thumbnail: Option<&'a Image>,
    /// No trainer, or not installed.
    faint: bool,
    marks: &'a [Mark],
}

impl Sidebar {
    pub(super) fn row_height(&self, rail: bool) -> Pixels {
        px(if rail {
            CELL
        } else if self.look == Badges::Text {
            TALL
        } else {
            ROW
        })
    }

    fn face<'a>(&'a self, entry: &'a Entry) -> (ElementId, Face<'a>) {
        match entry {
            Entry::Game(listed) => {
                let game = &listed.game;
                let face = Face {
                    game: &game.id,
                    away: None,
                    name: SharedString::from(&game.name),
                    label: listed.label.clone(),
                    thumbnail: game.thumbnail.as_ref(),
                    faint: listed.faint,
                    marks: &listed.marks,
                };
                (("game", listed.key).into(), face)
            }
            Entry::Away(at) => {
                let away = &self.away[*at];
                let face = Face {
                    game: &away.id,
                    away: Some(&away.record),
                    name: away.name.clone(),
                    label: away.label.clone(),
                    thumbnail: away.thumbnail.as_ref(),
                    faint: true,
                    marks: &self.not_installed,
                };
                (("away", gpui_kit::hash(&away.id)).into(), face)
            }
        }
    }

    pub(super) fn row(
        &self,
        entry: &Entry,
        number: usize,
        rail: bool,
        height: Pixels,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (id, face) = self.face(entry);
        let tk = tokens(cx);
        let (game, away) = (face.game.clone(), face.away.cloned());
        let current = Some(face.game) == self.library.read(cx).open_id();
        let open = cx.listener(move |sidebar, _, _, cx| {
            sidebar.library.update(cx, |library, cx| match &away {
                Some(record) => library.browse(record.clone(), Some(game.clone()), cx),
                None => library.open(game.clone(), cx),
            })
        });
        let row = if rail { list_row(id.clone(), current, cx) } else { flush_row(id.clone(), current, cx) };
        let row = row
            .relative()
            .flex_none()
            .when(!current && self.row_menu.targets(face.game), |row| row.bg(tk.color.hover))
            // Washed as a mod that is on. The edge tells it from the open one, washed so too in some looks.
            .when(self.is_live(&face), |row| {
                let edge = div().absolute().left_0().top_0().bottom_0().w(px(EDGE)).bg(tk.color.accent.base);
                row.bg(tk.color.accent.soft).child(edge)
            })
            .on_mouse_down(MouseButton::Right, Self::on_right(face.game, face.faint && face.away.is_none(), cx));
        if rail {
            let dots = (self.look != Badges::Hidden).then(|| dots(face.marks, cx)).flatten();
            let cell = row
                .size(px(CELL))
                .justify_center()
                .child(thumb(face.thumbnail, face.faint, 28., cx))
                .children(dots.map(|dots| dots.top(px(3.)).right(px(3.))));
            let cell = control(cell, Aria::Button, face.label.clone(), cx).on_press(open).tip(tip(face.label).side(Side::Right));
            return h_flex().w_full().h(height).justify_center().child(cell).into_any_element();
        }
        // Hover styles run after layout. The room for the star must disappear with the row, even without a leave event.
        let hot = window.use_keyed_state(id, cx, |_, _| false);
        let tk = tokens(cx);
        let line = self.line(number, &face, current, cx).when(*hot.read(cx), |line| line.pr(px(STAR) + tk.u(3.)));
        let game = control(line, Aria::Button, face.label, cx).on_press(open);
        let star = div().absolute().top_0().bottom_0().right(tk.u(1.5)).flex().items_center().child(self.star(face.game, cx));
        row.group(GROUP).w_full().h(height).on_hover(move |over, _, cx| hot.write(cx, *over)).child(game).child(star).into_any_element()
    }

    fn is_live(&self, face: &Face) -> bool {
        self.marks.live.as_ref() == Some(face.game)
    }

    fn star(&self, game: &GameId, cx: &App) -> impl IntoElement + use<> {
        let tk = tokens(cx);
        let (label, glyph, ink) = if self.marks.favorites.contains_key(game) {
            (key::PAGE_UNSTAR, Icon::StarFill, tk.color.accent.ink)
        } else {
            (key::PAGE_STAR, Icon::Star, tk.color.text_3)
        };
        let (name, game, toggle) = (t(cx, label), game.clone(), self.row_menu.favorite());
        icon_button("star", name.clone(), icon(glyph.path(), 14., ink), STAR, cx)
            .opacity(0.)
            .group_hover(GROUP, |style| style.opacity(1.))
            .focus(|style| style.opacity(1.))
            .on_press(move |_, _, cx| toggle(&game, cx))
            .tip(tip(name).side(Side::Right))
    }

    fn line(&self, number: usize, face: &Face, current: bool, cx: &Context<Self>) -> Stateful<Div> {
        let tk = tokens(cx);
        let name_color = match (current || self.is_live(face), face.faint) {
            (true, _) => tk.color.accent.ink,
            (false, true) => tk.color.text_4,
            (false, false) => tk.color.text_2,
        };
        let name = clipped("game-name", tk.character.compact_name, face.name.clone()).flex_1().min_w_0().text_color(name_color);
        let text_marks = self.look == Badges::Text;
        let words = (text_marks && !face.marks.is_empty()).then(|| words(face.marks));
        let lead = self.settings.read(cx).prefs().lead;
        let body = if text_marks && lead == Lead::Thumbnail {
            let lead = with_label(thumb(face.thumbnail, face.faint, BIG, cx), face);
            h_flex().gap(tk.u(2.5)).child(lead).child(v_flex().flex_1().min_w_0().gap(px(3.)).child(name).children(words))
        } else {
            let lead = match lead {
                Lead::Number => text(Text::Meta, format!("{number:02}"), cx).w(px(LEAD)).flex_none().text_color(if current {
                    tk.color.accent.ink
                } else {
                    tk.color.text_4
                }),
                Lead::Thumbnail => thumb(face.thumbnail, face.faint, LEAD, cx),
            };
            let mark =
                div().w(px(MARK)).flex_none().when(current, |cell| cell.child(div().size(px(6.)).flex_none().bg(tk.color.accent.base)));
            let line = h_flex().gap(tk.u(2.5)).min_w_0().child(mark).child(with_label(lead, face)).child(name);
            v_flex().gap(px(3.)).child(line).children(words.map(|words| words.pl(px(MARK + LEAD) + tk.u(5.))))
        };
        let row = h_flex()
            .id("open")
            .relative()
            .h_full()
            .flex_1()
            .min_w_0()
            .pl(tk.u(4.))
            .pr(tk.u(1.5))
            .gap(tk.u(2.))
            .child(body.flex_1().min_w_0());
        match self.look {
            Badges::Dots if face.away.is_some() => {
                row.child(text(Text::Tag, self.not_installed[0].word.clone(), cx).flex_none().text_color(tk.color.text_4))
            }
            Badges::Dots => row
                .children(dots(face.marks, cx).map(|dots| tipped("marks", dots.top_0().right_0().px(px(6.)).pt(px(5.)), label_tip(face)))),
            _ => row,
        }
    }
}

fn label_tip(face: &Face) -> Tip {
    tip(face.label.clone()).side(Side::Right)
}

/// `lead` says on hover what its row does not: the words of its marks.
fn with_label(lead: Div, face: &Face) -> AnyElement {
    if face.label == face.name { lead.into_any_element() } else { tipped("lead", lead, label_tip(face)).into_any_element() }
}

fn words(marks: &[Mark]) -> Div {
    let words = marks.iter().map(|mark| {
        let word = badge(mark.word.clone(), mark.role).small();
        if mark.framed { word.outline(None) } else { word }
    });
    h_flex().gap(px(4.)).min_w_0().overflow_hidden().children(words)
}

/// A dot per mark, a ring for a framed one, in a box the caller places; none without marks. A framed neutral one
/// (no trainer) has none: the faint name says it.
fn dots(marks: &[Mark], cx: &App) -> Option<Div> {
    let tk = tokens(cx);
    let ink = |role: Role| if role == Role::Accent { tk.color.accent.base } else { tk.color.tone(role).ink };
    let mut marks = marks.iter().filter(|mark| !(mark.framed && mark.role == Role::Neutral)).peekable();
    marks.peek()?;
    let dots = marks.map(|mark| if mark.framed { ring(ink(mark.role), DOT, cx) } else { dot(ink(mark.role), DOT, cx) });
    Some(h_flex().absolute().gap(px(3.)).children(dots))
}

/// A game's art, `side` px square: the image rounds its own corners, as a parent's clip is square.
fn thumb(image: Option<&Image>, faint: bool, side: f32, cx: &App) -> Div {
    let tk = tokens(cx);
    let radius = tk.radius(Radius::Sm);
    div().size(px(side)).flex_none().rounded(radius).bg(tk.color.hover).when_some(image, |lead, image| {
        // The global cache would keep every thumbnail ever scrolled past.
        lead.image_cache(gpui_kit::retain_all("thumbnail"))
            .child(img(art::source(image.clone())).size_full().rounded(radius).object_fit(ObjectFit::Cover).grayscale(faint))
    })
}

pub(super) fn section_title(title: SharedString, count: usize, height: Pixels, cx: &App) -> impl IntoElement {
    let tk = tokens(cx);
    h_flex()
        .w_full()
        .h(height)
        .flex_none()
        .px(tk.u(4.))
        .gap(tk.u(1.75))
        .child(eyebrow(title, cx))
        .child(text(Text::Eyebrow, format!("{count:02}"), cx).text_color(tk.color.text_4))
}
