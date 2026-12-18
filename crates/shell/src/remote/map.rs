//! Map demand belongs to a socket; the data and the player's position are shared by its viewers.

use std::{collections::HashMap, sync::Arc, time::Instant};

use client::{
    Load,
    api::{MapAction, MapResource, View, Views},
};
use futures::{
    FutureExt,
    channel::oneshot,
    future::{BoxFuture, Shared},
};
use gpui_kit::{App, Context};

use super::{Dirty, Remote, State, views::listed_open};
use crate::{
    map::PanelMap,
    ui::{
        key,
        text::{failed, t},
    },
};

type Bytes = Arc<[u8]>;
type Read = Shared<BoxFuture<'static, Option<Bytes>>>;

#[derive(Default)]
pub(super) struct MapFeed {
    available: Option<View>,
    watching: Option<Watching>,
}

struct Watching {
    game: u32,
    sockets: HashMap<u32, u32>,
    map: Option<PanelMap>,
    base: u32,
    scene: u32,
    progress: u32,
    run: Option<(Instant, u32)>,
    player: Option<View>,
    requester: Option<u32>,
    reads: HashMap<MapResource, Read>,
}

impl Watching {
    fn new(game: u32) -> Self {
        Self {
            game,
            sockets: HashMap::new(),
            map: None,
            base: 0,
            scene: 0,
            progress: 0,
            run: None,
            player: None,
            requester: None,
            reads: HashMap::new(),
        }
    }

    fn permits(&self, device: u32, scene: u32, resource: MapResource) -> bool {
        self.scene == scene
            && scene != 0
            && self.sockets.values().any(|id| *id == device)
            && !matches!(resource, MapResource::Progress(revision) if revision != self.progress)
    }

    fn install(&mut self, load: Load<PanelMap>, next: &mut u32, views: &Views, cx: &App) {
        let mut error = None;
        match load {
            Load::Ready(map) => {
                if self.map.as_ref().is_some_and(|prev| prev.same_scene(&map)) {
                    if self.map.as_ref().is_some_and(|prev| prev.same_progress(&map)) {
                        return;
                    }
                    self.reads.remove(&MapResource::Progress(self.progress));
                } else {
                    self.reads.clear();
                    *next += 1;
                    self.scene = *next;
                    if self.map.as_ref().is_none_or(|prev| !prev.same_base(&map)) {
                        self.base = self.scene;
                    }
                }
                self.progress += 1;
                self.map = Some(map);
            }
            other => {
                self.base = 0;
                self.scene = 0;
                self.map = None;
                self.reads.clear();
                if let Load::Failed(e) = other {
                    error = Some(failed(cx, key::MAP_FAILED_BODY, &e).to_string());
                }
            }
        }
        self.publish(views, error);
    }

    fn publish(&self, views: &Views, error: Option<String>) {
        views.publish(&View::Map { game: self.game, base: self.base, scene: self.scene, progress: self.progress, error });
    }
}

impl Remote {
    fn map_game(&mut self, cx: &App) -> Option<u32> {
        let game = listed_open(self.library.read(cx))?;
        self.maps.read(cx).mapped().then(|| self.handles.of(&game.id))
    }

    fn map_run(&self, game: u32, cx: &App) -> Option<Instant> {
        let runs = self.runs.read(cx);
        runs.is_live(self.handles.game(game)?).then(|| runs.since()).flatten()
    }

    pub(super) fn publish_map(&mut self, content: bool, progress: bool, cx: &mut Context<Self>) {
        let game = self.map_game(cx);
        let since = game.and_then(|game| self.map_run(game, cx));
        let State::On(on) = &mut self.state else { return };
        let feed = &mut on.map;
        let available = View::Maps { game };
        if feed.available.as_ref() != Some(&available) {
            on.views.publish(&available);
            feed.available = Some(available);
        }
        let Some(watch) = &mut feed.watching else { return };
        if Some(watch.game) != game {
            for socket in watch.sockets.keys() {
                on.views.watch_map(*socket, false);
            }
            feed.watching = None;
            self.maps.update(cx, |maps, cx| maps.set_panel(false, cx));
            return;
        }
        let maps = self.maps.read(cx);
        if content {
            watch.install(maps.panel_map(cx), &mut self.map_generation, &on.views, cx);
        } else if progress && watch.map.as_mut().is_some_and(|map| map.update_progress(maps, cx)) {
            watch.reads.remove(&MapResource::Progress(watch.progress));
            watch.progress += 1;
            watch.publish(&on.views, None);
        }
        if watch.run.map(|(start, _)| start) != since {
            watch.run = since.map(|start| {
                self.map_generation += 1;
                (start, self.map_generation)
            });
        }
        let Some(map) = &watch.map else { return };
        let run = watch.run.map(|(_, id)| id);
        if let Some(player) = map.player(maps, watch.game, watch.scene, run, cx)
            && watch.player.as_ref() != Some(&player)
        {
            if matches!(player, View::Player { busy: false, .. }) {
                watch.requester = None;
            }
            on.views.publish(&player);
            watch.player = Some(player);
        }
    }

