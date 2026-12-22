use std::{
    cell::RefCell,
    net::{Ipv4Addr, SocketAddr, TcpListener as StdListener},
};

use async_io::block_on;
use async_net::TcpStream;
use async_tungstenite::{
    client_async,
    tungstenite::{Message, client::IntoClientRequest},
};
use client::api::{Ask, Command, Game, RunState, View, Views, link, map::PAGE_BYTES};
use futures::{
    AsyncReadExt, AsyncWriteExt, Stream, StreamExt,
    future::{Either, select},
    pin_mut,
};

use super::Server;

const TOKEN: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

fn scene_bytes() -> Vec<u8> {
    b"scene ".repeat(PAGE_BYTES / 6 + 400)
}

/// Pairs the code `c0de`, knows `TOKEN` as device 1, keeps the commands and answers each with a library.
async fn app(mut asks: impl Stream<Item = Ask> + Unpin, views: Views, commands: &RefCell<Vec<Command>>) {
    while let Some(ask) = asks.next().await {
        match ask {
            Ask::Pair { code, reply, .. } => drop(reply.send((code == "c0de").then(|| TOKEN.to_owned()))),
            Ask::Device { token, .. } if token == "unanswered" => {}
            Ask::Device { token, reply } => drop(reply.send((token == TOKEN).then_some(1))),
            Ask::Command { command, .. } => {
                commands.borrow_mut().push(command);
                views.publish(&View::Library { games: Vec::new() });
            }
            Ask::Screen { scene, command, .. } => commands.borrow_mut().push(Command::Map { scene, command }),
            Ask::MapAction { watch, scene, request, pin, action } => {
                commands.borrow_mut().push(Command::MapAction { scene, request, pin, action });
                views.map_result(watch, scene, request, true, None);
            }
            Ask::Art { reply, .. } => drop(reply.send(None)),
            Ask::Font { device, id, reply } => {
                assert_eq!(device, 1);
                drop(reply.send((id == 7).then_some(std::borrow::Cow::Borrowed(b"OTTOtest"))));
            }
            Ask::MapDemand => {
                if let Some(demand) = views.map_demand() {
                    let ready =
                        client::api::map::MapStatus::Ready { base: 1, scene: 2, progress: 3, found: String::new(), notes: 0, files: 0 };
                    views.map_state(demand, ready);
                }
            }
            Ask::MapRead { device, scene, resource, reply } => {
                assert!(views.permits(device, scene));
                if matches!(resource, client::api::map::MapResource::Pin(_)) {
                    views.close(device);
                }
                let bytes = match resource {
                    client::api::map::MapResource::Picture { .. } => b"RIFF....WEBP".to_vec(),
                    client::api::map::MapResource::Scene(_) => scene_bytes(),
                    _ => b"{}".to_vec(),
                };
                drop(reply.send(Ok(bytes.into())));
            }
        }
    }
}

/// Runs `test` against a server on loopback and an `app`.
fn with_server(test: impl AsyncFnOnce(SocketAddr, &Views, &RefCell<Vec<Command>>)) {
    let server = Server::over(StdListener::bind("127.0.0.1:0").unwrap()).unwrap();
    let address = server.address();
    let (server_side, views, asks) = link();
    let commands = RefCell::new(Vec::new());
    block_on(async {
        let (serve, app) = (server.serve(server_side), app(asks, views.clone(), &commands));
        let test = test(address, &views, &commands);
        pin_mut!(serve, app, test);
        if let Either::Right(_) = select(test, select(serve, app)).await {
            panic!("the server or the app stopped first");
        }
    });
}

async fn http(address: SocketAddr, request: &str) -> String {
    String::from_utf8(response(address, request).await).unwrap()
}

async fn response(address: SocketAddr, request: &str) -> Vec<u8> {
    let mut stream = TcpStream::connect(address).await.unwrap();
    stream.write_all(request.as_bytes()).await.unwrap();
    let mut answer = Vec::new();
    stream.read_to_end(&mut answer).await.unwrap();
    answer
}

fn split(bytes: &[u8]) -> (&str, &[u8]) {
    let end = bytes.windows(4).position(|w| w == b"\r\n\r\n").unwrap() + 4;
    let (head, body) = bytes.split_at(end);
    (std::str::from_utf8(head).unwrap(), body)
}

