use std::{
    cell::RefCell,
    net::{Ipv4Addr, SocketAddr, TcpListener as StdListener},
    sync::Arc,
    time::Duration,
};

use async_io::{Timer, block_on};
use async_net::TcpStream;
use async_tungstenite::{
    WebSocketStream, client_async,
    tungstenite::{Message, client::IntoClientRequest},
};
use client::api::{Ask, Command, MapAction, MapResource, RunState, View, Views, link};
use futures::{
    AsyncReadExt, AsyncWriteExt, Stream, StreamExt,
    future::{Either, select},
    pin_mut,
};

use super::Server;

const TOKEN: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

/// What the app was told about maps: `(socket, game)` of each watch, and each action's scene.
#[derive(Default)]
struct Maps {
    watches: Vec<(u32, Option<u32>)>,
    actions: Vec<(u32, u32)>,
}

/// Pairs the code `c0de`, knows `TOKEN` as device 1, keeps the commands and answers each with a library. A map's scene
/// 1 has a scene, a pin and a tile; the rest has nothing.
async fn app(mut asks: impl Stream<Item = Ask> + Unpin, views: Views, commands: &RefCell<Vec<Command>>, maps: &RefCell<Maps>) {
    while let Some(ask) = asks.next().await {
        match ask {
            Ask::Pair { code, reply, .. } => drop(reply.send((code == "c0de").then(|| TOKEN.to_owned()))),
            Ask::Device { token, reply } => drop(reply.send((token == TOKEN).then_some(1))),
            Ask::Command { command, .. } => {
                commands.borrow_mut().push(command);
                views.publish(&View::Library { games: Vec::new() });
            }
            Ask::MapWatch { device, socket, game } => {
                assert_eq!(device, 1);
                maps.borrow_mut().watches.push((socket, game));
                views.watch_map(socket, game.is_some());
            }
            Ask::MapAction { socket, scene, action, .. } => {
                assert!(matches!(action, MapAction::Found { .. }));
                maps.borrow_mut().actions.push((socket, scene));
            }
            Ask::MapGet { device, scene, resource, reply } => {
                assert_eq!(device, 1);
                let bytes: Option<&[u8]> = match (scene, resource) {
                    (1, MapResource::Scene) => Some(b"{}"),
                    (1, MapResource::Pin(1)) => Some(b"<svg/>"),
                    (1, MapResource::Tile { z: 0, .. }) => Some(b"\x89PNG\r\n"),
                    (1, MapResource::Icon(_)) => Some(b"GIF89a"),
                    _ => None,
                };
                drop(reply.send(bytes.map(Arc::from)));
            }
            Ask::Art { reply, .. } => drop(reply.send(None)),
        }
    }
}

/// Runs `test` against a server on loopback and an `app`.
fn with_server(test: impl AsyncFnOnce(SocketAddr, &Views, &RefCell<Vec<Command>>, &RefCell<Maps>)) {
    let server = Server::over(StdListener::bind("127.0.0.1:0").unwrap()).unwrap();
    let address = server.address();
    let (server_side, views, asks) = link();
    let (commands, maps) = (RefCell::new(Vec::new()), RefCell::default());
    block_on(async {
        let (serve, app) = (server.serve(server_side), app(asks, views.clone(), &commands, &maps));
        let test = test(address, &views, &commands, &maps);
        pin_mut!(serve, app, test);
        if let Either::Right(_) = select(test, select(serve, app)).await {
            panic!("the server or the app stopped first");
        }
    });
}

async fn http(address: SocketAddr, request: &str) -> String {
    let mut stream = TcpStream::connect(address).await.unwrap();
    stream.write_all(request.as_bytes()).await.unwrap();
    let mut answer = Vec::new();
    stream.read_to_end(&mut answer).await.unwrap();
    String::from_utf8_lossy(&answer).into_owned()
}

fn pair(address: SocketAddr, origin: &str, code: &str) -> String {
    format!("POST /pair HTTP/1.1\r\nHost: {address}\r\nOrigin: {origin}\r\nContent-Length: {}\r\n\r\n{code}", code.len())
}

