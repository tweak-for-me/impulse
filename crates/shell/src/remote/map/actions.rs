//! Player updates never relist a screen. An action is bound to its requesting watch, not its device's other tabs.

use client::{
    Load,
    api::{Watch, map::MapAction},
};
use gpui_kit::Context;

use crate::remote::{Remote, State};

impl Remote {
    pub(in crate::remote) fn publish_player(&mut self, cx: &mut Context<Self>) {
        let State::On(on) = &self.state else { return };
        let active = on.views.map_active();
        if active {
            let Some(map) = &on.map.current else { return };
            let maps = self.maps.read(cx);
            if !maps.presenting(cx) {
                self.maps.update(cx, |maps, cx| maps.present(true, cx));
            }
            if let Some(player) = self.maps.read(cx).shared_player(map.scene.id, &map.scene.index, cx) {
                on.views.map_player(player);
            }
        } else if self.maps.read(cx).presenting(cx) {
            self.maps.update(cx, |maps, cx| maps.present(false, cx));
        }
    }

    pub(in crate::remote) fn map_action(
        &mut self,
        watch: Watch,
        scene: u32,
        request: u32,
        pin: u32,
        action: MapAction,
        cx: &mut Context<Self>,
    ) {
        let State::On(on) = &self.state else { return };
        let views = on.views.clone();
        let mut apply = || {
            let device = views.map_request(watch, scene, request)?;
            let map = on.map.current.as_ref().filter(|map| map.scene.id == scene)?;
            if !self.devices.has(device) || !on.map.screens.listed(watch, scene) {
                return None;
            }
            let Load::Ready((_, content)) = self.maps.read(cx).snapshot(cx) else { return None };
            let place = map.scene.index.place(&content, pin)?;
            let view = views.clone();
            let valid = move || view.map_request(watch, scene, request) == Some(device);
            self.maps.update(cx, |maps, cx| maps.shared_action(place, action, valid, cx))
        };
        let Some(done) = apply() else { return views.map_result(watch, scene, request, false, None) };
        let progress = matches!(action, MapAction::Found { .. }).then(|| self.progress_after_found(cx));
        cx.spawn(async move |_, _| {
            views.map_result(watch, scene, request, done.await, progress);
        })
        .detach();
    }
}
