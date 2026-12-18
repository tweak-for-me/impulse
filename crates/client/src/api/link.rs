//! Between a server and the app: what the server asks (`Ask`), and one board of the views the app publishes,
//! newest only, so a slow device skips to the latest. The app writes it (`Views`), the server reads it (`Feed`).

use std::{
    collections::{HashMap, HashSet, VecDeque},
    sync::{Arc, Mutex, MutexGuard},
};

use futures::{
    SinkExt, Stream,
    channel::{mpsc, oneshot},
};

use super::{Command, MapAction, MapResource, PanelScript, VERSION, View};

mod map;

/// Asks waiting for the app; a full queue holds the asking socket back.
const ASKS: usize = 64;
/// Notes kept until their device reads them.
const NOTES: usize = 16;
/// Kept views, in the order a device needs them: Theme and Locale follow Hello, values name the sheet the trainer view
/// brought. From `MAP` on, a socket gets them only while it watches a map.
const KINDS: usize = 10;
const MAP: usize = 8;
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
    /// A socket starts (`Some`) or ends (`None`) its demand for a game's map. The sockets of one device are told apart.
    MapWatch {
        device: u32,
        socket: u32,
        game: Option<u32>,
    },
    MapAction {
        device: u32,
        socket: u32,
        scene: u32,
        action: MapAction,
    },
    /// One resource of a scene, for a device; `None`: there is none to serve.
    MapGet {
        device: u32,
        scene: u32,
        resource: MapResource,
        reply: oneshot::Sender<Option<Arc<[u8]>>>,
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
    let board = Arc::new(Mutex::new(Board::default()));
    let views = Views(board.clone());
    views.publish(&View::Hello { version: VERSION });
    (ServerSide { asks: sender, feed: Feed(board) }, views, receiver)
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

#[derive(Default)]
struct Board {
    slots: [Slot; KINDS],
    // By number, for one device each.
    notes: VecDeque<(u64, u32, Arc<str>)>,
    noted: u64,
    // Revoked devices: their sockets close.
    closed: Vec<u32>,
    // One per socket; a full one already has a wake waiting.
    wakes: Vec<(u32, mpsc::Sender<()>)>,
    style: Option<Arc<str>>,
    sockets: u32,
    // Sockets that watch a map, by the number of their latest watch.
    watchers: HashMap<u32, u64>,
    watched: u64,
}

/// What a socket has sent.
pub struct Seen {
    versions: [u64; KINDS],
    note: u64,
    socket: u32,
    // The watch the map views sent were for; 0: none.
    watch: u64,
}

impl Views {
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
            View::Map { .. } => 8,
            View::Player { .. } => 9,
            View::Note { .. } => return log::warn!("a note is for a device: Views::note"),
        };
        let mut board = lock(&self.0);
        if let View::Theme { vars } = view {
            board.style = Some(style(vars).into());
        }
        if matches!(view, View::Map { scene: 0, .. }) {
            board.slots[MAP + 1].json = None;
        }
        board.slots[kind].json = Some(json.into());
        board.slots[kind].version += 1;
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
        board.wake();
    }
}

impl Feed {
    /// A new socket's wake on every change, and what it has seen: every view is new to it, no older note is.
    pub fn watch(&self) -> (mpsc::Receiver<()>, Seen) {
        let (sender, receiver) = mpsc::channel(0);
        let mut board = lock(&self.0);
        board.sockets = board.sockets.wrapping_add(1);
        let socket = board.sockets;
        board.forget_closed();
        board.wakes.push((socket, sender));
        (receiver, Seen { versions: [0; KINDS], note: board.noted, socket, watch: 0 })
    }

    /// The newest theme as an HTML `style` attribute's value, escaped.
    pub fn style(&self) -> Option<Arc<str>> {
        lock(&self.0).style.clone()
    }

    /// What `device` has not been sent, in order; `None`: it was revoked.
    pub fn since(&self, device: u32, seen: &mut Seen) -> Option<Vec<Arc<str>>> {
        let board = lock(&self.0);
        if board.closed.contains(&device) {
            return None;
        }
        let watch = board.watchers.get(&seen.socket).copied();
        if watch.unwrap_or(0) != seen.watch {
            // A new watch, or the end of one: the newest map views are new to the socket again.
            seen.watch = watch.unwrap_or(0);
            seen.versions[MAP..].fill(0);
        }
        let mut out = Vec::new();
        for kind in 0..KINDS {
            if kind >= MAP && watch.is_none() {
                continue;
            }
            let slot = &board.slots[kind];
            if seen.versions[kind] != slot.version {
                seen.versions[kind] = slot.version;
                out.extend(slot.json.clone());
            }
        }
        let notes = board.notes.iter().filter(|(number, to, _)| *number > seen.note && *to == device);
        out.extend(notes.map(|(_, _, json)| json.clone()));
        seen.note = board.noted;
        Some(out)
    }
}

