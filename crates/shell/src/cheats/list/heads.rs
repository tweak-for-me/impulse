//! Section and nested group headers.

use client::profile::ModLayout;
use gpui_kit::{Context, SharedString, component::h_flex, div, prelude::*, px};
use i18n::Arg;
use tweak_ui::{
    Text, tokens,
    widgets::{Collapsible, clipped, collapsible, text},
};

use crate::{
    cheats::CheatList,
    ui::{key, text::tf},
};

pub(in crate::cheats) struct Counts {
    pub rows: usize,
    pub live: usize,
}

impl CheatList {
    pub(in crate::cheats) fn group(
        &self,
        (id, name): (&str, SharedString),
        level: usize,
        counts: Counts,
        folded: bool,
        why: Option<SharedString>,
        cx: &Context<Self>,
    ) -> Collapsible {
        let tk = tokens(cx);
        let aside = match why {
            Some(why) => Some(text(Text::Meta, why, cx).text_color(tk.color.text_3)),
            None => (counts.live > 0).then(|| {
                text(Text::Meta, tf(cx, key::CHEATS_ON, &[("count", Arg::Num(counts.live as f64))]), cx).text_color(tk.color.accent.ink)
            }),
        };
        let (role, fill) = if level == 0 { (Text::Group, tk.color.neutral.soft) } else { (Text::Name, tk.color.neutral.soft.opacity(0.5)) };
        let header = h_flex()
            .gap(tk.u(2.))
            .min_w_0()
            .child(clipped("branch-name", role, name.clone()).min_w_0().text_color(tk.color.text_1))
            .child(text(Text::Meta, counts.rows.to_string(), cx).text_color(tk.color.text_3))
            .child(div().flex_1())
            .children(aside);
        let (owner, section) = (self.owner(cx), id.to_owned());
        let view = self.shown.as_ref().unwrap().view;
        let head = collapsible(header).flex_none();
        let head = match view.layout {
            ModLayout::List if level == 0 => head.section(),
            ModLayout::List => head.inline(level),
            _ => head.tree(level, px(view.inset()) + view.gutter(cx), px(view.pitch(cx))).bg(fill),
        };
        head.fold(("fold", gpui_kit::hash(&id)), name, !folded, move |_, _, cx| {
            owner.update(cx, |list, cx| list.toggle_fold(&section, cx));
        })
    }
}
