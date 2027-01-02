use std::rc::Rc;

use gpui_kit::{App, Context, ImageSource, SharedString, Window};
use i18n::Arg;
use model::Installed;
use tweak_theme::BASE;
use tweak_ui::{
    look,
    widgets::{Size, ToastHandle, Toasts, segmented, toast},
};

use super::{Settings, Theme, looked};
use crate::ui::{
    key::*,
    text::{t, tf},
};

pub(super) struct Trial {
    pub id: String,
    bar: ToastHandle,
}

impl Theme {
    fn decide(&mut self, keep: bool, cx: &mut App) {
        let Some(trial) = self.trial.take() else { return };
        if keep {
            self.file.get_mut().extension = Some(trial.id);
            self.keep(super::file(cx));
            self.file.flush();
        } else {
            look::switch(cx, self.on_screen());
        }
    }

    pub(super) fn cancel(&mut self, cx: &mut App) {
        if let Some(trial) = self.trial.take() {
            trial.bar.dismiss(cx);
        }
    }
}

impl Settings {
    pub(in crate::settings) fn active_look(&self) -> String {
        let theme = self.look.theme.borrow();
        if let Some(plugin) = theme.external() {
            return plugin.id.clone();
        }
        let patch = theme.on_screen();
        if let Some(saved) = self.looks().list().iter().find(|saved| saved.look == patch) {
            return saved.id.to_string();
        }
        patch.get("extends").and_then(|s| s.as_str()).unwrap_or(BASE).to_owned()
    }

    fn look_name(&self, cx: &App) -> SharedString {
        if let Some(plugin) = self.look.theme.borrow().external() {
            return plugin.title.clone().into();
        }
        let id = self.active_look();
        if let Some(saved) = self.looks().list().iter().find(|s| s.id.to_string() == id) {
            return saved.name.clone().into();
        }
        t(
            cx,
            match id.as_str() {
                "winter" => LOOK_PRESET_WINTER,
                "hud" => LOOK_PRESET_HUD,
                "web" => LOOK_PRESET_WEB,
                _ => LOOK_PRESET_DEFAULT,
            },
        )
    }

    /// Only Keep changes the stored choice. Quitting during a trial is therefore the same as Back.
    pub(in crate::settings) fn try_look(
        &mut self,
        plugin: &Installed,
        icon: Option<ImageSource>,
        at: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(host) = Toasts::of(window, cx) else { return };
        let looks: Rc<[_]> = plugin.looks.iter().map(|l| (l.id.clone(), SharedString::from(l.title.clone()))).collect();
        let Some((id, _)) = looks.get(at).or_else(|| looks.first()) else { return };
        if !self.look.theme.borrow().plugins.iter().any(|l| &l.id == id) {
            return;
        }
        self.look.theme.borrow_mut().cancel(cx);
        let label = tf(cx, PLUGINS_TRYING, &[("name", Arg::Str(&plugin.name))]);
        let back = tf(cx, PLUGINS_TRY_BACK, &[("look", Arg::Str(&self.look_name(cx)))]);
        let mut bar = toast(label).description(t(cx, PLUGINS_TRYING_HINT)).bar(54.).picture(plugin.name.clone(), icon);
        if looks.len() > 1 {
            let settings = cx.entity();
            let choices = looks.clone();
            bar = bar.body(move |_, cx| {
                let active = settings.read(cx).active_look();
                let at = choices.iter().position(|(id, _)| id == &active).unwrap_or(0);
                let (owner, options) = (settings.clone(), choices.clone());
                segmented("trying", t(cx, LOOK_PRESET), choices.iter().map(|(_, label)| label.clone()), at, move |i, _, cx| {
                    owner.update(cx, |settings, cx| {
                        let mut theme = settings.look.theme.borrow_mut();
                        let Theme { trial, plugins, .. } = &mut *theme;
                        // A new version may have lost it.
                        let id = Some(&options[i].0).filter(|id| plugins.iter().any(|look| look.id == **id));
                        if let Some((trial, id)) = trial.as_mut().zip(id) {
                            trial.id.clone_from(id);
                            look::switch(cx, theme.on_screen());
                            looked(cx);
                        }
                    });
                })
                .size(Size::Md)
            });
        }
        let decide = |keep: bool| {
            let owner = cx.entity();
            move |_: &mut Window, cx: &mut App| owner.update(cx, |settings, cx| settings.finish_trial(keep, cx))
        };
        let bar = host.push(bar.action(back, decide(false)).action(t(cx, PLUGINS_TRY_KEEP), decide(true)), cx);
        let mut theme = self.look.theme.borrow_mut();
        theme.trial = Some(Trial { id: id.clone(), bar });
        look::switch(cx, theme.on_screen());
        looked(cx);
    }

    fn finish_trial(&mut self, keep: bool, cx: &mut Context<Self>) {
        self.look.theme.borrow_mut().decide(keep, cx);
        looked(cx);
    }
}

#[cfg(test)]
mod tests;
