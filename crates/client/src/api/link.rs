//! Between a server and the app: what the server asks (`Ask`), and one board of the views the app publishes,
//! newest only, so a slow device skips to the latest. The app writes it (`Views`), the server reads it (`Feed`).

use std::{
    collections::{HashSet, VecDeque},
    sync::{Arc, Mutex, MutexGuard},
};

use futures::{
    SinkExt, Stream,
    channel::{mpsc, oneshot},
};

use super::{
    Command, PanelScript, VERSION, View,
    map::{MapCommand, MapReply, MapResource},
};

mod maps;
pub use maps::{MapDemand, Watch};

/// Asks waiting for the app; a full queue holds the asking socket back.
const ASKS: usize = 64;
/// Notes kept until their device reads them.
const NOTES: usize = 16;
/// Kept views, in the order a device needs them: Theme and Locale follow Hello, values name the sheet the trainer view
/// brought.
const KINDS: usize = 9;
/// Cap on a serialized `Locale` frame so it stays well under `remote`'s 64 KB WebSocket limit.
const LOCALE_LIMIT: usize = 32 * 1024;

pub enum Ask {
    Pair {
        code: String,
        user_agent: String,
        reply: oneshot::Sender<Option<String>>,
    },
    Device {
        token: String,
        reply: oneshot::Sender<Option<u32>>,
    },
    Command {
        device: u32,
        command: Command,
    },
    /// Reconcile the open sockets, the map's demand and its watches as they are now, not the change that woke us.
    Demand,
    /// For one watch's screen, made on `scene`.
    Screen {
        watch: Watch,
        scene: u32,
        command: MapCommand,
    },
    MapAction {
        watch: Watch,
        scene: u32,
        request: u32,
        pin: u32,
        action: super::map::MapAction,
    },
    MapRead {
        device: u32,
        scene: u32,
        resource: MapResource,
        reply: oneshot::Sender<MapReply>,
    },
    /// Only a face advertised in the current theme.
    Font {
        device: u32,
        id: u32,
        reply: oneshot::Sender<Option<std::borrow::Cow<'static, [u8]>>>,
    },
    /// A game's cover, from the cache only.
    Art {
        game: u32,
        reply: oneshot::Sender<Option<Vec<u8>>>,
    },
}

pub struct ServerSide {
    asks: mpsc::Sender<Ask>,
    feed: Feed,
}

impl ServerSide {
    /// Waits for room in the app's queue; `false`: the app is gone.
    pub async fn ask(&self, ask: Ask) -> bool {
        self.asks.clone().send(ask).await.is_ok()
    }

    pub fn feed(&self) -> &Feed {
        &self.feed
    }
}

/// The server's side, and the app's: the views it publishes, the hello already among them, and the asks it answers.
pub fn link() -> (ServerSide, Views, impl Stream<Item = Ask> + Unpin) {
    let (sender, receiver) = mpsc::channel(ASKS);
    let (changes, demand) = mpsc::channel(0);
    let board = Arc::new(Mutex::new(Board { changes: Some(changes), ..Default::default() }));
    let views = Views(board.clone());
    views.publish(&View::Hello { version: VERSION });
    let asks = futures::stream::select(receiver, futures::StreamExt::map(demand, |()| Ask::Demand));
    (ServerSide { asks: sender, feed: Feed(board) }, views, asks)
}

/// The app's hand on the board.
#[derive(Clone)]
pub struct Views(Arc<Mutex<Board>>);

/// The server's.
pub struct Feed(Arc<Mutex<Board>>);

#[derive(Default)]
struct Slot {
    json: Option<Arc<str>>,
    version: u64,
}

impl Slot {
    /// Keeps `json` as the newest: every socket sends it again.
    fn set(&mut self, json: Option<Arc<str>>) {
        self.json = json;
        self.version += 1;
    }

    /// The newest when `seen` is behind it, which then catches up.
    fn unseen(&self, seen: &mut u64) -> Option<Arc<str>> {
        if *seen == self.version {
            return None;
        }
        *seen = self.version;
        self.json.clone()
    }
}

