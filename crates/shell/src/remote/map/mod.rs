//! One projection for every watcher of this game's chosen map.

mod actions;
mod screen;
#[cfg(test)]
mod tests;

use std::{
    collections::HashMap,
    rc::{Rc, Weak},
    sync::Arc,
};

use client::{
    Load,
    api::{
        MapDemand, View,
        map::{BULK_READS, MapError, MapIndex, MapReply, MapResource, MapStatus, READS, TILE_BYTES},
    },
    map::Content,
    media::{self, Fetched},
    storage::Paths,
};
use futures::{
    channel::oneshot,
    future::{AbortHandle, AbortRegistration, Abortable},
};
use gpui_kit::{App, Context};
use model::Map;

use super::{Dirty, Remote, State, listed_open};
use crate::{
    map::{MapChange, Maps},
    ui::{
        art::Router,
        key,
        text::{t, text},
    },
};
use screen::Screens;

type Bytes = Arc<Vec<u8>>;
type Reply = oneshot::Sender<MapReply>;
type Read = Box<dyn FnOnce() -> MapReply + Send>;

// Cold reads can outlive their HTTP deadlines and even a rebind.
pub(super) struct Work {
    paths: Paths,
    next: u32,
    building: Option<AbortHandle>,
    reads: HashMap<(u32, u32, MapResource), Vec<(u32, Reply)>>,
}

impl Work {
    pub fn new(paths: Paths) -> Self {
        Self { paths, next: 0, building: None, reads: HashMap::new() }
    }

    fn cancel(&self) {
        if let Some(build) = &self.building {
            build.abort();
        }
    }
}

#[derive(Default)]
pub(super) struct Sharing {
    demand: Option<MapDemand>,
    current: Option<Published>,
    base: Weak<Map>,
    base_id: u32,
    /// The Found of `current`, as `MapStatus::Ready` named it; none for a candidate kept only for its scene.
    progress: Option<u32>,
    notes: u32,
    pending_notes: Vec<Rc<str>>,
    files: u32,
    /// A build is owed: none was made yet, or Found, a note or the content changed since the last one began.
    stale: bool,
    screens: Screens,
}

struct Published {
    map_id: model::Ref,
    content: Content,
    scene: Rc<Scene>,
    found: String,
}

struct Scene {
    id: u32,
    index: MapIndex,
    bytes: Bytes,
}

impl Remote {
    pub(super) fn release_map(&mut self, cx: &mut Context<Self>) {
        self.map_work.cancel();
        self.maps.update(cx, |maps, cx| maps.set_watched(false, cx));
    }

    pub(super) fn map_changed(&mut self, change: MapChange, cx: &mut Context<Self>) {
        let State::On(on) = &mut self.state else { return };
        match change {
            MapChange::Offers => {}
            MapChange::Player => return self.touch(Dirty::PLAYER, cx),
            MapChange::Abilities | MapChange::Views => {
                on.map.screens.relist();
                return self.touch(Dirty::LISTS, cx);
            }
            MapChange::Files => {
                on.map.files += 1;
                if let (Some(demand), Some(status)) = (on.map.demand, on.map.ready()) {
                    on.views.map_state(demand, status);
                }
                return;
            }
            MapChange::Note(id) if on.map.current.is_some() => {
                on.map.pending_notes.push(id);
                // The worker holds the scene until it finishes. Count its replacement against the latest notes.
                on.map.stale |= self.map_work.building.is_some();
            }
            MapChange::Progress if on.map.demand.is_none() => return,
            MapChange::Progress => on.map.stale = true,
            MapChange::Content | MapChange::Note(_) => {
                let Some(demand) = on.map.demand else { return };
                self.map_work.cancel();
                on.map.current = None;
                on.map.pending_notes.clear();
                on.map.stale = true;
                on.views.map_state(demand, MapStatus::Loading);
            }
        }
        self.touch(Dirty::MAP, cx);
    }

    /// Even a no-op must release a phone still showing an older Found list.
    pub(super) fn progress_after_found(&mut self, cx: &mut Context<Self>) -> u32 {
        self.map_changed(MapChange::Progress, cx);
        self.map_work.next + 1
    }

