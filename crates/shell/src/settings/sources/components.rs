//! A source's components: what of each is here, its versions to pick from, the folder it is read from.

use gpui_kit::{
    AnyElement, App, Context, Div, IntoElement, SharedString, Window,
    base::Align,
    component::{h_flex, v_flex},
    prelude::*,
    px,
};
use model::{Part, Ref, SourceId};
use tweak_ui::{
    Text, tokens,
    widgets::{Anchor, Dropdown, MenuEvent, anchor, eyebrow, quiet_select, rows, text as drawn},
};

use super::{Picking, SourcesView};
use crate::{
    settings::search::row_of,
    setup::{self, Check},
    ui::{
        assets::Icon,
        key, say_failure,
        text::{failed, t},
    },
};

/// A component's row, by its id.
pub(super) const PART: Anchor = Anchor::new("sources-part");

impl SourcesView {
    /// Each with the folder it is read from under it.
    pub(super) fn components(&self, source: &SourceId, cx: &Context<Self>) -> Option<Div> {
        let entity = &self.owned.setup;
        let setup = entity.read(cx);
        let list: Vec<_> = (setup.parts().iter().enumerate())
            .filter(|(_, part)| part.id.source() == source)
            .map(|(at, part)| {
                let row = setup::row(entity, at, part, self.versions(at, part, cx), cx);
                v_flex().child(anchor(row_of(PART, &part.id), row)).children(self.folder_rows(&part.id, cx))
            })
            .collect();
        if list.is_empty() {
            return None;
        }
        let tk = tokens(cx);
        let note = match setup.checked(source) {
            Some(Check::Running { .. }) => Some((t(cx, key::SETUP_CHECKING), tk.color.text_3)),
            Some(Check::Failed(failure)) => Some((failed(cx, key::SETUP_WHY, failure), tk.color.warning.ink)),
            _ => None,
        };
        let note = note.map(|(line, ink)| drawn(Text::Meta, line, cx).text_color(ink).min_w_0());
        let head = h_flex().min_h(tk.u(7.)).gap(tk.u(3.)).child(eyebrow(t(cx, key::SETUP_TITLE), cx).flex_1()).children(note);
        let section = v_flex().pt(tk.u(3.)).pb(tk.u(2.)).border_b_1().border_color(tk.color.stroke_1);
        Some(section.child(head).child(rows().flush().rows(list)))
    }

    /// The version in use as a select of them all, where there is a choice.
    fn versions(&self, at: usize, part: &Part, cx: &Context<Self>) -> Option<AnyElement> {
        let versions = &part.versions;
        if versions.len() < 2 {
            return None;
        }
        let used = versions.iter().position(|version| version.used);
        let (view, acting, id, removed) = (cx.weak_entity(), cx.weak_entity(), part.id.clone(), part.id.clone());
        let on_event = move |event, _: &mut Window, cx: &mut App| _ = view.update(cx, |view, cx| view.version_event(&id, event, cx));
        let on_act = move |at: usize, _: usize, window: &mut Window, cx: &mut App| {
            _ = acting.update(cx, |view, cx| view.remove_version(&removed, at, window, cx));
        };
        let labels: Vec<_> = versions.iter().map(|version| version.label.clone()).collect();
        // Its caption ends where the other rows' values do.
        let face = |label: SharedString| {
            let label = if used.is_some() { label } else { t(cx, key::SETUP_MISSING) };
            quiet_select(("setup-version", at), label, cx).mr(px(-12.))
        };
        let list = Dropdown::new(face, t(cx, key::SETUP_VERSION), labels, used, on_event);
        let list = (versions.iter().enumerate()).fold(list, |list, (at, version)| {
            let list = list.meta(at, t(cx, if version.here { key::SETUP_HERE } else { key::SETUP_DOWNLOAD }));
            if version.removable { list.actions(at, [(Icon::Trash.path(), t(cx, key::SOURCES_TABLE_DELETE))]) } else { list }
        });
        let open = self.picking == Some(Picking::Version(part.id.clone()));
        Some(list.on_act(on_act).align(Align::End).width(px(240.)).open(open).into_any_element())
    }

    fn version_event(&mut self, part: &Ref, event: MenuEvent, cx: &mut Context<Self>) {
        self.picking = matches!(event, MenuEvent::Open(true)).then(|| Picking::Version(part.clone()));
        if let MenuEvent::Pick(at) = event
            && let Some(label) = self.version(part, at, cx)
        {
            self.owned.setup.update(cx, |setup, cx| setup.put(part, Some(label), cx));
        }
        cx.notify();
    }

    fn remove_version(&mut self, part: &Ref, at: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.close_list(cx);
        if let Some(label) = self.version(part, at, cx) {
            let removed = self.owned.setup.update(cx, |setup, cx| setup.remove(part, &label, cx));
            say_failure(removed, key::SOURCES_TABLE_NOT_DELETED, window, cx);
        }
    }

    /// The version in row `at` of its list; one in use already is no pick.
    fn version(&self, part: &Ref, at: usize, cx: &App) -> Option<String> {
        let setup = self.owned.setup.read(cx);
        let version = setup.parts().iter().find(|known| known.id == *part)?.versions.get(at)?;
        (!version.used).then(|| version.label.clone())
    }
}
