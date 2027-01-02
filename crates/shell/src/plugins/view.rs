use std::{collections::HashMap, rc::Rc};

use client::plugins::UpdateStep;
use gpui_kit::{
    App, Context, Div, Entity, IntoElement, Render, ScrollHandle, SharedString, Task, Window,
    component::{h_flex, v_flex},
    prelude::*,
};
use i18n::Arg;
use model::{Installed, SourceId, market::Kind};
use tweak_ui::{
    Role, Text, tokens,
    widgets::{
        DialogHandle, MeasuredRows, Press, Row, Size, Variant, WithTip, button, button_with_icon, callout, card, clipped, empty, hint,
        icon, icon_button, picture, pressable, rows, switch_pair, tabs, text, tip,
    },
};

use super::{Plugins, Request, navigation::Changed};
use crate::{
    settings::Setting,
    ui::{
        assets::Icon,
        key::*,
        redraw_on,
        text::{sized, t, tf, why},
    },
};

#[derive(Default)]
pub(super) enum Section {
    #[default]
    Installed,
    Places,
    Repositories,
    Authors,
    Plugin(SourceId, Option<String>),
}

pub struct PluginsView {
    pub(super) plugins: Entity<Plugins>,
    pub(super) section: Section,
    pub(super) scroll: ScrollHandle,
    pub(super) updates: HashMap<SourceId, UpdateStep>,
    pub(super) updating: Option<Task<()>>,
    pub(super) dialog: Option<DialogHandle>,
    pub(super) draft: super::authors::DraftView,
    pub(super) changed: Vec<String>,
    pub(super) tabs: Rc<[usize]>,
    pub(super) direct: Rc<[usize]>,
    /// The main action of the card after an install.
    pub(super) next: gpui_kit::FocusHandle,
    spotted: Option<tweak_ui::widgets::Spotted>,
}

pub(super) fn numbered(name: &str, count: usize, cx: &App) -> SharedString {
    tf(cx, PLUGINS_NUMBERED, &[("name", Arg::Str(name)), ("count", Arg::Num(count as f64))])
}

impl PluginsView {
    pub fn listed() -> Vec<Setting> {
        Vec::new()
    }
    pub fn new(plugins: Entity<Plugins>, scroll: ScrollHandle, window: &mut Window, cx: &mut Context<Self>) -> Self {
        redraw_on(&[&plugins], cx);
        cx.subscribe_in(&plugins, window, |v, _, request: &Request, window, cx| {
            if matches!(request, Request::Repositories) {
                v.show(Section::Repositories, cx);
            }
            if matches!(request, Request::Places) {
                v.show(Section::Places, cx);
            }
            if matches!(request, Request::Installed) {
                v.show(Section::Installed, cx);
            }
            if let Request::Present(id, part) = request {
                v.show(Section::Plugin(id.clone(), part.clone()), cx);
                if part.is_some() {
                    v.spotted = Some(tweak_ui::widgets::spot(super::opened::TARGET, window, cx));
                }
            }
        })
        .detach();
        cx.subscribe(&plugins, |v, owner, install: &super::approval::Install, cx| {
            let id = &install.id;
            v.updates.remove(id);
            if let Some(from) = &install.from
                && let Some(p) = owner.read(cx).installed(id)
                && model::market::later(&p.version, from).is_gt()
            {
                v.updates.insert(id.clone(), UpdateStep::Updated { from: from.clone(), to: p.version.clone() });
            }
            cx.notify();
        })
        .detach();
        cx.subscribe(&plugins, |v, _, _: &super::navigation::DraftChanged, cx| v.read_draft(cx)).detach();
        cx.subscribe(&plugins, |v, plugins, _: &Changed, cx| {
            let now = plugins.read(cx);
            v.project(&now.overview);
            if let Section::Plugin(id, _) = &v.section {
                match now.installed(id) {
                    None => v.show(Section::Installed, cx),
                    Some(p) if p.failure.is_none() => v.changed.clear(),
                    _ => (),
                }
            }
            cx.notify();
        })
        .detach();
        let tabs = (0..plugins.read(cx).overview.plugins.len()).collect();
        Self {
            plugins,
            section: Section::Installed,
            scroll,
            tabs,
            direct: Rc::default(),
            next: cx.focus_handle(),
            spotted: None,
            updates: HashMap::new(),
            updating: None,
            dialog: None,
            draft: Default::default(),
            changed: vec![],
        }
    }

