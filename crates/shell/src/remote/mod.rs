//! The remote panel's bridge between the app's owners and the paired phones: the server, what it answers, the views it
//! sends of the owners' state and the commands it applies through them.

mod access;
mod answers;
mod command;
mod dialog;
mod map;
mod publish;
mod server;
mod views;

use std::{
    collections::HashMap,
    io, mem,
    net::{Ipv4Addr, SocketAddr},
    path::PathBuf,
    sync::Arc,
};

use client::{
    api::{ServerSide, Views},
    library::{Game, GameId},
    media::Media,
    remote::{Device, Devices, Network, Pairing},
    storage::{Paths, Stored},
};
use futures::future::BoxFuture;
use gpui_kit::{Context, Entity, SharedString, Task, component::Theme};
use model::EngineId;
use qrcodegen::QrCode;

use crate::{
    library::Library,
    map::{MapChange, Maps},
    run::{RunEvent, Runs},
    settings::{Prefs, Settings},
    trainer::{TrainerEvent, Trainers},
    ui::text::Texts,
};
use access::Access;
pub use dialog::RemoteView;
use publish::{Dirty, Shown};

/// On, and the risk agreed to: a paired device must not start a trainer before it.
fn serves(prefs: &Prefs) -> bool {
    prefs.remote && prefs.risk_agreed
}

/// Where the server listens, and the future that serves.
type Serving = (SocketAddr, BoxFuture<'static, ()>);

/// What `app` hands over to serve the panel. A build without the server has none.
#[derive(Clone, Copy)]
pub struct Serve {
    /// Listens for the server's side of a link on the chosen address while this PC has it, else on the one the route
    /// picks.
    pub bind: fn(ServerSide, Option<Ipv4Addr>) -> io::Result<Serving>,
    /// This PC's private networks (blocking).
    pub networks: fn() -> Vec<Network>,
}

pub struct Remote {
    serve: Serve,
    library: Entity<Library>,
    trainers: Entity<Trainers>,
    runs: Entity<Runs>,
    maps: Entity<Maps>,
    map_work: map::Work,
    local_media: bool,
    pictures: PathBuf,
    devices: Stored<Devices>,
    handles: Handles,
    state: State,
    /// The address the user chose; `None` the route's.
    chosen: Option<Ipv4Addr>,
    networks: Vec<Network>,
    /// The newest listing: an older one that ends later must not win.
    listing: Task<()>,
}

enum State {
    Off,
    Failed,
    On(Box<On>),
}

struct On {
    /// `http://<address>`: shown as it is, and with the pairing code in the QR code.
    link: SharedString,
    address: SocketAddr,
    access: Access,
    views: Views,
    pairing: Pairing,
    /// The pairing URL, renewed with its code, and its QR code.
    invite: SharedString,
    qr: Option<Arc<QrCode>>,
    shown: Shown,
    map: map::Sharing,
    dirty: Dirty,
    _serving: Task<()>,
    _asks: Task<()>,
    _renew: Task<()>,
}

impl Remote {
    pub fn new(
        serve: Serve,
        settings: Entity<Settings>,
        (library, trainers, runs, maps): (Entity<Library>, Entity<Trainers>, Entity<Runs>, Entity<Maps>),
        paths: &Paths,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&settings, Self::prefs_changed).detach();
        // A language, an override or a source's catalogs: the views' words and the panel's captions follow.
        cx.observe_global::<Texts>(|remote, cx| remote.touch(Dirty::ALL, cx)).detach();
        // An `auto` accent follows the stage's media once it loads, with no settings change.
        cx.observe_global::<Theme>(|remote, cx| remote.touch(Dirty::THEME, cx)).detach();
        cx.observe(&library, |remote, _, cx| remote.touch(Dirty::LIBRARY | Dirty::TRAINER, cx)).detach();
        cx.subscribe(&maps, |remote, _, change: &MapChange, cx| remote.map_changed(change.clone(), cx)).detach();
        cx.subscribe(&trainers, Self::trainer_event).detach();
        // Not `observe`: the run clock notifies every second.
        cx.subscribe(&runs, Self::run_event).detach();
        let prefs = settings.read(cx).prefs();
        let on = serves(prefs);
        let mut remote = Self {
            serve,
            library,
            trainers,
            runs,
            maps,
            map_work: map::Work::new(paths.clone()),
            local_media: prefs.remote_map_media,
            pictures: Media::Pictures.dir(paths),
            devices: Stored::load(paths.remote_devices()),
            handles: Handles::default(),
            state: State::Off,
            chosen: prefs.remote_address,
            networks: Vec::new(),
            listing: Task::ready(()),
        };
        if on {
            remote.start(cx);
        }
        remote
    }

    fn prefs_changed(&mut self, settings: Entity<Settings>, cx: &mut Context<Self>) {
        let prefs = settings.read(cx).prefs();
        let (enabled, media) = (serves(prefs), prefs.remote_map_media);
        let left = mem::replace(&mut self.chosen, prefs.remote_address);
        if mem::replace(&mut self.local_media, media) != media {
            self.map_changed(MapChange::Content, cx);
        }
        match (enabled, matches!(self.state, State::Off)) {
            (true, true) => self.start(cx),
            (true, false) if left != self.chosen => self.follow(left, cx),
            (false, false) => self.stop(cx),
            _ => self.touch(Dirty::THEME, cx),
        }
    }

    fn trainer_event(&mut self, _: Entity<Trainers>, event: &TrainerEvent, cx: &mut Context<Self>) {
        let open = |game| self.library.read(cx).open_id() == Some(game);
        let dirty = match event {
            TrainerEvent::Installed(game) if open(game) => {
                if let State::On(on) = &mut self.state {
                    on.shown.renew();
                }
                Dirty::LIBRARY | Dirty::TRAINER
            }
            TrainerEvent::Changed(game) if open(game) => Dirty::LIBRARY | Dirty::TRAINER,
            TrainerEvent::Installed(_) | TrainerEvent::Changed(_) => Dirty::LIBRARY,
            TrainerEvent::Collected(game) if open(game) => Dirty::COLLECTIONS,
            TrainerEvent::Set { game, .. } | TrainerEvent::Sent { game, .. } if open(game) => Dirty::VALUES,
            TrainerEvent::Rebound(game) if open(game) => Dirty::TRAINER,
            _ => return,
        };
        self.touch(dirty, cx);
    }

    fn run_event(&mut self, _: Entity<Runs>, event: &RunEvent, cx: &mut Context<Self>) {
        let dirty = match event {
            // A run's end clears its refusals.
            _ if event.changes_state() => Dirty::LIBRARY | Dirty::RUN | Dirty::VALUES,
            // Whether the panel may start the game.
            RunEvent::Seen => Dirty::LIBRARY,
            RunEvent::Refusals { .. } => Dirty::VALUES,
            _ => return,
        };
        self.touch(dirty, cx);
    }

    /// This PC's private networks, as last listed.
    pub fn networks(&self) -> &[Network] {
        &self.networks
    }

    /// Lists the networks again, off the UI thread: one may have come or gone.
    pub fn list_networks(&mut self, cx: &mut Context<Self>) {
        let list = self.serve.networks;
        self.listing = cx.spawn(async move |remote, cx| {
            let networks = blocking::unblock(list).await;
            remote
                .update(cx, |remote, cx| {
                    remote.networks = networks;
                    remote.follow(None, cx);
                    cx.notify();
                })
                .ok();
        });
    }

    pub fn devices(&self) -> &[Device] {
        self.devices.list()
    }

    /// The device is signed out and its sockets close.
    pub fn revoke(&mut self, id: u32, cx: &mut Context<Self>) {
        self.devices.edit(|devices| devices.revoke(id));
        if let State::On(on) = &self.state {
            on.views.close(id);
        }
        cx.notify();
    }
}

