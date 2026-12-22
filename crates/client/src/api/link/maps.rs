//! A watch belongs to one socket, and so does its list. A device may read while any of its sockets watches the current
//! scene.

use std::collections::HashMap;

use futures::channel::oneshot;

use super::{Ask, Board, Feed, Seen, Slot, View, Views, lock};
use crate::api::map::{
    BULK_PER_DEVICE, BULK_READS, LIST_BYTES, MapCommand, MapError, MapList, MapResource, MapStatus, PER_DEVICE, READS, encode,
};

mod actions;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct MapDemand {
    pub game: u32,
    epoch: u64,
}

/// A socket's watch from when it starts until the socket leaves the map: its screen lasts as long. A later watch of the
/// same socket is another.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Watch(u64);

#[derive(Default)]
pub(super) struct Watches {
    pub game: Option<u32>,
    pub sockets: HashMap<u64, Watcher>,
    pub state: Slot,
    epoch: u64,
    watches: u64,
    /// The scene the published state names.
    ready: Option<u32>,
    reads: Vec<Read>,
}

pub(super) struct Watcher {
    watch: Watch,
    pub device: u32,
    pub list: Slot,
    pub player: Slot,
    pub result: Slot,
    active: bool,
    request: u32,
    pending: bool,
}

struct Read {
    device: u32,
    resource: MapResource,
    expiry: oneshot::Sender<()>,
}

impl Watches {
    fn demand(&self) -> Option<MapDemand> {
        (!self.sockets.is_empty()).then_some(MapDemand { game: self.game?, epoch: self.epoch })
    }

    fn permits(&self, device: u32, scene: u32) -> bool {
        self.ready == Some(scene) && self.watched_by(device)
    }

    fn watched_by(&self, device: u32) -> bool {
        self.sockets.values().any(|watcher| watcher.device == device)
    }

    fn admit(&mut self, device: u32, resource: MapResource) -> Result<oneshot::Receiver<()>, MapError> {
        self.reads.retain(|read| !read.expiry.is_canceled());
        let reads = &self.reads;
        let ours = || reads.iter().filter(|read| read.device == device);
        let bulk = |read: &&Read| read.resource.bulk();
        if reads.len() >= READS
            || ours().count() >= PER_DEVICE
            || resource.bulk() && (reads.iter().filter(bulk).count() >= BULK_READS || ours().filter(bulk).count() >= BULK_PER_DEVICE)
        {
            return Err(MapError::Busy);
        }
        let (expiry, expired) = oneshot::channel();
        self.reads.push(Read { device, resource, expiry });
        Ok(expired)
    }
}

impl Board {
    pub(super) fn demand_changed(&mut self) {
        if let Some(sender) = &mut self.changes {
            // This wake cannot queue behind a slider burst, even from Drop.
            let _ = sender.try_send(());
        }
    }

    pub(super) fn set_game(&mut self, game: Option<u32>) {
        self.unwatch(|_, _| true);
        self.maps.game = game;
    }

    pub(super) fn unwatch(&mut self, remove: impl Fn(u64, u32) -> bool) {
        let maps = &mut self.maps;
        let count = maps.sockets.len();
        maps.sockets.retain(|&socket, watcher| !remove(socket, watcher.device));
        if maps.sockets.len() == count {
            return;
        }
        let sockets = &maps.sockets;
        maps.reads.retain(|read| sockets.values().any(|watcher| watcher.device == read.device));
        if maps.sockets.is_empty() {
            maps.ready = None;
            maps.state.json = None;
        }
        self.demand_changed();
    }
}

impl Seen {
    /// A repeated watch sends the state and the list again.
    pub fn watch_map(&mut self, game: Option<u32>) {
        let mut board = lock(&self.board);
        if game.is_none() || game != board.maps.game || board.ended(self.device) {
            board.unwatch(|id, _| id == self.socket);
            return;
        }
        (self.map_version, self.list_version) = (0, 0);
        let maps = &mut board.maps;
        if maps.sockets.contains_key(&self.socket) {
            return;
        }
        if maps.sockets.is_empty() {
            maps.epoch += 1;
        }
        maps.watches += 1;
        (self.player_version, self.result_version) = (0, 0);
        maps.sockets.insert(
            self.socket,
            Watcher {
                watch: Watch(maps.watches),
                device: self.device,
                list: Slot::default(),
                player: Slot::default(),
                result: Slot::default(),
                active: false,
                request: 0,
                pending: false,
            },
        );
        board.demand_changed();
    }