    fn project(&mut self, overview: &client::plugins::Overview) {
        self.direct = if matches!(self.section, Section::Repositories) {
            overview.plugins.iter().enumerate().filter(|(_, r)| r.from.as_ref().is_some_and(|from| from.own)).map(|(at, _)| at).collect()
        } else {
            Rc::default()
        };
        let n = if matches!(self.section, Section::Installed) { overview.plugins.len() } else { self.direct.len() };
        if self.tabs.len() != n {
            self.tabs = (0..n).collect();
        }
    }

    pub(super) fn show(&mut self, section: Section, cx: &mut Context<Self>) {
        self.changed.clear();
        self.spotted = None;
        if let Section::Plugin(id, _) = &section
            && self.plugins.read(cx).installed(id).is_some_and(|p| p.failure.is_some())
        {
            let (id, client) = (id.clone(), self.plugins.read(cx).client().clone());
            cx.spawn(async move |view, cx| {
                let (id, files) = blocking::unblock(move || {
                    let files = client.changed(&id);
                    (id, files)
                })
                .await;
                _ = view.update(cx, |v, cx| {
                    if matches!(&v.section,Section::Plugin(current,_) if current==&id)
                        && v.plugins.read(cx).installed(&id).is_some_and(|p| p.failure.is_some())
                    {
                        v.changed = files;
                        cx.notify();
                    }
                });
            })
            .detach();
        }
        self.section = section;
        self.project(&self.plugins.read(cx).overview);
        self.read_draft(cx);
        self.scroll.set_offset(Default::default());
        cx.notify();
    }

    pub fn strip(view: &Entity<Self>, cx: &App) -> Div {
        let (v, tk) = (view.read(cx), tokens(cx));
        let owner = v.plugins.read(cx);
        let weak = view.downgrade();
        let at = match v.section {
            Section::Installed => 0,
            Section::Places => 1,
            Section::Repositories => 2,
            Section::Authors => 3,
            Section::Plugin(..) => {
                let back = button_with_icon(
                    "all-plugins",
                    t(cx, PLUGINS_TAB_INSTALLED),
                    Icon::ChevronLeft.path(),
                    Variant::Ghost,
                    Role::Neutral,
                    Size::Sm,
                    cx,
                )
                .on_press(move |_, _, cx| {
                    _ = weak.update(cx, |v, cx| v.show(Section::Installed, cx));
                });
                // Its caption stands over the page's edge, not its own.
                return h_flex().h(tk.px(44.)).child(back.ml(-tk.px(12.)));
            }
        };
        let labels = [PLUGINS_TAB_INSTALLED, PLUGINS_TAB_PLACES, PLUGINS_TAB_REPOS, PLUGINS_TAB_AUTHORS].map(|k| t(cx, k));
        let mut bar = tabs("plugins-tabs", t(cx, SETTINGS_PLUGINS), labels, at, move |at, _, cx| {
            let section = match at {
                1 => Section::Places,
                2 => Section::Repositories,
                3 => Section::Authors,
                _ => Section::Installed,
            };
            _ = weak.update(cx, |v, cx| v.show(section, cx));
        })
        .compact();
        for (at, total) in [(0, owner.overview.plugins.len()), (2, owner.overview.repositories.len())] {
            let label = SharedString::from(total.to_string());
            bar = bar.badge(at, label.clone(), text(Text::Meta, label, cx));
        }
        let add = v.plugins.clone();
        let browse = v.plugins.clone();
        let actions = h_flex()
            .gap(tk.u(2.))
            .flex_none()
            .child(
                button_with_icon("add-plugin", t(cx, PLUGINS_ADD), Icon::Plus.path(), Variant::Outline, Role::Neutral, Size::Sm, cx)
                    .on_press(move |_, window, cx| add.update(cx, |p, cx| p.add(window, cx))),
            )
            .child(
                button("browse-plugins", t(cx, PLUGINS_BROWSE), Variant::Solid, Role::Accent, Size::Sm, cx)
                    .on_press(move |_, _, cx| browse.update(cx, |p, cx| p.browse(None, cx))),
            );
        h_flex()
            .flex_wrap()
            .items_end()
            .child(bar.flex_grow(1.).flex_basis(tk.u(103.)).min_w_0())
            // Carries on the tabs' own line.
            .child(actions.min_h(tk.px(44.)).pl(tk.u(2.)).border_b_1().border_color(tk.color.stroke_1))
    }