#[derive(Default)]
struct Board {
    slots: [Slot; KINDS],
    // By number, for one device each.
    notes: VecDeque<(u64, u32, Arc<str>)>,
    noted: u64,
    // Revoked devices: their sockets close.
    closed: Vec<u32>,
    // One per socket; a full one already has a wake waiting.
    wakes: Vec<mpsc::Sender<()>>,
    sockets: usize,
    style: Option<Arc<str>>,
    next_socket: u64,
    maps: maps::Watches,
    changes: Option<mpsc::Sender<()>>,
}

/// The socket's registration and what it has sent.
pub struct Seen {
    board: Arc<Mutex<Board>>,
    socket: u64,
    device: u32,
    map_version: u64,
    list_version: u64,
    player_version: u64,
    result_version: u64,
    versions: [u64; KINDS],
    note: u64,
}

impl Views {
    /// A device has a socket open: another first or last one is an `Ask::Demand`.
    pub fn connected(&self) -> bool {
        lock(&self.0).sockets > 0
    }

    /// Keeps `view` as the newest of its kind (a note goes to its device only) and wakes every socket.
    pub fn publish(&self, view: &View) {
        let json = match view {
            View::Locale { tag, layers, script } => locale_json(tag, layers, *script),
            _ => serde_json::to_string(view).ok(),
        };
        let Some(json) = json else { return };
        let kind = match view {
            View::Hello { .. } => 0,
            View::Theme { .. } => 1,
            View::Locale { .. } => 2,
            View::Library { .. } => 3,
            View::Trainer { .. } => 4,
            View::Values { .. } => 5,
            View::Run { .. } => 6,
            View::Maps { .. } => 7,
            View::Engines { .. } => 8,
            View::MapState { .. } => return log::warn!("a map needs a watch: Views::map_state"),
            View::MapList { .. } | View::MapPlayer { .. } | View::MapResult { .. } => {
                return log::warn!("a watch-specific view needs a watch");
            }
            View::Note { .. } => return log::warn!("a note is for a device: Views::note"),
        };
        let mut board = lock(&self.0);
        if let View::Maps { game, .. } = view {
            if board.slots[kind].json.as_deref() == Some(&*json) {
                return;
            }
            // Another chosen map keeps the watches: each moves to the new scene.
            if board.maps.game != *game || board.slots[kind].json.is_none() {
                board.set_game(*game);
            }
        }
        if let View::Theme { vars, .. } = view {
            board.style = Some(style(vars).into());
        }
        board.slots[kind].set(Some(json.into()));
        board.wake();
    }

    pub fn note(&self, device: u32, text: &str) {
        let Ok(json) = serde_json::to_string(&View::Note { text: text.to_owned() }) else { return };
        let mut board = lock(&self.0);
        board.noted += 1;
        let number = board.noted;
        board.notes.push_back((number, device, json.into()));
        if board.notes.len() > NOTES {
            board.notes.pop_front();
        }
        board.wake();
    }

    /// The device's sockets close, now and at their next connection's first look.
    pub fn close(&self, device: u32) {
        let mut board = lock(&self.0);
        board.closed.push(device);
        board.unwatch(|_, id| id == device);
        board.wake();
    }
}

impl Feed {
    /// A new socket's wake on every change, and what it has seen: every view is new to it, no older note is.
    pub fn watch(&self, device: u32) -> (mpsc::Receiver<()>, Seen) {
        let (sender, receiver) = mpsc::channel(0);
        let mut board = lock(&self.0);
        board.wakes.retain(|wake| !wake.is_closed());
        board.wakes.push(sender);
        board.next_socket += 1;
        board.sockets += 1;
        if board.sockets == 1 {
            board.demand_changed();
        }
        (
            receiver,
            Seen {
                board: self.0.clone(),
                socket: board.next_socket,
                device,
                map_version: 0,
                list_version: 0,
                player_version: 0,
                result_version: 0,
                versions: [0; KINDS],
                note: board.noted,
            },
        )
    }

    /// The newest theme as an HTML `style` attribute's value, escaped.
    pub fn style(&self) -> Option<Arc<str>> {
        lock(&self.0).style.clone()
    }
}