    pub(super) fn publish_map(&mut self, cx: &mut Context<Self>) {
        let State::On(on) = &mut self.state else { return };
        let maps = self.maps.read(cx);
        let game = listed_open(self.library.read(cx)).filter(|game| maps.offers_map(&game.id));
        let (names, chosen) = if game.is_some() { maps.tabs(cx) } else { (Vec::new(), 0) };
        on.views.publish(&View::Maps { game: game.map(|game| self.handles.of(&game.id)), maps: names, chosen });
        let demand = on.views.map_demand();
        if demand != on.map.demand {
            self.map_work.cancel();
            on.map = Sharing { demand, stale: demand.is_some(), ..Sharing::default() };
            self.maps.update(cx, |maps, cx| maps.set_watched(demand.is_some(), cx));
            if let Some(demand) = demand {
                on.views.map_state(demand, MapStatus::Loading);
            }
        }
        let Some(demand) = demand else { return };
        if self.map_work.building.is_some() || !on.map.stale && on.map.pending_notes.is_empty() {
            return;
        }
        let recount = std::mem::take(&mut on.map.stale);
        let (offer, content) = match self.maps.read(cx).snapshot(cx) {
            Load::Ready((offer, content)) => (offer.clone(), content),
            Load::Pending => return on.views.map_state(demand, MapStatus::Loading),
            Load::Failed(_) => return on.views.map_state(demand, unavailable(cx)),
        };
        if !on.map.pending_notes.is_empty() {
            if on.map.refresh_notes(&content, recount).is_none() {
                on.map.current = None;
                on.views.map_state(demand, MapStatus::Loading);
            } else if let Some(status) = on.map.ready() {
                return on.views.map_state(demand, status);
            }
        }
        let previous = on.map.current.as_ref().map(|map| map.scene.clone());
        self.map_work.next += 1;
        let id = self.map_work.next;
        let local_media = self.local_media;
        let (cancel, registration) = AbortHandle::new_pair();
        self.map_work.building = Some(cancel.clone());
        cx.spawn(async move |remote, cx| {
            let result = Published::prepare(id, content, offer, local_media, previous, registration, |label| {
                cx.update(|cx| text(cx, label).to_string())
            })
            .await;
            remote.update(cx, |remote, cx| remote.built(result, id, demand, &cancel, cx)).ok();
        })
        .detach();
    }

    /// Build `id` ended: installed while it is still the one asked for, then whatever changed meanwhile is published.
    fn built(&mut self, result: Option<Published>, id: u32, demand: MapDemand, cancel: &AbortHandle, cx: &mut Context<Self>) {
        self.map_work.building = None;
        let State::On(on) = &mut self.state else { return };
        let mut dirty = Dirty::default();
        if !cancel.is_aborted()
            && on.views.map_demand() == Some(demand)
            && on.map.demand == Some(demand)
            && let Some(status) = on.map.install(result, id, || unavailable(cx))
        {
            on.views.map_state(demand, status);
            dirty = Dirty::LISTS;
        }
        if on.map.stale {
            dirty = dirty | Dirty::MAP;
        }
        if dirty != Dirty::default() {
            self.touch(dirty, cx);
        }
    }

    pub(super) fn map_read(&mut self, device: u32, scene: u32, resource: MapResource, reply: Reply, cx: &mut Context<Self>) {
        if reply.is_canceled() {
            return;
        }
        let State::On(on) = &self.state else { return };
        let Some(map) =
            on.map.current.as_ref().filter(|map| map.scene.id == scene && self.devices.has(device) && on.views.permits(device, scene))
        else {
            return drop(reply.send(Err(MapError::Retired)));
        };
        if matches!(resource, MapResource::Scene(_)) {
            return drop(reply.send(Ok(map.scene.bytes.clone())));
        }
        let work = &mut self.map_work;
        let revision = match resource {
            MapResource::Pin(_) => on.map.notes,
            MapResource::Symbol(_) | MapResource::Picture { .. } => on.map.files,
            _ => 0,
        };
        let key = (scene, revision, resource);
        if let Some(waiters) = work.reads.get_mut(&key) {
            waiters.retain(|(_, sender)| !sender.is_canceled());
            waiters.push((device, reply));
            return;
        }
        if work.reads.len() >= READS || resource.bulk() && work.reads.keys().filter(|(_, _, r)| r.bulk()).count() >= BULK_READS {
            return drop(reply.send(Err(MapError::Busy)));
        }
        let read = match map.read(self.maps.read(cx), resource, &work.paths, cx) {
            Ok(read) => read,
            Err(error) => return drop(reply.send(Err(error))),
        };
        work.reads.insert(key, vec![(device, reply)]);
        cx.spawn(async move |remote, cx| {
            let result = blocking::unblock(read).await;
            remote
                .update(cx, |remote, _| {
                    let Some(waiters) = remote.map_work.reads.remove(&key) else { return };
                    let State::On(on) = &remote.state else { return };
                    for (device, reply) in waiters {
                        if on.views.permits(device, scene) {
                            drop(reply.send(result.clone()));
                        }
                    }
                })
                .ok();
        })
        .detach();
    }
}