    fn empty(&self, window: &Window, cx: &Context<Self>) -> Div {
        let tk = tokens(cx);
        let none = empty(Icon::Code.path(), t(cx, PLUGINS_NONE))
            .text(t(cx, PLUGINS_NONE_HINT))
            .action(
                button("browse-empty", t(cx, PLUGINS_BROWSE), Variant::Solid, Role::Accent, Size::Md, cx)
                    .on_press(cx.listener(|v, _, _, cx| v.plugins.update(cx, |p, cx| p.browse(None, cx)))),
            )
            .action(
                button("add-empty", t(cx, PLUGINS_ADD_FILE), Variant::Outline, Role::Neutral, Size::Md, cx)
                    .on_press(cx.listener(|v, _, w, cx| v.plugins.update(cx, |p, cx| p.add(w, cx)))),
            );
        let choices = [
            (Kind::Themes, PLUGINS_KIND_THEMES, Icon::Palette),
            (Kind::Tables, PLUGINS_KIND_TABLES, Icon::Table),
            (Kind::Maps, PLUGINS_KIND_MAPS, Icon::Map),
        ];
        let cards = choices.into_iter().map(|(kind, key, glyph)| {
            card(key.0, t(cx, key))
                .flex_1()
                .child(
                    h_flex()
                        .gap(tk.u(3.))
                        .child(icon(glyph.path(), 18., tk.color.text_2))
                        .child(text(Text::Name, t(cx, key), cx).flex_1())
                        .child(icon(Icon::ChevronRight.path(), 12., tk.color.text_3)),
                )
                .on_press(cx.listener(move |v, _, _, cx| v.plugins.update(cx, |p, cx| p.browse(kind, cx))))
        });
        let height = (window.viewport_size().height - tk.px(320.)).clamp(tk.px(260.), tk.px(480.));
        v_flex()
            .gap(tk.u(5.))
            .child(v_flex().items_center().justify_center().min_h(height).child(none))
            .child(h_flex().gap(tk.u(3.)).children(cards))
    }

    pub(super) fn toggle(&self, plugin: &Installed, cx: &Context<Self>) -> impl IntoElement + use<> {
        let owner = self.plugins.read(cx);
        let (id, on) = (plugin.id.clone(), plugin.enabled);
        let title = tf(cx, PLUGINS_ON_OFF, &[("name", Arg::Str(&plugin.name))]);
        switch_pair("enabled", title, on, cx)
            .disabled(owner.client().safe_mode() || self.updating.is_some())
            .on_press(cx.listener(move |v, _, _, cx| v.plugins.update(cx, |p, cx| p.set_enabled(id.clone(), !on, cx))))
    }

