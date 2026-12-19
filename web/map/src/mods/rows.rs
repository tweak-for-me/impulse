use gpui::{
    Context, ElementId, Entity, SharedString, Subscription, Window,
    component::{
        h_flex,
        input::{InputEvent, InputState},
        v_flex,
    },
    prelude::*,
    px,
};
use tweak_ui::{
    Role, tokens,
    widgets::{Press, Row, Size, Slider, Variant, button, name, number_input, readout, segmented, switch},
};

use super::Mods;
use crate::sheet::{Kind, Line};

impl Line {
    pub(super) fn key(self) -> ElementId {
        match self {
            Line::Section(id) => ("section", id).into(),
            Line::Group(id) => ("group", id).into(),
            Line::Item(id) => ("item", id).into(),
        }
    }
}

struct Editor {
    input: Entity<InputState>,
    _typed: Subscription,
}

impl Mods {
    fn editor(&mut self, id: usize, window: &mut Window, cx: &mut Context<Self>) -> Entity<InputState> {
        let owner = cx.weak_entity();
        let edition = self.session.edition;
        let state = window.use_keyed_state(("editor", id), cx, |window, cx| {
            self.editors += 1;
            let initial = self.session.drafts.get(&id).cloned().unwrap_or_else(|| self.session.values[id].to_string());
            let input = cx.new(|cx| InputState::new(window, cx).step(1.).min(0.).max(9999.).default_value(initial));
            let typed = cx.subscribe(&input, move |_, input, event, cx| {
                if matches!(event, InputEvent::Change) {
                    let _ = owner.update(cx, |view, cx| {
                        if view.session.edition == edition {
                            view.session.drafts.insert(id, input.read(cx).value().to_string());
                        }
                    });
                }
            });
            Editor { input, _typed: typed }
        });
        state.read(cx).input.clone()
    }

    pub(super) fn row(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) -> Row {
        self.builds += 1;
        self.mounted += 1;
        self.peak = self.peak.max(self.mounted);
        let line = self.outline.lines[index];
        let gap = tokens(cx).u(2.);
        let Line::Item(id) = line else {
            let (prefix, n, role, inset) = match line {
                Line::Section(n) => ("A", n, Role::Accent, gap),
                Line::Group(n) => ("B", n, Role::Neutral, gap * 2.),
                Line::Item(_) => unreachable!(),
            };
            let labels =
                self.headings.entry(line).or_insert_with(|| ["−", "+"].map(|sign| format!("{sign}   {prefix}-{:02}", n + 1).into()));
            let label = labels[usize::from(self.folded.contains(&line))].clone();
            return h_flex()
                .p(gap)
                .pl(inset)
                .child(button("fold", label, Variant::Soft, role, Size::Md, cx).w_full().justify_start().on_press(cx.listener(
                    move |view, _, _, cx| {
                        if !view.folded.remove(&line) {
                            view.folded.insert(line);
                        }
                        view.rebuild(cx);
                    },
                )))
                .into();
        };
        let kind = self.items[id].kind;
        let label = SharedString::from(self.items[id].name.clone());
        let value = self.pending.get(&id).map_or(self.session.values[id], |p| p.value);
        let online = self.session.online;
        let title = name(label.clone(), cx).min_w_0();
        let row = h_flex().justify_between().gap(gap).min_h(px(60.)).px(gap * 2.).py(gap);
        match kind {
            Kind::Toggle => row
                .child(title)
                .child(
                    switch("toggle", label, value != 0, cx)
                        .disabled(!online)
                        .on_press(cx.listener(move |view, _, _, cx| view.send(id, u32::from(value == 0), cx))),
                )
                .into(),
            Kind::Press => row
                .child(title)
                .child(
                    button("press", env!("panel-control-press"), Variant::Outline, Role::Accent, Size::Md, cx)
                        .on_press_unless(!online, cx.listener(move |view, _, _, cx| view.send(id, value + 1, cx))),
                )
                .into(),
            Kind::Number => {
                let input = self.editor(id, window, cx);
                v_flex()
                    .gap(gap)
                    .px(gap * 2.)
                    .py(gap)
                    .child(title)
                    .child(h_flex().gap(gap).child(number_input(&input, label).flex_1()).child(
                        button("apply", env!("panel-control-apply"), Variant::Solid, Role::Accent, Size::Md, cx).on_press_unless(
                            !online,
                            cx.listener(move |view, _, _, cx| {
                                if let Ok(n @ 0..=9999) = input.read(cx).value().parse() {
                                    view.send(id, n, cx);
                                }
                            }),
                        ),
                    ))
                    .into()
            }
            Kind::Slider => v_flex()
                .px(gap * 2.)
                .py(gap)
                .gap(gap)
                .child(title)
                .child(
                    Slider::new(
                        "slider",
                        label,
                        value as f32,
                        (0., 100.),
                        cx.processor(move |view, n: f32, _, cx| view.send(id, n.round() as u32, cx)),
                    )
                    .disabled(!online),
                )
                .into(),
            Kind::Choice if online => row
                .child(title)
                .child(segmented(
                    "pick",
                    label,
                    ["A", "B", "C"],
                    value as usize,
                    cx.processor(move |view, n, _, cx| view.send(id, n as u32, cx)),
                ))
                .into(),
            Kind::Choice => row.child(title).child(name(["A", "B", "C"][value as usize], cx)).into(),
            Kind::Readout => row.child(readout(label, self.signal.clone(), Role::Success, cx)).into(),
        }
    }
}