/// The open game while it is listed: a catalog game the desktop browses is not the panel's.
fn listed_open(library: &Library) -> Option<&Arc<Game>> {
    library.open_id().and_then(|id| library.game(id))
}

/// A game's handle is its place here: it stays while the app runs, and no source id leaves the app.
#[derive(Default)]
struct Handles {
    games: Vec<GameId>,
    by_game: HashMap<GameId, u32>,
    engines: Vec<EngineId>,
}

impl Handles {
    fn of(&mut self, game: &GameId) -> u32 {
        *self.by_game.entry(game.clone()).or_insert_with(|| {
            self.games.push(game.clone());
            self.games.len() as u32 - 1
        })
    }

    fn game(&self, handle: u32) -> Option<&GameId> {
        self.games.get(handle as usize)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_game_keeps_its_handle_through_a_reordered_list_and_a_new_one_never_takes_it() {
        let [a, b, c] = ["s:a", "s:b", "s:c"].map(|id| GameId::parse(id).unwrap());
        let mut handles = Handles::default();
        let first = [&a, &b].map(|game| handles.of(game));
        let again = [&c, &b, &a].map(|game| handles.of(game));
        assert_eq!([again[2], again[1]], first);
        assert!(!first.contains(&again[0]));
        assert_eq!(again.map(|handle| handles.game(handle).cloned()), [c, b, a].map(Some));
        assert_eq!(handles.game(3), None);
    }
}