    /// A command for this socket's screen, made on `scene`; none while it does not watch.
    pub fn screen(&self, scene: u32, command: MapCommand) -> Option<Ask> {
        let watch = lock(&self.board).maps.sockets.get(&self.socket)?.watch;
        Some(Ask::Screen { watch, scene, command })
    }
}

impl Drop for Seen {
    fn drop(&mut self) {
        let mut board = lock(&self.board);
        board.unwatch(|id, _| id == self.socket);
        board.sockets -= 1;
        if board.sockets == 0 {
            board.demand_changed();
        }
    }
}

impl Views {
    pub fn map_demand(&self) -> Option<MapDemand> {
        lock(&self.0).maps.demand()
    }

    /// A late completion cannot publish to a later watch, even of the same game.
    pub fn map_state(&self, demand: MapDemand, map: MapStatus) {
        let ready = match map {
            MapStatus::Ready { scene, .. } => Some(scene),
            _ => None,
        };
        let Ok(json) = serde_json::to_string(&View::MapState { game: demand.game, map }) else { return };
        let mut board = lock(&self.0);
        let maps = &mut board.maps;
        if maps.demand() != Some(demand) || maps.state.json.as_deref() == Some(&json) {
            return;
        }
        if maps.ready != ready {
            maps.reads.clear();
            maps.sockets.values_mut().for_each(Watcher::suspend);
        }
        maps.ready = ready;
        maps.state.set(Some(json.into()));
        board.wake();
    }

    pub fn permits(&self, device: u32, scene: u32) -> bool {
        lock(&self.0).maps.permits(device, scene)
    }

    /// The watches of the current game, each with a screen to keep.
    pub fn map_watches(&self) -> Vec<Watch> {
        lock(&self.0).maps.sockets.values().map(|watcher| watcher.watch).collect()
    }

    /// A screen can outlive its socket until the next list publication.
    pub fn map_device(&self, watch: Watch, scene: u32) -> Option<u32> {
        let board = lock(&self.0);
        let maps = &board.maps;
        if maps.ready? != scene {
            return None;
        }
        maps.sockets.values().find(|watcher| watcher.watch == watch).map(|watcher| watcher.device)
    }

    /// The newest list of `watch`'s screen, to its socket alone; a watch gone takes none.
    pub fn map_list(&self, watch: Watch, list: impl Into<std::sync::Arc<MapList>>) {
        let Some(json) = encode(&View::MapList { list: list.into() }, LIST_BYTES).ok().and_then(|bytes| String::from_utf8(bytes).ok())
        else {
            return log::warn!("remote: a map list over {LIST_BYTES} bytes");
        };
        let mut board = lock(&self.0);
        let Some(watcher) = board.maps.sockets.values_mut().find(|watcher| watcher.watch == watch) else { return };
        if watcher.list.json.as_deref() == Some(&json) {
            return;
        }
        watcher.list.set(Some(json.into()));
        board.wake();
    }

    pub fn shutdown(&self) {
        let mut board = lock(&self.0);
        board.changes = None;
        board.set_game(None);
        board.wake();
    }
}

impl Feed {
    /// Hold the receiver through the last write. Its sender drops when access expires.
    pub fn map_grant(&self, device: u32, scene: u32, resource: MapResource) -> Result<oneshot::Receiver<()>, MapError> {
        let mut board = lock(&self.0);
        if !board.maps.permits(device, scene) {
            return Err(MapError::Retired);
        }
        board.maps.admit(device, resource)
    }
}

#[cfg(test)]
mod tests {
    use futures::{FutureExt, StreamExt};

    use super::*;
    use crate::api::{Ask, link, map::MapAction};

    fn ready(progress: u32) -> MapStatus {
        ready_in(2, progress)
    }

    fn ready_in(scene: u32, progress: u32) -> MapStatus {
        MapStatus::Ready { base: 1, scene, progress, found: String::new(), notes: 0, files: 0 }
    }

    fn offer(game: u32) -> View {
        View::Maps { game: Some(game), maps: Vec::new(), chosen: 0 }
    }