/// Only slider movement is replaceable. An action between moves must see the earlier position.
pub fn coalesce(mut burst: Vec<Ask>, slider: impl Fn(u32, u32) -> bool) -> Vec<Ask> {
    let mut later = HashSet::new();
    burst.reverse();
    burst.retain(|ask| match ask {
        Ask::Command { command: Command::Set { sheet, cheat, .. }, .. } if slider(*sheet, *cheat) => later.insert((*sheet, *cheat)),
        Ask::Command { .. } | Ask::MapAction { .. } => {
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
    fn wake(&mut self) {
        // A closed socket's receiver is gone: its sender goes too, and its watch.
        let watchers = &mut self.watchers;
        self.wakes.retain_mut(|(socket, wake)| {
            let gone = matches!(wake.try_send(()), Err(e) if e.is_disconnected());
            if gone {
                watchers.remove(socket);
            }
            !gone
        });
    }

    fn forget_closed(&mut self) {
        let watchers = &mut self.watchers;
        self.wakes.retain(|(socket, wake)| {
            let open = !wake.is_closed();
            if !open {
                watchers.remove(socket);
            }
            open
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::{RunState, Sheet};

    #[test]
    fn a_device_gets_the_newest_of_each_view_and_its_own_new_notes() {
        let (server, views, _) = link();
        let run = |game| View::Run { state: RunState::Idle, game: Some(game), since: None, why: None };
        views.note(7, "before");
        let (_wake, mut seen) = server.feed().watch();
        views.publish(&run(1));
        views.publish(&View::Trainer { sheet: 1, game: None, trainer: Sheet::None });
        views.publish(&run(2));
        views.note(7, "refused");
        views.note(8, "other");
        let sent = server.feed().since(7, &mut seen).unwrap();
        assert_eq!(sent.len(), 4);
        assert!(sent[0].contains(r#""type":"hello""#) && sent[1].contains(r#""type":"trainer""#));
        assert!(sent[2].contains(r#""game":2"#) && sent[3].contains("refused"));
        assert!(server.feed().since(7, &mut seen).unwrap().is_empty());
        views.close(7);
        assert!(server.feed().since(7, &mut seen).is_none());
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
        let (mut wake, _) = server.feed().watch();
        views.publish(&View::Library { games: Vec::new() });
        views.publish(&View::Library { games: Vec::new() });
        assert!(wake.try_recv().is_ok() && wake.try_recv().is_err());
        drop(wake);
        drop(server.feed().watch());
        assert_eq!(lock(&server.feed.0).wakes.len(), 1);
        views.publish(&View::Library { games: Vec::new() });
        assert!(lock(&server.feed.0).wakes.is_empty());
    }

    #[test]
    fn theme_and_locale_are_delivered_right_after_hello_on_connect() {
        let (server, views, _) = link();
        let (_wake, mut seen) = server.feed().watch();
        views.publish(&View::Library { games: Vec::new() });
        views.publish(&View::Locale { tag: "ja".into(), layers: Vec::new(), script: PanelScript::Ja });
        views.publish(&View::Theme { vars: vec![("--unit".into(), "4px".into())] });
        let sent = server.feed().since(1, &mut seen).unwrap();
        let kinds: Vec<_> = sent.iter().map(|json| serde_json::from_str::<serde_json::Value>(json).unwrap()["type"].clone()).collect();
        assert_eq!(kinds, ["hello", "theme", "locale", "library"]);
    }

    #[test]
    fn a_theme_is_kept_as_an_escaped_style() {
        let (server, views, _) = link();
        assert!(server.feed().style().is_none());
        let font = ("--font".into(), r#""A&B", sans-serif"#.into());
        views.publish(&View::Theme { vars: vec![("--unit".into(), "4px".into()), font] });
        assert_eq!(server.feed().style().as_deref(), Some("--unit:4px;--font:&quot;A&amp;B&quot;, sans-serif;"));
    }

    #[test]
    fn an_oversized_locale_layer_is_dropped_to_keep_frame_under_32_kb() {
        let (server, views, _) = link();
        let (_wake, mut seen) = server.feed().watch();
        let small = "panel-brand = Custom\n".to_owned();
        let huge = format!("panel-big = {}", "x".repeat(LOCALE_LIMIT));
        views.publish(&View::Locale { tag: "fr".into(), layers: vec![huge, small.clone()], script: PanelScript::Default });
        let sent = server.feed().since(1, &mut seen).unwrap();
        let [_hello, locale] = &sent[..] else { panic!("{} views", sent.len()) };
        assert!(locale.len() < LOCALE_LIMIT);
        let parsed: serde_json::Value = serde_json::from_str(locale).unwrap();
        assert_eq!(parsed["layers"], serde_json::json!([small]));
    }
}
