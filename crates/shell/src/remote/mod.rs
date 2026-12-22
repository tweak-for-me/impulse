//! The remote panel's bridge: the server's life, the paired devices and the pairing code, the views it publishes from
//! the owners' state and the commands it applies through them.

mod access;
mod actions;
mod command;
mod map;
mod screen;
mod view;
mod views;

use std::{
    collections::HashMap,
    io, iter, mem,
    net::{Ipv4Addr, SocketAddr},
    path::PathBuf,
    sync::Arc,
    time::Instant,
};

use client::{
    api::{Ask, ServerSide, Views, coalesce, link},
    library::GameId,
    media::{self, Media},
    remote::{CODE_LIFE, Device, Devices, Network, Pairing},
    storage::{Paths, Stored},
};
use futures::{FutureExt, StreamExt, future::BoxFuture};
use gpui_kit::{App, AppContext as _, Context, Entity, SharedString, Task, component::Theme};
use qrcodegen::{QrCode, QrCodeEcc};

use crate::{
    library::Library,
    map::{MapChange, Maps},
    run::{RunEvent, Runs},
    settings::{Prefs, Settings},
    trainer::{TrainerEvent, Trainers},
    ui::text::Texts,
};
use access::Access;
use model::Image;
pub use view::RemoteView;
use views::{Dirty, Shown};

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
        cx.observe(&settings, |remote, settings, cx| {
            let prefs = settings.read(cx).prefs();
            let enabled = serves(prefs);
            let left = mem::replace(&mut remote.chosen, prefs.remote_address);
            let changed = left != remote.chosen;
            if mem::replace(&mut remote.local_media, prefs.remote_map_media) != prefs.remote_map_media {
                remote.map_changed(MapChange::Content, cx);
            }
            match (enabled, matches!(remote.state, State::Off)) {
                (true, true) => remote.start(cx),
                (true, false) if changed => remote.follow(left, cx),
                (false, false) => remote.stop(cx),
                _ => remote.touch(Dirty::THEME, cx),
            }
        })
        .detach();
        // A language, an override or a source's catalogs: the views' words and the panel's captions follow.
        cx.observe_global::<Texts>(|remote, cx| remote.touch(Dirty::ALL, cx)).detach();
        cx.observe(&library, |remote, _, cx| remote.touch(Dirty::LIBRARY | Dirty::TRAINER, cx)).detach();
        cx.subscribe(&maps, |remote, _, change: &MapChange, cx| remote.map_changed(change.clone(), cx)).detach();
        cx.subscribe(&trainers, |remote, _, event: &TrainerEvent, cx| {
            let open = |game| remote.library.read(cx).open_id() == Some(game);
            let dirty = match event {
                TrainerEvent::Installed(game) if open(game) => {
                    if let State::On(on) = &mut remote.state {
                        on.shown.renew();
                    }
                    Dirty::LIBRARY | Dirty::TRAINER
                }
                TrainerEvent::Changed(game) if open(game) => Dirty::LIBRARY | Dirty::TRAINER,
                TrainerEvent::Installed(_) | TrainerEvent::Changed(_) => Dirty::LIBRARY,
                TrainerEvent::Set { game, .. } | TrainerEvent::Sent { game, .. } if open(game) => Dirty::VALUES,
                TrainerEvent::Rebound(game) if open(game) => Dirty::TRAINER,
                _ => return,
            };
            remote.touch(dirty, cx);
        })
        .detach();
        // An `auto` accent follows the stage's media once it loads, with no settings change.
        cx.observe_global::<Theme>(|remote, cx| remote.touch(Dirty::THEME, cx)).detach();
        // Not `observe`: the run clock notifies every second.
        cx.subscribe(&runs, |remote, _, event: &RunEvent, cx| {
            let dirty = match event {
                // A run's end clears its refusals.
                _ if event.changes_state() => Dirty::LIBRARY | Dirty::RUN | Dirty::VALUES,
                // Whether the panel may start the game.
                RunEvent::Seen => Dirty::LIBRARY,
                RunEvent::Refusals { .. } => Dirty::VALUES,
                _ => return,
            };
            remote.touch(dirty, cx);
        })
        .detach();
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

    /// Where the server belongs, as last listed: the chosen address while this PC has it, else the route's.
    fn target(&self) -> Option<Ipv4Addr> {
        let has = |ip: &Ipv4Addr| self.networks.iter().any(|network| network.ip == *ip);
        self.chosen.filter(has).or_else(|| self.networks.iter().find(|network| network.routed).map(|network| network.ip))
    }

    /// Starts again when the server is off its target or failed. A phone pairs again on the new address: its cookie is
    /// the old one's. One on the same address keeps it: the old listener is dropped later, and holds its port till then.
    /// `left`: the address the user just stopped choosing, never served on after that.
    fn follow(&mut self, left: Option<Ipv4Addr>, cx: &mut Context<Self>) {
        let moved = match &self.state {
            State::Off => return,
            State::Failed => true,
            State::On(on) => match self.target() {
                Some(ip) => on.address.ip() != ip,
                None => left.is_some_and(|ip| on.address.ip() == ip),
            },
        };
        if moved {
            self.stop(cx);
            self.start(cx);
        }
    }

    pub fn failed(&self) -> bool {
        matches!(self.state, State::Failed)
    }

    /// The server's link and the pairing URL's QR code, while it listens.
    pub fn link(&self) -> Option<(SharedString, Option<Arc<QrCode>>)> {
        let State::On(on) = &self.state else { return None };
        Some((on.link.clone(), on.qr.clone()))
    }

    /// The pairing URL with its current code, for another device's browser.
    pub fn invite(&self) -> Option<SharedString> {
        let State::On(on) = &self.state else { return None };
        Some(on.invite.clone())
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

    fn start(&mut self, cx: &mut Context<Self>) {
        let (server, views, mut asks) = link();
        match (self.serve.bind)(server, self.chosen) {
            Ok((address, serving)) => {
                let answers = cx.spawn(async move |remote, cx| {
                    while let Some(ask) = asks.next().await {
                        let mut burst = vec![ask];
                        burst.extend(iter::from_fn(|| asks.next().now_or_never().flatten()));
                        // Filter revoked devices before coalescing so an unpaired Set cannot hide a paired one.
                        let kept = remote.read_with(cx, |remote, cx| {
                            burst.retain(|ask| !matches!(ask, Ask::Command { device, .. } if !remote.devices.has(*device)));
                            coalesce(burst, |sheet, at| {
                                remote.cheat(sheet, at, cx).is_ok_and(|(_, _, row)| row.kind == model::Kind::Slider)
                            })
                        });
                        let Ok(kept) = kept else { return };
                        // One update each: the views a command changes go out before the next is checked.
                        for ask in kept {
                            if remote.update(cx, |remote, cx| remote.answer(ask, cx)).is_err() {
                                return;
                            }
                        }
                    }
                });
                log::info!("remote: serving on {address}");
                self.state = State::On(Box::new(On {
                    link: format!("http://{address}").into(),
                    address,
                    access: Access::default(),
                    views,
                    pairing: Pairing::default(),
                    invite: SharedString::default(),
                    qr: None,
                    shown: Shown::default(),
                    map: map::Sharing::default(),
                    dirty: Dirty::default(),
                    _serving: cx.background_executor().spawn(serving),
                    _asks: answers,
                    _renew: Task::ready(()),
                }));
                self.renew(cx);
                self.touch(Dirty::ALL, cx);
                self.check_firewall(cx);
            }
            Err(e) => {
                log::warn!("remote: no server: {e}");
                self.state = State::Failed;
            }
        }
        cx.notify();
    }

    /// Dropping the server closes every connection.
    fn stop(&mut self, cx: &mut Context<Self>) {
        if let State::On(on) = &self.state {
            on.views.shutdown();
            self.release_map(cx);
        }
        self.state = State::Off;
        cx.notify();
    }

    /// A new code once the last one is used or old.
    fn renew(&mut self, cx: &mut Context<Self>) {
        let State::On(on) = &mut self.state else { return };
        // In the fragment, the code never reaches a request line: the page reads it and clears it.
        on.invite = format!("{}/#{}", on.link, on.pairing.code(Instant::now())).into();
        on.qr = QrCode::encode_text(&on.invite, QrCodeEcc::Medium).ok().map(Arc::new);
        on._renew = cx.spawn(async move |remote, cx| {
            cx.background_executor().timer(CODE_LIFE).await;
            remote.update(cx, |remote, cx| remote.renew(cx)).ok();
        });
        cx.notify();
    }

    fn answer(&mut self, ask: Ask, cx: &mut Context<Self>) {
        match ask {
            Ask::Pair { code, user_agent, reply } => {
                let State::On(on) = &mut self.state else { return };
                let token = on.pairing.redeem(&code, Instant::now()).then(|| self.devices.edit(|devices| devices.add(&user_agent)));
                log::info!("remote: pairing {}", if token.is_some() { "accepted" } else { "refused" });
                if token.is_some() {
                    self.renew(cx);
                }
                drop(reply.send(token));
            }
            Ask::Device { token, reply } => drop(reply.send(self.devices.find(&token))),
            Ask::Command { device, command } => self.command(device, command, cx),
            Ask::Demand => self.touch(Dirty::MAP | Dirty::RUN, cx),
            Ask::MapRead { device, scene, resource, reply } => self.map_read(device, scene, resource, reply, cx),
            Ask::Screen { watch, scene, command } => self.screen_command(watch, scene, command, cx),
            Ask::MapAction { watch, scene, request, pin, action } => self.map_action(watch, scene, request, pin, action, cx),
            Ask::Font { device, id, reply } => {
                use crate::ui::fonts::{Fonts, Source};
                use std::borrow::Cow;
                let offered =
                    move |remote: &Self| remote.devices.has(device) && matches!(&remote.state, State::On(on) if on.shown.offers_font(id));
                let Some(source) = cx.global::<Fonts>().source(id).filter(|_| offered(self)) else {
                    return drop(reply.send(None));
                };
                match source {
                    Source::Bundled(bytes) => drop(reply.send(Some(Cow::Borrowed(bytes)))),
                    Source::Local(file) => cx
                        .spawn(async move |remote, cx| {
                            let bytes = blocking::unblock(move || file.read()).await;
                            let _ = remote.update(cx, |remote, _| drop(reply.send(bytes.filter(|_| offered(remote)).map(Cow::Owned))));
                        })
                        .detach(),
                }
            }
            Ask::Art { game, reply } => {
                let (pictures, url) = (self.pictures.clone(), self.art(game, cx));
                // From the cache only: the panel shows no art rather than download it.
                let read = blocking::unblock(move || media::panel::art(&pictures, &url?));
                cx.background_spawn(async move { drop(reply.send(read.await)) }).detach();
            }
        }
    }

    fn art(&self, handle: u32, cx: &App) -> Option<Image> {
        self.library.read(cx).game(self.handles.game(handle)?)?.thumbnail.clone()
    }
}

/// A game's handle is its place here: it stays while the app runs, and no source id leaves the app.
#[derive(Default)]
struct Handles {
    games: Vec<GameId>,
    by_game: HashMap<GameId, u32>,
    engines: Vec<model::EngineId>,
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