    #[test]
    fn another_chosen_map_keeps_the_watch_and_another_game_drops_it() {
        let (server, views, _) = link();
        let (_, mut socket) = server.feed().watch(1);
        let maps = |game, chosen| View::Maps { game: Some(game), maps: vec!["A".into(), "B".into()], chosen };
        views.publish(&maps(0, 0));
        socket.watch_map(Some(0));
        let demand = views.map_demand();
        views.publish(&maps(0, 1));
        assert!(demand.is_some() && views.map_demand() == demand);
        assert!(socket.pending().unwrap().last().unwrap().contains(r#""chosen":1"#));
        views.publish(&maps(1, 1));
        assert!(views.map_demand().is_none());
    }

    #[test]
    fn demand_is_per_socket_and_old_results_do_not_survive_zero_watchers() {
        let (server, views, mut asks) = link();
        let (_, mut a) = server.feed().watch(1);
        let (_, mut b) = server.feed().watch(1);
        let (_, mut c) = server.feed().watch(2);
        views.publish(&offer(0));
        a.watch_map(Some(9));
        assert!(views.map_demand().is_none());
        a.watch_map(Some(0));
        let demand = views.map_demand().unwrap();
        views.map_state(demand, ready(1));
        assert_eq!(a.pending().unwrap().len(), 3);
        assert_eq!(b.pending().unwrap().len(), 2);
        assert!(!views.permits(2, 2));
        a.watch_map(Some(0));
        assert_eq!(a.pending().unwrap().len(), 1);
        assert!(a.pending().unwrap().is_empty());
        b.watch_map(Some(0));
        c.watch_map(Some(0));
        let mut read = server.feed().map_grant(1, 2, MapResource::Scene(0)).unwrap();
        drop(a);
        assert!(read.try_recv().unwrap().is_none());
        b.watch_map(None);
        assert!(read.try_recv().is_err());
        assert_eq!(views.map_demand(), Some(demand));
        views.close(2);
        assert!(views.map_demand().is_none());
        assert!(c.pending().is_none());
        b.watch_map(Some(0));
        views.map_state(demand, ready(2));
        assert!(b.pending().unwrap().is_empty());
        assert_ne!(views.map_demand(), Some(demand));
        assert!(matches!(asks.next().now_or_never(), Some(Some(Ask::Demand))));
        assert!(asks.next().now_or_never().is_none());
        drop(b);
        assert!(matches!(asks.next().now_or_never(), Some(Some(Ask::Demand))));
        assert!(views.map_demand().is_none());
    }

    #[test]
    fn a_renewed_watch_keeps_its_screen_and_active_state_and_replays_the_state_and_list() {
        let (server, views, _) = link();
        let (_, mut socket) = server.feed().watch(1);
        views.publish(&offer(0));
        socket.watch_map(Some(0));
        views.map_state(views.map_demand().unwrap(), ready(1));
        let watch = views.map_watches()[0];
        views.map_list(watch, MapList { scene: 2, ..MapList::default() });
        socket.map_active(2, true);
        socket.pending().unwrap();
        let demand = views.map_demand();
        socket.watch_map(Some(0));
        assert!(views.map_active() && views.map_watches() == [watch] && views.map_demand() == demand);
        let sent = socket.pending().unwrap();
        assert!(sent.len() == 2 && sent[0].contains(r#""type":"map_state""#) && sent[1].contains(r#""type":"map_list""#));
        assert_eq!(views.map_device(watch, 2), Some(1));
        assert!(matches!(socket.map_action(2, 1, 0, MapAction::Found { on: true }), Some(Ask::MapAction { .. })));
    }

    #[test]
    fn dropping_a_watcher_never_needs_a_free_command_slot() {
        let (mut server, views, mut asks) = link();
        views.publish(&offer(1));
        let (_, mut socket) = server.feed().watch(1);
        socket.watch_map(Some(1));
        assert!(matches!(asks.next().now_or_never(), Some(Some(Ask::Demand))));
        let command = || Ask::Command { device: 1, command: crate::api::Command::Open { game: 1 } };
        while server.asks.try_send(command()).is_ok() {}
        drop(socket);
        assert!(views.map_demand().is_none());
        assert!((0..2).any(|_| matches!(asks.next().now_or_never(), Some(Some(Ask::Demand)))));
    }

    #[test]
    fn a_new_progress_keeps_reads_but_another_scene_a_game_and_shutdown_revoke_every_read() {
        let (server, views, _) = link();
        let (_, mut socket) = server.feed().watch(1);
        views.publish(&offer(5));
        socket.watch_map(Some(5));
        let demand = views.map_demand().unwrap();
        views.map_state(demand, ready(1));
        let mut scene = server.feed().map_grant(1, 2, MapResource::Scene(0)).unwrap();
        views.map_state(demand, ready(2));
        assert!(scene.try_recv().unwrap().is_none());
        assert!(views.permits(1, 2) && !views.permits(1, 3) && !views.permits(2, 2));
        assert!(matches!(server.feed().map_grant(1, 3, MapResource::Scene(0)), Err(MapError::Retired)));
        let mut photo = server.feed().map_grant(1, 2, MapResource::Picture { pin: 0, item: 0 }).unwrap();
        views.map_state(demand, ready_in(3, 2));
        assert!(scene.try_recv().is_err() && photo.try_recv().is_err());
        views.map_state(demand, ready(2));
        let mut scene = server.feed().map_grant(1, 2, MapResource::Scene(0)).unwrap();
        views.publish(&offer(6));
        assert!(scene.try_recv().is_err());
        socket.watch_map(Some(6));
        views.map_state(views.map_demand().unwrap(), ready(3));
        let mut pin = server.feed().map_grant(1, 2, MapResource::Pin(0)).unwrap();
        views.shutdown();
        assert!(pin.try_recv().is_err());
        assert!(socket.pending().is_none());
    }

    #[test]
    fn a_list_goes_to_its_watch_alone_and_a_new_watch_of_the_socket_is_another() {
        let (server, views, _) = link();
        let (_, mut a) = server.feed().watch(1);
        let (_, mut b) = server.feed().watch(1);
        views.publish(&offer(0));
        a.watch_map(Some(0));
        b.watch_map(Some(0));
        views.map_state(views.map_demand().unwrap(), ready(1));
        let watch = a.screen(2, MapCommand::TeleportOnly { on: true }).map(|ask| match ask {
            Ask::Screen { watch, .. } => watch,
            _ => unreachable!(),
        });
        let watch = watch.unwrap();
        assert_eq!(views.map_watches().len(), 2);
        assert_eq!(views.map_device(watch, 2), Some(1));
        assert_eq!(views.map_device(watch, 3), None);
        views.map_list(watch, MapList { scene: 2, ..MapList::default() });
        views.map_list(watch, MapList { scene: 2, ..MapList::default() });
        let sent = a.pending().unwrap();
        assert!(sent.len() == 4 && sent[3].contains(r#""type":"map_list""#));
        assert_eq!(b.pending().unwrap().len(), 3);
        a.watch_map(Some(0));
        assert_eq!(a.pending().unwrap().len(), 2, "a repeated watch sends the state and the list again");
        a.watch_map(None);
        assert!(a.screen(2, MapCommand::TeleportOnly { on: true }).is_none());
        a.watch_map(Some(0));
        assert!(!views.map_watches().contains(&watch));
        assert_eq!(views.map_device(watch, 2), None);
        views.map_list(watch, MapList::default());
        assert_eq!(a.pending().unwrap().len(), 1);
    }

    #[test]
    fn bulk_reads_leave_room_for_details_and_dropped_permits_can_be_reused() {
        let mut maps = Watches::default();
        let mut held = Vec::new();
        for device in [1, 2] {
            for key in 0..3 {
                held.push(maps.admit(device, MapResource::Symbol(key)).unwrap());
            }
            assert!(matches!(maps.admit(device, MapResource::Symbol(4)), Err(MapError::Busy)));
            held.push(maps.admit(device, MapResource::Pin(1)).unwrap());
            assert!(matches!(maps.admit(device, MapResource::Pin(2)), Err(MapError::Busy)));
        }
        assert!(matches!(maps.admit(3, MapResource::Scene(0)), Err(MapError::Busy)));
        held.pop();
        assert!(matches!(maps.admit(3, MapResource::Symbol(1)), Err(MapError::Busy)));
        assert!(maps.admit(3, MapResource::Scene(0)).is_ok());
    }
}
