//! The WebSocket of a device: the library's handshake over the bytes already read, then views out and commands in.

use std::{
    io, mem,
    pin::Pin,
    task::{Context, Poll},
    time::{Duration, Instant},
};

use async_io::Timer;
use async_net::TcpStream;
use async_tungstenite::{
    WebSocketStream, accept_async_with_config,
    tungstenite::{Message, protocol::WebSocketConfig},
};
use client::api::{Ask, Command, Seen, ServerSide};
use futures::{AsyncRead, AsyncWrite, FutureExt, StreamExt, select};

use crate::within;

const MESSAGE: usize = 64 * 1024;
const FRAME: usize = 16 * 1024;
/// Unsent bytes a socket may hold before it ends. A view is one frame, and one that does not fit never arrives: a library
/// of 10,000 games takes over 1 MiB. Views go out one at a time, so more is held only for a view that large.
const WRITTEN: usize = 16 << 20;
/// A socket silent for two pings is a phone gone without closing it.
const PING: Duration = Duration::from_secs(30);

/// Serves `device`'s socket until it closes, stalls or the device is revoked.
pub async fn serve(stream: TcpStream, read: Vec<u8>, device: u32, side: &ServerSide) {
    let config = WebSocketConfig::default().max_message_size(Some(MESSAGE)).max_frame_size(Some(FRAME)).max_write_buffer_size(WRITTEN);
    let Some(Ok(mut socket)) = within(accept_async_with_config(Replay { read, at: 0, stream }, Some(config))).await else {
        return;
    };
    let (mut wake, mut seen) = side.feed().watch(device);
    let (mut ping, mut heard) = (Timer::interval(PING), Instant::now());
    // The first look sends every view.
    let mut look = true;
    loop {
        if mem::take(&mut look) {
            let Some(views) = seen.pending() else { break };
            for json in views {
                if !sent(&mut socket, Message::text(json.as_ref())).await {
                    return;
                }
            }
        }
        select! {
            message = socket.next().fuse() => {
                heard = Instant::now();
                match message {
                    Some(Ok(Message::Text(text))) => match run(text.as_str(), device, &mut seen, side).await {
                        Some(again) => look = again,
                        None => break,
                    },
                    // The next read sends the library's reply.
                    Some(Ok(Message::Close(_))) => {
                        drop(seen);
                        return drop(within(socket.next()).await);
                    }
                    Some(Ok(_)) => {}
                    Some(Err(_)) | None => break,
                }
            }
            woken = wake.next() => match woken {
                Some(()) => look = true,
                None => break,
            },
            _ = ping.next().fuse() => {
                if heard.elapsed() > 2 * PING || !sent(&mut socket, Message::Ping(Default::default())).await {
                    return;
                }
            }
        }
    }
    drop(seen);
    let _ = within(socket.close(None)).await;
}

/// Runs the command in `text`; whether the views are looked at again now. `None`: the app stalled on it.
async fn run(text: &str, device: u32, seen: &mut Seen, side: &ServerSide) -> Option<bool> {
    let Ok(command) = serde_json::from_str(text) else {
        // Not the error, which quotes the message.
        log::debug!("remote: a command that does not read");
        return Some(false);
    };
    // A map just asked for is sent now.
    let look = matches!(command, Command::WatchMap { .. });
    let Some(ask) = asked(command, device, seen) else { return Some(look) };
    // One command at a time: a stalled app ends the socket.
    (within(side.ask(ask)).await == Some(true)).then_some(look)
}

/// What `command` asks of the app; the map's go by the socket's own watch, and end there without one.
fn asked(command: Command, device: u32, seen: &mut Seen) -> Option<Ask> {
    match command {
        Command::WatchMap { game } => seen.watch_map(game),
        Command::MapActive { scene, on } => seen.map_active(scene, on),
        Command::Map { scene, command } => return seen.screen(scene, command),
        Command::MapAction { scene, request, pin, action } => return seen.map_action(scene, request, pin, action),
        command => return Some(Ask::Command { device, command }),
    }
    None
}

/// A phone that stops reading is let go.
async fn sent(socket: &mut WebSocketStream<Replay>, message: Message) -> bool {
    matches!(within(socket.send(message)).await, Some(Ok(())))
}

/// The connection, with the bytes already read in front.
struct Replay {
    read: Vec<u8>,
    at: usize,
    stream: TcpStream,
}

impl AsyncRead for Replay {
    fn poll_read(mut self: Pin<&mut Self>, cx: &mut Context<'_>, buf: &mut [u8]) -> Poll<io::Result<usize>> {
        if self.at < self.read.len() {
            let count = buf.len().min(self.read.len() - self.at);
            buf[..count].copy_from_slice(&self.read[self.at..self.at + count]);
            self.at += count;
            return Poll::Ready(Ok(count));
        }
        Pin::new(&mut self.stream).poll_read(cx, buf)
    }
}

impl AsyncWrite for Replay {
    fn poll_write(mut self: Pin<&mut Self>, cx: &mut Context<'_>, buf: &[u8]) -> Poll<io::Result<usize>> {
        Pin::new(&mut self.stream).poll_write(cx, buf)
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.stream).poll_flush(cx)
    }

    fn poll_close(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.stream).poll_close(cx)
    }
}