    pub(super) fn map_watch(&mut self, device: u32, socket: u32, game: Option<u32>, cx: &mut Context<Self>) {
        let game = game.filter(|game| self.devices.has(device) && self.map_game(cx) == Some(*game));
        let State::On(on) = &mut self.state else { return };
        let Some(game) = game else {
            self.unwatch(|id, _| id == socket, cx);
            return;
        };
        let first = on.map.watching.is_none();
        let watching = on.map.watching.get_or_insert_with(|| Watching::new(game));
        if watching.game != game {
            return;
        }
        let retry = watching.sockets.insert(socket, device).is_some() && watching.map.is_none();
        if retry {
            self.maps.update(cx, |maps, cx| maps.set_panel(true, cx));
        }
        if first {
            watching.publish(&on.views, None);
            self.maps.update(cx, |maps, cx| maps.set_panel(true, cx));
            self.touch(Dirty::MAP, cx);
        }
        if let State::On(on) = &self.state {
            on.views.watch_map(socket, true);
        }
    }

    pub(super) fn unwatch_device(&mut self, device: u32, cx: &mut Context<Self>) {
        self.unwatch(|_, id| id == device, cx);
    }

    fn unwatch(&mut self, remove: impl Fn(u32, u32) -> bool, cx: &mut Context<Self>) {
        let State::On(on) = &mut self.state else { return };
        let Some(watch) = &mut on.map.watching else { return };
        watch.sockets.retain(|&socket, device| {
            if !remove(socket, *device) {
                return true;
            }
            on.views.watch_map(socket, false);
            false
        });
        if watch.sockets.is_empty() {
            on.map.watching = None;
            self.maps.update(cx, |maps, cx| maps.set_panel(false, cx));
        }
    }

    pub(super) fn map_action(&mut self, device: u32, socket: u32, scene: u32, action: MapAction, cx: &mut Context<Self>) {
        if !self.devices.has(device) {
            return;
        }
        let game = self.map_game(cx);
        let State::On(on) = &self.state else { return };
        let applied = on.map.watching.as_ref().is_some_and(|watch| {
            if Some(watch.game) != game || watch.sockets.get(&socket) != Some(&device) || watch.scene != scene {
                return false;
            }
            let run = watch.run.filter(|(since, _)| Some(*since) == self.map_run(watch.game, cx)).map(|(_, id)| id);
            watch.map.as_ref().is_some_and(|map| self.maps.update(cx, |maps, cx| map.act(maps, run, action, cx)))
        });
        if !applied {
            on.views.note(device, &t(cx, key::REMOTE_NOTE_CHANGED));
        } else if !matches!(action, MapAction::Found { .. })
            && let State::On(on) = &mut self.state
            && let Some(watch) = &mut on.map.watching
        {
            if matches!(action, MapAction::PinHere { .. } | MapAction::Teleport { .. }) {
                watch.requester = Some(device);
            }
            // A fast action can start and finish between two publications. The phone still needs the answer.
            watch.player = None;
            self.touch(Dirty::PLAYER, cx);
        }
    }

    pub(super) fn map_failed(&mut self, cx: &App) {
        if let State::On(on) = &mut self.state
            && let Some(watch) = &mut on.map.watching
            && let Some(device) = watch.requester.take()
        {
            on.views.note(device, &t(cx, key::REMOTE_NOTE_MAP));
        }
    }

    pub(super) fn map_get(
        &mut self,
        device: u32,
        scene: u32,
        resource: MapResource,
        reply: oneshot::Sender<Option<Bytes>>,
        cx: &mut Context<Self>,
    ) {
        let game = self.map_game(cx);
        let State::On(on) = &mut self.state else { return };
        let Some(watch) = &mut on.map.watching else { return };
        if !self.devices.has(device) || Some(watch.game) != game || !watch.permits(device, scene, resource) {
            return;
        }
        let Some(map) = &watch.map else { return };
        let (read, started) = if let Some(read) = watch.reads.get(&resource) {
            (read.clone(), false)
        } else {
            // A cold read can outlive its socket, scene and even a rebind.
            if self.map_reads >= 12 {
                return;
            }
            let Some(work) = map.read(self.maps.read(cx), resource, cx) else { return };
            let read = work.shared();
            watch.reads.insert(resource, read.clone());
            self.map_reads += 1;
            (read, true)
        };
        cx.spawn(async move |remote, cx| {
            let bytes = read.clone().await;
            remote
                .update(cx, |remote, cx| {
                    if started {
                        remote.map_reads -= 1;
                    }
                    let game = remote.map_game(cx);
                    let State::On(on) = &mut remote.state else { return };
                    let Some(watch) = &mut on.map.watching else { return };
                    if !matches!(resource, MapResource::Scene | MapResource::Progress(_))
                        && watch.reads.get(&resource).is_some_and(|pending| pending.ptr_eq(&read))
                    {
                        watch.reads.remove(&resource);
                    }
                    if Some(watch.game) == game && watch.permits(device, scene, resource) {
                        drop(reply.send(bytes));
                    }
                })
                .ok();
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_resource_needs_a_current_revision_and_at_least_one_socket_of_its_device() {
        let mut watch = Watching::new(2);
        watch.sockets.extend([(10, 7), (11, 7), (12, 8)]);
        assert!(!watch.permits(7, 0, MapResource::Scene));
        watch.scene = 3;
        watch.progress = 6;
        assert!(!watch.permits(7, 2, MapResource::Scene));
        assert!(!watch.permits(7, 3, MapResource::Progress(5)));
        assert!(!watch.permits(9, 3, MapResource::Pin(0)));
        watch.sockets.remove(&10);
        assert!(watch.permits(7, 3, MapResource::Progress(6)));
        watch.sockets.remove(&11);
        assert!(!watch.permits(7, 3, MapResource::Scene));
        assert!(watch.permits(8, 3, MapResource::Scene));
    }
}
