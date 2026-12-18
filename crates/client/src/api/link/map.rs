//! A socket's map: the commands that carry its identity, and the map views only a watching socket is sent.

use super::{Ask, Command, Seen, Views, lock};

impl Ask {
    /// A socket's command as the app's ask. The map's commands name the socket, so one tab's release leaves another
    /// tab's watch alone; the rest name the device only.
    pub fn from_socket(device: u32, socket: u32, command: Command) -> Self {
        match command {
            Command::WatchMap { game } => Ask::MapWatch { device, socket, game },
            Command::Map { scene, action } => Ask::MapAction { device, socket, scene, action },
            command => Ask::Command { device, command },
        }
    }
}

impl Seen {
    /// The socket's number, unique among this link's sockets.
    pub fn socket(&self) -> u32 {
        self.socket
    }
}

impl Views {
    /// Starts or ends the map views for `socket`. A watch, even a repeated one, sends the newest `Map` and `Player` at
    /// once; an ended one sends nothing more, however late a publish is.
    pub fn watch_map(&self, socket: u32, watch: bool) {
        let mut board = lock(&self.0);
        if !watch {
            board.watchers.remove(&socket);
            return;
        }
        board.watched += 1;
        let number = board.watched;
        board.watchers.insert(socket, number);
        board.wake();
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::api::{View, link};

    fn map(progress: u32) -> View {
        View::Map { game: 1, base: 2, scene: 2, progress, error: None }
    }

    fn kinds(sent: &[Arc<str>]) -> Vec<String> {
        let kind = |json: &Arc<str>| serde_json::from_str::<serde_json::Value>(json).unwrap()["type"].as_str().unwrap().to_owned();
        sent.iter().map(kind).collect()
    }

    #[test]
    fn a_socket_gets_the_map_only_while_it_watches_and_the_newest_at_each_watch() {
        let (server, views, _) = link();
        let ((_a, mut a), (_b, mut b)) = (server.feed().watch(), server.feed().watch());
        assert_ne!(a.socket(), b.socket());
        views.publish(&View::Maps { game: Some(1) });
        views.publish(&map(1));
        assert_eq!(kinds(&server.feed().since(1, &mut a).unwrap()), ["hello", "maps"]);
        views.watch_map(a.socket(), true);
        views.publish(&map(2));
        let sent = server.feed().since(1, &mut a).unwrap();
        assert_eq!(kinds(&sent), ["map"]);
        assert!(sent[0].contains(r#""progress":2"#));
        assert_eq!(kinds(&server.feed().since(1, &mut b).unwrap()), ["hello", "maps"]);
        assert!(server.feed().since(1, &mut a).unwrap().is_empty());
        // A rewatch on the same socket sends the newest again, though nothing changed.
        views.watch_map(a.socket(), true);
        assert_eq!(kinds(&server.feed().since(1, &mut a).unwrap()), ["map"]);
        views.watch_map(a.socket(), false);
        views.publish(&map(3));
        assert!(server.feed().since(1, &mut a).unwrap().is_empty());
        views.watch_map(a.socket(), true);
        let sent = server.feed().since(1, &mut a).unwrap();
        assert!(sent.len() == 1 && sent[0].contains(r#""progress":3"#));
    }

    #[test]
    fn a_new_watcher_never_receives_the_previous_maps_player() {
        let (server, views, _) = link();
        let (_wake, mut seen) = server.feed().watch();
        views.publish(&View::Player {
            game: 1,
            scene: 2,
            run: Some(1),
            at: Some((0.5, 0.5)),
            heading: None,
            fresh: false,
            target: None,
            distance: None,
            teleport: false,
            tracking: true,
            height: true,
            shot: false,
            busy: false,
        });
        views.publish(&View::Map { game: 3, base: 0, scene: 0, progress: 0, error: None });
        views.watch_map(seen.socket(), true);
        assert_eq!(kinds(&server.feed().since(1, &mut seen).unwrap()), ["hello", "map"]);
    }

    #[test]
    fn a_watch_wakes_the_sockets() {
        let (server, views, _) = link();
        let (mut wake, seen) = server.feed().watch();
        assert!(wake.try_recv().is_err());
        views.watch_map(seen.socket(), true);
        assert!(wake.try_recv().is_ok());
    }

    #[test]
    fn a_watch_command_names_its_socket_and_another_command_only_its_device() {
        let watch = Ask::from_socket(4, 9, Command::WatchMap { game: Some(3) });
        assert!(matches!(watch, Ask::MapWatch { device: 4, socket: 9, game: Some(3) }));
        let stop = Ask::from_socket(4, 9, Command::Stop { game: 3 });
        assert!(matches!(stop, Ask::Command { device: 4, command: Command::Stop { game: 3 } }));
    }
}