    fn plugin(&mut self, at: usize, _: &mut Window, cx: &mut Context<Self>) -> Row {
        let tk = tokens(cx);
        let owner = self.plugins.read(cx);
        let row = &owner.overview.plugins[at];
        let p = &row.plugin;
        let (id, open) = (p.id.clone(), p.id.clone());
        let (label, role, action) = self.status(row, cx);
        let lead = picture(p.name.clone(), owner.icon(p)).size(32.).dimmed(!p.enabled).decoration();
        let title = h_flex()
            .gap(tk.u(2.))
            .child(clipped("plugin-title", Text::Name, p.name.clone()).min_w_0().when(p.enabled, |name| name.text_color(tk.color.text_1)))
            .child(hint(p.version.clone(), cx).flex_none());
        let ink = match role {
            Role::Neutral => tk.color.text_3,
            Role::Info => tk.color.text_2,
            role => tk.color.tone(role).ink,
        };
        let glyph = match role {
            Role::Danger | Role::Warning => Some(Icon::Warn),
            Role::Accent => Some(Icon::Download),
            Role::Success => Some(Icon::Check),
            Role::Info => Some(Icon::Info),
            _ if row.update.is_some() && row.from.as_ref().is_some_and(|f| f.contact.silent.is_some()) => Some(Icon::CloudOff),
            _ => None,
        };
        let description = h_flex()
            .gap(tk.u(1.5))
            .min_w_0()
            .when_some(glyph, |row, glyph| row.child(icon(glyph.path(), 12., ink)))
            .child(clipped("plugin-about", Text::Hint, label.clone()).min_w_0().flex_1().text_color(ink));
        let face = pressable("inspect-plugin", p.name.clone(), Variant::Ghost, Role::Neutral, Size::Md, cx)
            .aria_description(format!("{}. {label}", p.version))
            .flex_1()
            .min_w_0()
            .h(tk.px(57.))
            .justify_start()
            .px_0()
            .pl(tk.u(2.))
            .no_hover()
            .gap(tk.u(3.))
            .child(lead)
            .child(v_flex().gap(tk.u(0.5)).min_w_0().flex_1().child(title).child(description))
            .on_press(cx.listener(move |v, _, _, cx| v.show(Section::Plugin(id.clone(), None), cx)));
        let end = icon_button("open-plugin", p.name.clone(), icon(Icon::ChevronRight.path(), 12., tk.color.text_3), 20., cx)
            .tip(tip(tf(cx, PLUGINS_VERSION, &[("version", Arg::Str(&p.version)), ("size", Arg::Str(&sized(cx, p.storage_bytes)))])))
            .on_press(cx.listener(move |v, _, _, cx| v.show(Section::Plugin(open.clone(), None), cx)));
        let wash = tk.color.hover;
        h_flex()
            .gap(tk.u(2.))
            .pr(tk.u(2.))
            .hover(move |style| style.bg(wash))
            .child(face)
            .children(action)
            .child(self.toggle(p, cx))
            .child(end)
            .into()
    }

    fn installed(&self, window: &Window, cx: &Context<Self>) -> Div {
        let owner = self.plugins.read(cx);
        let list = owner.overview.clone();
        if list.plugins.is_empty() {
            return self.empty(window, cx);
        }
        let run = MeasuredRows {
            count: list.plugins.len(),
            revision: owner.order,
            tabs: self.tabs.clone(),
            scroll: self.scroll.clone(),
            estimate: tokens(cx).px(58.),
            retain: vec![],
        };
        let key = move |at: usize, _: &App| SharedString::from(list.plugins[at].plugin.id.as_str().to_owned()).into();
        let cards = rows().flush().measured("installed", run, key, cx.processor(Self::plugin));
        v_flex().child(self.summary(cx)).child(cards)
    }
}

impl Render for PluginsView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let overview = self.plugins.read(cx).overview.clone();
        let body = match &self.section {
            Section::Installed => self.installed(window, cx),
            Section::Plugin(id, target) => {
                overview.row(id).map(|row| self.opened(row, target.as_deref(), window, cx)).unwrap_or_else(v_flex)
            }
            Section::Places => self.places(cx),
            Section::Repositories => self.repositories(cx),
            Section::Authors => self.authors(cx),
        };
        v_flex().children(self.plugins.read(cx).failure().map(|f| callout(Role::Danger, why(cx, f)))).child(body)
    }
}