impl Seen {
    /// Unsent views in order; `None` after revocation or shutdown.
    pub fn pending(&mut self) -> Option<Vec<Arc<str>>> {
        let board = lock(&self.board);
        if board.ended(self.device) {
            return None;
        }
        let mut out: Vec<_> = self.versions.iter_mut().zip(&board.slots).filter_map(|(seen, slot)| slot.unseen(seen)).collect();
        if let Some(watcher) = board.maps.sockets.get(&self.socket) {
            // The state names the scene a list is of.
            let slots = [
                (&mut self.map_version, &board.maps.state),
                (&mut self.list_version, &watcher.list),
                (&mut self.player_version, &watcher.player),
                (&mut self.result_version, &watcher.result),
            ];
            out.extend(slots.into_iter().filter_map(|(seen, slot)| slot.unseen(seen)));
        }
        let notes = board.notes.iter().filter(|(number, to, _)| *number > self.note && *to == self.device);
        out.extend(notes.map(|(_, _, json)| json.clone()));
        self.note = board.noted;
        Some(out)
    }
}

/// Only slider movement is replaceable. An action between moves must see the earlier position.
pub fn coalesce(mut burst: Vec<Ask>, slider: impl Fn(u32, u32) -> bool) -> Vec<Ask> {
    let mut later = HashSet::new();
    burst.reverse();
    burst.retain(|ask| match ask {
        Ask::Command { command: Command::Set { sheet, cheat, .. }, .. } if slider(*sheet, *cheat) => later.insert((*sheet, *cheat)),
        Ask::Command { .. } => {
            later.clear();
            true
        }
        _ => true,
    });
    burst.reverse();
    burst
}

fn style(vars: &[(String, String)]) -> String {
    let css: String = vars.iter().map(|(name, value)| format!("{name}:{value};")).collect();
    css.replace('&', "&amp;").replace('"', "&quot;").replace('<', "&lt;")
}

fn locale_json(tag: &str, layers: &[String], script: PanelScript) -> Option<String> {
    let mut view = View::Locale { tag: tag.to_owned(), layers: layers.to_vec(), script };
    let mut dropped = false;
    loop {
        let json = serde_json::to_string(&view).ok()?;
        let View::Locale { layers, .. } = &mut view else { unreachable!() };
        if json.len() < LOCALE_LIMIT || layers.is_empty() {
            if dropped {
                // Warn once per publish when dropping oversized layers, not per dropped layer or socket.
                log::warn!("remote: dropped oversized locale override layer for {tag} (over {LOCALE_LIMIT} bytes)");
            }
            return (json.len() < LOCALE_LIMIT).then_some(json);
        }
        let largest = layers.iter().enumerate().max_by_key(|(_, layer)| layer.len()).map(|(i, _)| i)?;
        layers.remove(largest);
        dropped = true;
    }
}

fn lock(board: &Mutex<Board>) -> MutexGuard<'_, Board> {
    // A panic while holding it left plain data: still usable.
    board.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

impl Board {
    /// The device was revoked, or the server shut down: its sockets close.
    fn ended(&self, device: u32) -> bool {
        self.closed.contains(&device) || self.changes.is_none()
    }

    fn wake(&mut self) {
        // A closed socket's receiver is gone: its sender goes too.
        self.wakes.retain_mut(|wake| !matches!(wake.try_send(()), Err(e) if e.is_disconnected()));
    }
}

#[cfg(test)]
mod tests {
    use futures::{FutureExt, StreamExt};

    use super::*;
    use crate::api::{RunState, Sheet};