/// A fetch as a phone's read answers it: one to try again later is busy.
fn served<T>(fetched: Fetched<T>) -> Result<T, MapError> {
    match fetched {
        Fetched::Ready(value) => Ok(value),
        Fetched::Retry => Err(MapError::Busy),
        Fetched::Absent => Err(MapError::Missing),
    }
}

fn unavailable(cx: &App) -> MapStatus {
    MapStatus::Failed { why: t(cx, key::MAP_FAILED).to_string() }
}

impl Sharing {
    fn install(&mut self, result: Option<Published>, progress: u32, failed: impl FnOnce() -> MapStatus) -> Option<MapStatus> {
        if self.stale {
            // Found changed mid-build. Reuse a first scene, but never replace bytes under an advertised progress id.
            if self.current.is_none() {
                (self.current, self.progress) = (result, None);
            }
            return None;
        }
        self.current = result;
        let Some(map) = &self.current else { return Some(failed()) };
        let scene = map.scene.id;
        let base = Rc::downgrade(map.content.map());
        if !self.base.ptr_eq(&base) {
            self.base_id = scene;
            self.base = base;
        }
        self.progress = Some(progress);
        self.ready()
    }

    fn refresh_notes(&mut self, content: &Content, recount: bool) -> Option<()> {
        let notes = std::mem::take(&mut self.pending_notes);
        let map = self.current.as_mut()?;
        let scene = Rc::get_mut(&mut map.scene)?;
        for id in notes {
            scene.index.refresh_note(content, &id)?;
        }
        // This snapshot may also contain new Found marks. Never list it under the previous revision.
        if recount {
            self.progress = None;
        }
        map.content = content.clone();
        self.notes += 1;
        self.screens.notes_changed(map);
        Some(())
    }

    fn ready(&self) -> Option<MapStatus> {
        let map = self.current.as_ref()?;
        Some(MapStatus::Ready {
            base: self.base_id,
            scene: map.scene.id,
            progress: self.progress?,
            found: map.found.clone(),
            notes: self.notes,
            files: self.files,
        })
    }
}

impl Published {
    async fn prepare(
        id: u32,
        content: Content,
        offer: model::MapOffer,
        local_media: bool,
        previous: Option<Rc<Scene>>,
        registration: AbortRegistration,
        translate: impl Fn(&model::Text) -> String,
    ) -> Option<Self> {
        // A running encoder cannot be canceled. Keep the build slot until it returns.
        let (scene, found) = if let Some(scene) = previous {
            let found = Abortable::new(scene.index.progress(&content), registration).await.ok()??;
            (scene, found)
        } else {
            let build = MapIndex::build(&content, offer.name, local_media, translate);
            let (index, scene, found) = Abortable::new(build, registration).await.ok()?.ok()?;
            let bytes = blocking::unblock(move || scene.encode()).await.ok()?;
            (Rc::new(Scene { id, index, bytes: Arc::new(bytes) }), found)
        };
        Some(Self { map_id: offer.id, content, scene, found })
    }

    fn read(&self, maps: &Maps, resource: MapResource, paths: &Paths, cx: &App) -> Result<Read, MapError> {
        let index = &self.scene.index;
        Ok(match resource {
            MapResource::Pin(pin) => {
                let make = index.card(&self.content, pin).ok_or(MapError::Missing)?;
                Box::new(move || make().encode().map(Arc::new).map_err(|_| MapError::Missing))
            }
            MapResource::Tile { set, z, x, y } => {
                let url = index.tile(set, z, x, y).ok_or(MapError::Missing)?;
                let (dir, registry) = (paths.tiles(), Router::registry(cx));
                Box::new(move || {
                    let bytes = served(media::panel::tile(&dir, &url, &registry, TILE_BYTES))?;
                    media::panel::raster(&bytes).is_some().then(|| Arc::new(bytes)).ok_or(MapError::Missing)
                })
            }
            MapResource::Picture { pin, item } => {
                let read = index.picture(&self.content, pin, item).ok_or(MapError::Missing)?;
                let (paths, registry) = (paths.clone(), Router::registry(cx));
                Box::new(move || served(read(&paths, &registry)).map(Arc::new))
            }
            MapResource::Symbol(key) => {
                let face = index.icon(key).ok_or(MapError::Missing)?;
                let draw = served(maps.symbol(self.content.map(), face, cx))?;
                Box::new(move || draw().map(Arc::new).ok_or(MapError::Missing))
            }
            MapResource::Scene(_) => return Err(MapError::Missing),
        })
    }
}