#[test]
fn pairing_needs_the_host_the_origin_and_the_code() {
    with_server(async |address, _, _, _| {
        let origin = format!("http://{address}");
        assert!(http(address, "GET / HTTP/1.1\r\nHost: evil.example\r\n\r\n").await.starts_with("HTTP/1.1 421"));
        assert!(http(address, &format!("GET / HTTP/1.1\r\nHost: {address}\r\nHost: {address}\r\n\r\n")).await.is_empty());
        assert!(http(address, &pair(address, "http://evil.example", "c0de")).await.starts_with("HTTP/1.1 403"));
        assert!(http(address, &pair(address, &origin, "bad")).await.starts_with("HTTP/1.1 403"));
        let paired = http(address, &pair(address, &origin, "c0de")).await;
        assert!(paired.starts_with("HTTP/1.1 200"), "{paired}");
        assert!(paired.contains(&format!("Set-Cookie: impulse={TOKEN}; HttpOnly; SameSite=Strict")));
    });
}

#[test]
fn a_paired_socket_gets_the_views_sends_commands_and_ends_on_revoke() {
    with_server(async |address, views, commands, _| {
        views.publish(&View::Run { state: RunState::Live, game: Some(3), since: None, why: None });
        let socket = async |cookie: &str| {
            let mut request = format!("ws://{address}/ws").into_client_request().unwrap();
            request.headers_mut().insert("Origin", format!("http://{address}").parse().unwrap());
            request.headers_mut().insert("Cookie", format!("impulse={cookie}").parse().unwrap());
            client_async(request, TcpStream::connect(address).await.unwrap()).await.map(|(socket, _)| socket)
        };
        assert!(socket(&"f".repeat(64)).await.is_err());
        let mut socket = socket(TOKEN).await.unwrap();
        for kind in [r#""type":"hello""#, r#""type":"run""#] {
            assert!(socket.next().await.unwrap().unwrap().to_text().unwrap().contains(kind));
        }
        socket.send(Message::text(r#"{ "type": "stop", "game": 3 }"#)).await.unwrap();
        assert!(socket.next().await.unwrap().unwrap().to_text().unwrap().contains("library"));
        assert_eq!(commands.borrow().as_slice(), [Command::Stop { game: 3 }]);
        views.close(1);
        assert!(matches!(socket.next().await, Some(Ok(Message::Close(_))) | None));
    });
}

#[test]
fn a_paired_device_gets_the_page_in_the_theme() {
    with_server(async |address, views, _, _| {
        views.publish(&View::Theme { vars: vec![("--unit".into(), "4px".into())] });
        let get = |cookie: &str| format!("GET / HTTP/1.1\r\nHost: {address}\r\nCookie: impulse={cookie}\r\n\r\n");
        let (paired, stranger) = (http(address, &get(TOKEN)).await, http(address, &get("f")).await);
        assert!(!stranger.contains("--unit"));
        // A build without the panel answers 503 to both.
        assert!(paired.starts_with("HTTP/1.1 503") || paired.contains(r#"<html style="--unit:4px;""#), "{paired}");
    });
}

#[test]
fn a_chosen_address_is_the_one_served() {
    let server = Server::bind(Some(Ipv4Addr::LOCALHOST)).unwrap();
    assert_eq!(server.address().ip(), Ipv4Addr::LOCALHOST);
}

async fn socket(address: SocketAddr) -> WebSocketStream<TcpStream> {
    let mut request = format!("ws://{address}/ws").into_client_request().unwrap();
    request.headers_mut().insert("Origin", format!("http://{address}").parse().unwrap());
    request.headers_mut().insert("Cookie", format!("impulse={TOKEN}").parse().unwrap());
    client_async(request, TcpStream::connect(address).await.unwrap()).await.unwrap().0
}

async fn kinds(socket: &mut WebSocketStream<TcpStream>, count: usize) -> Vec<String> {
    let mut kinds = Vec::new();
    while kinds.len() < count {
        let text = socket.next().await.unwrap().unwrap().into_text().unwrap();
        kinds.push(serde_json::from_str::<serde_json::Value>(text.as_str()).unwrap()["type"].as_str().unwrap().to_owned());
    }
    kinds
}

async fn until(mut done: impl FnMut() -> bool) {
    for _ in 0..200 {
        if done() {
            return;
        }
        Timer::after(Duration::from_millis(10)).await;
    }
    panic!("the app was not told in time");
}

#[test]
fn a_map_watch_is_for_its_socket_and_released_when_the_socket_ends() {
    with_server(async |address, views, _, maps| {
        views.publish(&View::Map { game: 1, base: 2, scene: 2, progress: 3, error: None });
        let (mut one, mut two) = (socket(address).await, socket(address).await);
        assert_eq!(kinds(&mut one, 1).await, ["hello"]);
        assert_eq!(kinds(&mut two, 1).await, ["hello"]);
        one.send(Message::text(r#"{ "type": "watch_map", "game": 1 }"#)).await.unwrap();
        // Only the watcher is sent the map.
        assert_eq!(kinds(&mut one, 1).await, ["map"]);
        one.send(Message::text(r#"{ "type": "map", "scene": 2, "action": { "type": "found", "pin": 5, "on": true } }"#)).await.unwrap();
        until(|| maps.borrow().actions.len() == 1).await;
        let (socket_one, scene) = maps.borrow().actions[0];
        assert_eq!(scene, 2);
        two.send(Message::text(r#"{ "type": "watch_map", "game": 1 }"#)).await.unwrap();
        assert_eq!(kinds(&mut two, 1).await, ["map"]);
        let socket_two = maps.borrow().watches[1].0;
        assert_ne!(socket_one, socket_two);
        drop(one);
        until(|| maps.borrow().watches.contains(&(socket_one, None))).await;
        assert!(!maps.borrow().watches.contains(&(socket_two, None)));
        two.send(Message::text(r#"{ "type": "watch_map", "game": null }"#)).await.unwrap();
        until(|| maps.borrow().watches.contains(&(socket_two, None))).await;
        drop(two);
        // An ended watch is not released again.
        Timer::after(Duration::from_millis(100)).await;
        assert_eq!(maps.borrow().watches.iter().filter(|watch| **watch == (socket_two, None)).count(), 1);
    });
}

#[test]
fn a_watching_socket_ended_by_revoke_is_released() {
    with_server(async |address, views, _, maps| {
        let mut socket = socket(address).await;
        socket.send(Message::text(r#"{ "type": "watch_map", "game": 1 }"#)).await.unwrap();
        until(|| !maps.borrow().watches.is_empty()).await;
        views.close(1);
        let id = maps.borrow().watches[0].0;
        until(|| maps.borrow().watches.contains(&(id, None))).await;
    });
}

#[test]
fn a_map_resource_needs_the_cookie_and_is_served_by_its_kind() {
    with_server(async |address, _, _, _| {
        let get = |path: &str, cookie: &str| format!("GET {path} HTTP/1.1\r\nHost: {address}\r\nCookie: impulse={cookie}\r\n\r\n");
        let scene = http(address, &get("/map/1/scene", TOKEN)).await;
        assert!(scene.starts_with("HTTP/1.1 200") && scene.contains("Content-Type: application/json"), "{scene}");
        assert!(scene.contains("Cache-Control: no-store") && scene.ends_with("{}"));
        let tile = http(address, &get("/map/1/tile/0/0/0/0", TOKEN)).await;
        assert!(tile.starts_with("HTTP/1.1 200") && tile.contains("Content-Type: image/png"), "{tile}");
        assert!(http(address, &get("/map/1/scene", "f")).await.starts_with("HTTP/1.1 401"));
        assert!(http(address, &get("/map/1/scene/1", "f")).await.starts_with("HTTP/1.1 401"));
        assert!(http(address, &get("/map/1/scene/1", TOKEN)).await.starts_with("HTTP/1.1 404"));
        assert!(http(address, "GET /map/1/scene HTTP/1.1\r\nHost: evil.example\r\n\r\n").await.starts_with("HTTP/1.1 421"));
        assert!(http(address, &get("/map/2/scene", TOKEN)).await.starts_with("HTTP/1.1 404"));
        assert!(http(address, &get("/map/1/scene/../x", TOKEN)).await.starts_with("HTTP/1.1 404"));
        // An icon that is not a known raster is not passed on.
        assert!(http(address, &get("/map/1/icon/1", TOKEN)).await.starts_with("HTTP/1.1 502"));
        let upload = format!("GET /map/1/scene HTTP/1.1\r\nHost: {address}\r\nCookie: impulse={TOKEN}\r\nContent-Length: 2\r\n\r\n{{}}");
        assert!(http(address, &upload).await.starts_with("HTTP/1.1 400"));
        assert!(
            http(address, &format!("POST /map/1/scene HTTP/1.1\r\nHost: {address}\r\nContent-Length: 0\r\n\r\n"))
                .await
                .starts_with("HTTP/1.1 404")
        );
    });
}