    #[test]
    fn a_device_gets_the_newest_of_each_view_and_its_own_new_notes() {
        let (server, views, _) = link();
        let run = |game| View::Run { state: RunState::Idle, game: Some(game), sheet: 1, run: None, since: None, why: None, conflict: None };
        views.note(7, "before");
        let (_wake, mut seen) = server.feed().watch(7);
        views.publish(&run(1));
        views.publish(&View::Trainer { sheet: 1, game: None, trainer: Sheet::None });
        views.publish(&run(2));
        views.note(7, "refused");
        views.note(8, "other");
        let sent = seen.pending().unwrap();
        assert_eq!(sent.len(), 4);
        assert!(sent[0].contains(r#""type":"hello""#) && sent[1].contains(r#""type":"trainer""#));
        assert!(sent[2].contains(r#""game":2"#) && sent[3].contains("refused"));
        assert!(seen.pending().unwrap().is_empty());
        views.close(7);
        assert!(seen.pending().is_none());
    }

    #[test]
    fn a_set_gives_way_to_a_later_set_of_its_cheat_unless_a_command_comes_between() {
        let set = |cheat, value| Ask::Command { device: 1, command: Command::Set { sheet: 1, cheat, value } };
        let burst = vec![set(0, 1.), set(1, 1.), set(0, 2.), Ask::Command { device: 1, command: Command::Reset { sheet: 1 } }, set(0, 3.)];
        let repeated = vec![set(0, 1.), set(1, 5.), set(1, 5.), set(0, 2.)];
        assert_eq!(coalesce(repeated, |_, at| at == 0).len(), 4);
        let kept: Vec<_> = coalesce(burst, |_, _| true)
            .into_iter()
            .map(|ask| match ask {
                Ask::Command { command: Command::Set { cheat, value, .. }, .. } => (cheat, value),
                _ => (9, 0.),
            })
            .collect();
        assert_eq!(kept, [(1, 1.), (0, 2.), (9, 0.), (0, 3.)]);
    }

    #[test]
    fn a_wake_waits_once_however_many_changes() {
        let (server, views, _) = link();
        let (mut wake, _) = server.feed().watch(7);
        views.publish(&View::Library { games: Vec::new() });
        views.publish(&View::Library { games: Vec::new() });
        assert!(wake.try_recv().is_ok() && wake.try_recv().is_err());
        drop(wake);
        drop(server.feed().watch(7));
        assert_eq!(lock(&server.feed.0).wakes.len(), 1);
        views.publish(&View::Library { games: Vec::new() });
        assert!(lock(&server.feed.0).wakes.is_empty());
    }

    #[test]
    fn the_app_hears_of_the_first_socket_and_of_the_last_one_gone() {
        let (server, views, mut asks) = link();
        let mut heard = || matches!(asks.next().now_or_never(), Some(Some(Ask::Demand)));
        assert!(!views.connected() && !heard());
        let (_, first) = server.feed().watch(1);
        assert!(views.connected() && heard());
        let (_, second) = server.feed().watch(2);
        drop(first);
        assert!(views.connected() && !heard());
        drop(second);
        assert!(!views.connected() && heard());
    }

    #[test]
    fn theme_and_locale_are_delivered_right_after_hello_on_connect() {
        let (server, views, _) = link();
        let (_wake, mut seen) = server.feed().watch(7);
        views.publish(&View::Library { games: Vec::new() });
        views.publish(&View::Locale { tag: "ja".into(), layers: Vec::new(), script: PanelScript::Ja });
        views.publish(&View::Theme { fonts: Vec::new(), vars: vec![("--unit".into(), "4px".into())] });
        let sent = seen.pending().unwrap();
        let kinds: Vec<_> = sent.iter().map(|json| serde_json::from_str::<serde_json::Value>(json).unwrap()["type"].clone()).collect();
        assert_eq!(kinds, ["hello", "theme", "locale", "library"]);
    }

    #[test]
    fn a_theme_is_kept_as_an_escaped_style() {
        let (server, views, _) = link();
        assert!(server.feed().style().is_none());
        let font = ("--font".into(), r#""A&B", sans-serif"#.into());
        views.publish(&View::Theme { fonts: Vec::new(), vars: vec![("--unit".into(), "4px".into()), font] });
        assert_eq!(server.feed().style().as_deref(), Some("--unit:4px;--font:&quot;A&amp;B&quot;, sans-serif;"));
    }

    #[test]
    fn an_oversized_locale_layer_is_dropped_to_keep_frame_under_32_kb() {
        let (server, views, _) = link();
        let (_wake, mut seen) = server.feed().watch(7);
        let small = "panel-brand = Custom\n".to_owned();
        let huge = format!("panel-big = {}", "x".repeat(LOCALE_LIMIT));
        views.publish(&View::Locale { tag: "fr".into(), layers: vec![huge, small.clone()], script: PanelScript::Default });
        let sent = seen.pending().unwrap();
        let [_hello, locale] = &sent[..] else { panic!("{} views", sent.len()) };
        assert!(locale.len() < LOCALE_LIMIT);
        let parsed: serde_json::Value = serde_json::from_str(locale).unwrap();
        assert_eq!(parsed["layers"], serde_json::json!([small]));
    }
}
