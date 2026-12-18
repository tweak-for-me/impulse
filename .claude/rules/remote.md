---
paths:
  - "crates/remote/**"
---

# remote

The remote panel's server: the built panel, `POST /pair`, covers and the WebSocket at `/ws`, on this machine's LAN address (the route's, or one the user chose). Transport only: pairing, tokens, commands and covers are asked of the app through `client::api::ServerSide`; the views it sends are the app's, already serialized. One future owns the listener and every connection, on GPUI's background executor.

## Invariants
- Private-range peers only; `Host` must be the address served, `Origin` too for `/pair` and `/ws`. A cover, `/ws`, `/map/` and the themed page need the device cookie; the app says whose it is.
- Map demand belongs to a socket, not a cookie. HTTP reads need a watching device and current scene. Only numeric handles go in; never paths, URLs, uploads or teleport coordinates.
- Every read, write and ask of the app is bounded in size and time (`DEADLINE`); a socket that stops reading, stays silent for two pings or waits on a stalled app is dropped; connections are capped. A duplicate `Host` or `Origin`, or any `Transfer-Encoding`, drops the request.
- Every answer closes its connection and is `no-store`, but the panel's hashed `assets/` (immutable). The cookie is `HttpOnly; SameSite=Strict`. A token or a code is never logged.

## Traps
- The panel is embedded (`rust-embed`, `debug-embed`): a build without `web/panel/dist` answers 503; a new panel build shows at the next cargo build.
- The WebSocket handshake is `async-tungstenite`'s, over the bytes the head read already took (`Replay`).
- A socket sends the newest of each view kind, in order, and its device's notes; a revoked device's sockets close at their next look.
- A token is the app's to check: the server passes the cookie on, whatever its shape.

## Decisions
- A paired device's `index.html` carries the newest theme as `<html style>` (`Feed::style`): the page never opens in the kit's default look, and keeps nothing in the browser.
- A chosen address this PC no longer has falls back to the route's, so the panel stays up; a phone pairs again on a new address, as its cookie is the old origin's.