fn pair(address: SocketAddr, origin: &str, code: &str) -> String {
    format!("POST /pair HTTP/1.1\r\nHost: {address}\r\nOrigin: {origin}\r\nContent-Length: {}\r\n\r\n{code}", code.len())
}

#[test]
fn pairing_needs_the_host_the_origin_and_the_code() {
    with_server(async |address, _, _| {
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
    with_server(async |address, views, commands| {
        views.publish(&View::Run { state: RunState::Live, game: Some(3), sheet: 2, run: Some(5), since: None, why: None, conflict: None });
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
        socket.send(Message::text(r#"{ "type": "stop", "run": 5 }"#)).await.unwrap();
        assert!(socket.next().await.unwrap().unwrap().to_text().unwrap().contains("library"));
        assert_eq!(commands.borrow().as_slice(), [Command::Stop { run: 5 }]);
        views.close(1);
        assert!(matches!(socket.next().await, Some(Ok(Message::Close(_))) | None));
    });
}

#[test]
fn a_library_of_any_size_arrives_and_the_socket_stays() {
    with_server(async |address, views, commands| {
        let game = |game| Game {
            game,
            name: "A long title of a game ".repeat(4),
            favorite: false,
            open: false,
            live: false,
            hidden: false,
            blocked: None,
            art: true,
        };
        views.publish(&View::Library { games: (0..12_000).map(game).collect() });
        let mut request = format!("ws://{address}/ws").into_client_request().unwrap();
        request.headers_mut().insert("Origin", format!("http://{address}").parse().unwrap());
        request.headers_mut().insert("Cookie", format!("impulse={TOKEN}").parse().unwrap());
        let (mut socket, _) = client_async(request, TcpStream::connect(address).await.unwrap()).await.unwrap();
        assert!(socket.next().await.unwrap().unwrap().to_text().unwrap().contains("hello"));
        let library = socket.next().await.unwrap().unwrap();
        assert!(library.len() > 1 << 20 && library.to_text().unwrap().contains(r#""game":11999"#));
        socket.send(Message::text(r#"{ "type": "stop", "run": 5 }"#)).await.unwrap();
        assert!(socket.next().await.unwrap().unwrap().to_text().unwrap().contains("library"));
        assert_eq!(commands.borrow().as_slice(), [Command::Stop { run: 5 }]);
    });
}

#[test]
fn private_reads_need_a_paired_watching_socket_and_the_current_revision() {
    with_server(async |address, views, commands| {
        views.publish(&View::Maps { game: Some(0), maps: Vec::new(), chosen: 0 });
        let get =
            |suffix: &str, token: &str| format!("GET /api/map/{suffix} HTTP/1.1\r\nHost: {address}\r\nCookie: impulse={token}\r\n\r\n");
        let scene = get("2/scene/0", TOKEN);
        assert!(http(address, &scene).await.starts_with("HTTP/1.1 410"));
        let mut request = format!("ws://{address}/ws").into_client_request().unwrap();
        request.headers_mut().insert("Origin", format!("http://{address}").parse().unwrap());
        request.headers_mut().insert("Cookie", format!("impulse={TOKEN}").parse().unwrap());
        let (mut socket, _) = client_async(request, TcpStream::connect(address).await.unwrap()).await.unwrap();
        for kind in ["hello", "maps"] {
            assert!(socket.next().await.unwrap().unwrap().to_text().unwrap().contains(kind));
        }
        socket.send(Message::text(r#"{"type":"watch_map","game":0}"#)).await.unwrap();
        assert!(socket.next().await.unwrap().unwrap().to_text().unwrap().contains("map_state"));
        assert!(commands.borrow().is_empty());
        let data = scene_bytes();
        let (first, tail) = data.split_at(PAGE_BYTES);
        let first_page = response(address, &scene).await;
        let (headers, body) = split(&first_page);
        assert!(headers.starts_with("HTTP/1.1 200") && body == first);
        assert!(headers.contains("Cache-Control: no-store") && headers.contains("X-Map-Pages: 2\r\n"));
        assert!(headers.contains(&format!("X-Map-Bytes: {}\r\n", data.len())));
        assert!(headers.contains("X-Content-Type-Options: nosniff"));
        assert!(http(address, &get("2/pin/0", "bad")).await.starts_with("HTTP/1.1 401"));
        assert!(http(address, &get("2/pin/0", "unanswered")).await.starts_with("HTTP/1.1 503"));
        for gone in ["2/progress/3", "2/media/0/0/preview", "2/media/0/0/full", "2/media/0/1/clip/1"] {
            assert!(http(address, &get(gone, TOKEN)).await.starts_with("HTTP/1.1 404"), "{gone}");
        }
        assert!(http(address, &get("1/pin/0", TOKEN)).await.starts_with("HTTP/1.1 410"));
        let head = format!("HEAD /api/map/2/pin/0 HTTP/1.1\r\nHost: {address}\r\nCookie: impulse={TOKEN}\r\n\r\n");
        assert!(http(address, &head).await.starts_with("HTTP/1.1 404"), "HEAD is not served");
        let ranged = format!("GET /api/map/2/scene/0 HTTP/1.1\r\nHost: {address}\r\nCookie: impulse={TOKEN}\r\nRange: bytes=0-1\r\n\r\n");
        let ranged = response(address, &ranged).await;
        let (headers, body) = split(&ranged);
        assert!(headers.starts_with("HTTP/1.1 200") && !headers.contains("Content-Range") && body == first);
        let page = |token: &str, extra: &str| {
            format!("GET /api/map/2/scene/1 HTTP/1.1\r\nHost: {address}\r\nCookie: impulse={token}\r\n{extra}\r\n")
        };
        let last_page = response(address, &page(TOKEN, "Accept-Encoding: gzip\r\nX-Map-Gzip: 1\r\n")).await;
        let (head, packed) = split(&last_page);
        assert!(head.contains("Content-Encoding: gzip\r\n") && head.contains(&format!("Content-Length: {}\r\n", packed.len())));
        assert!(head.contains("Cache-Control: no-store") && packed.len() < tail.len());
        let mut plain = Vec::new();
        std::io::Read::read_to_end(&mut flate2::read::GzDecoder::new(packed), &mut plain).unwrap();
        assert_eq!(plain, tail);
        // Old readers, refused codings and strangers never get a packed page.
        for extra in ["Accept-Encoding: gzip\r\n", "Accept-Encoding: gzip;q=0\r\nX-Map-Gzip: 1\r\n", "X-Map-Gzip: 1\r\n"] {
            let identity = response(address, &page(TOKEN, extra)).await;
            let (head, body) = split(&identity);
            assert!(!head.contains("Content-Encoding") && body == tail, "{extra}");
        }
        let neither = http(address, &page(TOKEN, "Accept-Encoding: *;q=0\r\nX-Map-Gzip: 1\r\n")).await;
        assert!(neither.starts_with("HTTP/1.1 406"));
        let stranger = http(address, &page("bad", "Accept-Encoding: gzip\r\nX-Map-Gzip: 1\r\n")).await;
        assert!(stranger.starts_with("HTTP/1.1 401") && !stranger.contains("Content-Encoding"));
        let mut photo = TcpStream::connect(address).await.unwrap();
        photo.write_all(get("2/media/0/0", TOKEN).as_bytes()).await.unwrap();
        photo.shutdown(std::net::Shutdown::Write).unwrap();
        let mut response = String::new();
        photo.read_to_string(&mut response).await.unwrap();
        assert!(response.starts_with("HTTP/1.1 200") && response.ends_with("RIFF....WEBP"));
        socket.send(Message::text(r#"{"type":"prepare_clip","scene":2,"clip":null}"#)).await.unwrap();
        let screen = r#"{"type":"map","scene":2,"command":{"type":"teleport_only","on":true}}"#;
        socket.send(Message::text(screen)).await.unwrap();
        socket.send(Message::text(r#"{"type":"watch_map","game":null}"#)).await.unwrap();
        socket.send(Message::text(screen)).await.unwrap();
        socket.send(Message::text(r#"{"type":"favorite","game":0}"#)).await.unwrap();
        assert!(socket.next().await.unwrap().unwrap().to_text().unwrap().contains("library"));
        let command = client::api::map::MapCommand::TeleportOnly { on: true };
        assert_eq!(*commands.borrow(), [Command::Map { scene: 2, command }, Command::Favorite { game: 0 }], "a screen needs a watch");
        assert!(http(address, &scene).await.starts_with("HTTP/1.1 410"));
        socket.send(Message::text(r#"{"type":"watch_map","game":0}"#)).await.unwrap();
        assert!(socket.next().await.unwrap().unwrap().to_text().unwrap().contains("map_state"));
        // The app revokes the device between admission and the pin reply.
        assert!(http(address, &get("2/pin/0", TOKEN)).await.is_empty());
    });
}

#[test]
fn only_paired_devices_get_a_theme_font_by_handle() {
    with_server(async |address, _, _| {
        let get = |id: &str, token: &str| format!("GET /api/fonts/{id} HTTP/1.1\r\nHost: {address}\r\nCookie: impulse={token}\r\n\r\n");
        assert!(http(address, &get("7", "bad")).await.starts_with("HTTP/1.1 401"));
        for id in ["8", "+7", "7/", "other.ttf", "7?name=a"] {
            assert!(http(address, &get(id, TOKEN)).await.starts_with("HTTP/1.1 404"));
        }
        let response = http(address, &get("7", TOKEN)).await;
        assert!(response.starts_with("HTTP/1.1 200") && response.ends_with("OTTOtest"));
        assert!(response.contains("Content-Type: font/otf") && response.contains("Cache-Control: no-store"));
    });
}

#[test]
fn a_paired_device_gets_the_page_in_the_theme() {
    with_server(async |address, views, _| {
        views.publish(&View::Theme { vars: vec![("--unit".into(), "4px".into())], fonts: Vec::new() });
        let get = |cookie: &str| format!("GET / HTTP/1.1\r\nHost: {address}\r\nCookie: impulse={cookie}\r\n\r\n");
        let (paired, stranger) = (http(address, &get(TOKEN)).await, http(address, &get("f")).await);
        assert!(!stranger.contains("--unit"));
        // A build without the panel answers 503 to both.
        assert!(paired.starts_with("HTTP/1.1 503") || paired.contains(r#"<html style="--unit:4px;""#), "{paired}");
    });
}

#[test]
fn the_built_panel_serves_one_bundle_as_gzip_or_identity() {
    use std::io::Read;

    with_server(async |address, _, _| {
        let page = http(address, &format!("GET / HTTP/1.1\r\nHost: {address}\r\nAccept-Encoding: gzip\r\n\r\n")).await;
        if page.starts_with("HTTP/1.1 503") {
            assert!(!std::path::Path::new("../../web/panel/dist/index.html").exists());
            return;
        }
        assert!(!page.contains("Content-Encoding"));
        let script = page.split_once("src=\"./").unwrap().1.split('"').next().unwrap();
        let get = |encoding: &str| format!("GET /{script}?v=1 HTTP/1.1\r\nHost: {address}\r\nAccept-Encoding: {encoding}\r\n\r\n");
        let packed = response(address, &get("gzip, deflate")).await;
        let (head, bytes) = split(&packed);
        assert!(head.contains("Content-Encoding: gzip\r\n") && head.contains("Vary: Accept-Encoding\r\n"));
        assert!(head.contains("Content-Type: text/javascript\r\n") && head.contains("immutable"));
        assert!(head.contains(&format!("Content-Length: {}\r\n", bytes.len())));
        let mut js = String::new();
        flate2::read::GzDecoder::new(bytes).read_to_string(&mut js).unwrap();
        let plain = http(address, &get("gzip;q=0, *")).await;
        let (head, body) = plain.split_once("\r\n\r\n").unwrap();
        assert!(head.contains("Vary: Accept-Encoding") && !head.contains("Content-Encoding"));
        assert!(head.contains(&format!("Content-Length: {}\r\n", js.len())));
        assert!(bytes.len() < body.len() && js == body);
        assert!(http(address, &get("*;q=0")).await.starts_with("HTTP/1.1 406"));
    });
}

#[test]
fn a_chosen_address_is_the_one_served() {
    let server = Server::bind(Some(Ipv4Addr::LOCALHOST)).unwrap();
    assert_eq!(server.address().ip(), Ipv4Addr::LOCALHOST);
}
