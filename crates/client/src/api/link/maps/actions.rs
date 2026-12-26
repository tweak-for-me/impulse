//! A retained watch receives lists, but only a visible one can act or request player fixes.

use std::sync::Arc;

use super::{Ask, Seen, View, Views, Watch, Watcher, Watches};
use crate::api::map::{MapAction, MapPlayer};

impl Watcher {
    pub(super) fn suspend(&mut self) {
        self.active = false;
        self.pending = false;
        self.player.json = None;
        self.result.json = None;
    }

    fn waiting(&self, watch: Watch, request: u32) -> bool {
        self.watch == watch && self.active && self.pending && self.request == request
    }
}

impl Watches {
    /// The watcher still waiting on `request` of `watch` on `scene`: only it may complete the request.
    fn requester(&mut self, watch: Watch, scene: u32, request: u32) -> Option<&mut Watcher> {
        if self.ready != Some(scene) {
            return None;
        }
        self.sockets.values_mut().find(|watcher| watcher.waiting(watch, request))
    }
}

impl Seen {
    pub fn map_active(&self, scene: u32, on: bool) {
        let mut board = self.board.lock();
        if board.maps.ready != Some(scene) {
            return;
        }
        let Some(watcher) = board.maps.sockets.get_mut(&self.socket) else { return };
        if watcher.active != on {
            if on {
                watcher.active = true
            } else {
                watcher.suspend()
            }
            board.demand_changed();
        }
    }

    pub fn map_action(&self, scene: u32, request: u32, pin: u32, action: MapAction) -> Option<Ask> {
        let mut board = self.board.lock();
        if board.maps.ready? != scene {
            return None;
        }
        let watcher = board.maps.sockets.get_mut(&self.socket)?;
        // One outstanding operation per screen; never replay an old confirmation.
        if !watcher.active || watcher.pending || request <= watcher.request {
            return None;
        }
        watcher.request = request;
        watcher.pending = true;
        Some(Ask::MapAction { watch: watcher.watch, scene, request, pin, action })
    }
}

impl Views {
    pub fn map_active(&self) -> bool {
        self.0.lock().maps.sockets.values().any(|w| w.active)
    }

    pub fn map_request(&self, watch: Watch, scene: u32, request: u32) -> Option<u32> {
        Some(self.0.lock().maps.requester(watch, scene, request)?.device)
    }

    pub fn map_result(&self, watch: Watch, scene: u32, request: u32, ok: bool, progress: Option<u32>) {
        let mut board = self.0.lock();
        let Some(watcher) = board.maps.requester(watch, scene, request) else { return };
        watcher.pending = false;
        watcher.result.set(serde_json::to_string(&View::MapResult { scene, request, ok, progress }).ok().map(Into::into));
        board.wake();
    }

    pub fn map_player(&self, player: MapPlayer) {
        let scene = player.scene;
        let Ok(json) = serde_json::to_string(&View::MapPlayer { player }) else { return };
        let json: Arc<str> = json.into();
        let mut board = self.0.lock();
        if board.maps.ready != Some(scene) {
            return;
        }
        let mut changed = false;
        for watcher in board.maps.sockets.values_mut().filter(|w| w.active && w.player.json.as_ref() != Some(&json)) {
            watcher.player.set(Some(json.clone()));
            changed = true;
        }
        if changed {
            board.wake();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::{link, map::MapStatus};

    #[test]
    fn only_active_watches_get_the_latest_fix_and_their_own_actions() {
        let (server, views, _asks) = link();
        let (_, mut a) = server.feed().watch(1);
        let (_, mut b) = server.feed().watch(1);
        views.publish(&View::Maps { game: Some(0), maps: Vec::new(), chosen: 0 });
        a.watch_map(Some(0));
        b.watch_map(Some(0));
        let demand = views.map_demand().unwrap();
        views.map_state(demand, MapStatus::Ready { base: 1, scene: 2, progress: 3, found: String::new(), notes: 0, files: 0 });
        a.pending().unwrap();
        b.pending().unwrap();
        let action = MapAction::Found { on: true };
        assert!(a.map_action(2, 1, 0, action).is_none());
        a.map_active(2, true);
        assert!(views.map_active());
        for target in 1..=3 {
            views.map_player(MapPlayer { scene: 2, target: Some(target), ..Default::default() });
        }
        assert!(a.map_action(1, 1, 0, action).is_none());
        let Some(Ask::MapAction { watch, .. }) = a.map_action(2, 1, 0, action) else { panic!() };
        assert_eq!(views.map_request(watch, 2, 1), Some(1));
        assert!(a.map_action(2, 2, 0, action).is_none());
        views.map_result(watch, 2, 1, true, Some(4));
        let out = a.pending().unwrap();
        assert_eq!(out.len(), 2);
        assert!(out[0].contains(r#""target":3"#) && out[1].contains("map_result"));
        assert!(b.pending().unwrap().is_empty());
        assert!(a.map_action(2, 1, 0, action).is_none());
        assert!(a.map_action(2, 2, 0, action).is_some());
        a.map_active(2, false);
        assert!(!views.map_active());
        a.map_active(2, true);
        views.map_result(watch, 2, 2, true, Some(4));
        assert!(a.pending().unwrap().is_empty());
        let moving = MapAction::Teleport { run: 8 };
        assert!(a.map_action(2, 3, 0, moving).is_some());
        let valid = || views.map_request(watch, 2, 3) == Some(1);
        assert!(valid());
        views.map_state(demand, MapStatus::Loading);
        assert!(!valid());
        assert!(!views.map_active());
    }
}
