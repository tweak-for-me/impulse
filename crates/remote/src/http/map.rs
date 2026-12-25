//! Private GETs use the socket's device grant, never a client-supplied path to a file or source.

use std::io::Write;

use async_net::TcpStream;
use client::api::{
    Ask, ServerSide,
    map::{CARD_BYTES, MapError, MapResource, PAGE_BYTES, SCENE_BYTES, TILE_BYTES},
};
use flate2::{Compression, write::GzEncoder};
use futures::{AsyncReadExt, FutureExt, select_biased};
use http::StatusCode;

use super::{Request, answer, ask, device, encoding::GZIP, image, refuse, within};

/// Smaller scene pages are not worth a thread.
const PACK_MIN: usize = 1024;

fn parse(path: &str) -> Option<(u32, MapResource)> {
    let mut parts = path.strip_prefix("/api/map/")?.split('/');
    let number = |s: &str| s.bytes().all(|c| c.is_ascii_digit()).then(|| s.parse::<u32>().ok()).flatten();
    let scene = number(parts.next()?)?;
    let kind = parts.next()?;
    let key = number(parts.next()?)?;
    let resource = match kind {
        "scene" if (key as usize) < SCENE_BYTES / PAGE_BYTES => MapResource::Scene(key),
        "pin" => MapResource::Pin(key),
        "symbol" => MapResource::Symbol(key),
        "media" => MapResource::Picture { pin: key, item: number(parts.next()?)? },
        "tile" => {
            MapResource::Tile { set: key, z: number(parts.next()?)?.try_into().ok()?, x: number(parts.next()?)?, y: number(parts.next()?)? }
        }
        _ => return None,
    };
    parts.next().is_none().then_some((scene, resource))
}

fn status(error: MapError) -> StatusCode {
    match error {
        MapError::Retired => StatusCode::GONE,
        MapError::Missing => StatusCode::NOT_FOUND,
        MapError::Busy => StatusCode::SERVICE_UNAVAILABLE,
    }
}

pub(super) async fn serve(stream: &mut TcpStream, request: &Request, side: &ServerSide) {
    let Some((scene, resource)) = parse(&request.path) else { return refuse(stream, StatusCode::NOT_FOUND).await };
    let device = match device(request, side).await {
        Ok(device) => device,
        Err(status) => return refuse(stream, status).await,
    };
    let expired = match side.feed().map_grant(device, scene, resource) {
        Ok(expiry) => expiry,
        Err(err) => return refuse(stream, status(err)).await,
    };
    let work = async {
        let asked = ask(side, |reply| Ask::MapRead { device, scene, resource, reply });
        let reply = if matches!(resource, MapResource::Picture { .. }) {
            let Some(reply) = unless_reset(stream, asked).await else { return };
            reply
        } else {
            asked.await
        };
        let bytes = match reply.unwrap_or(Err(MapError::Busy)) {
            Ok(bytes) => bytes,
            Err(err) => return refuse(stream, status(err)).await,
        };
        let Some((kind, body, headers)) = payload(resource, &bytes) else { return refuse(stream, StatusCode::NOT_FOUND).await };
        if matches!(resource, MapResource::Scene(_)) {
            return answer_page(stream, request, kind, body, headers).await;
        }
        answer(stream, StatusCode::OK, kind, body, &headers).await;
    };
    // A canceled oneshot reports itself terminated before polling. Fuse it so expiry still wins.
    select_biased! {
        _ = expired.fuse() => (),
        () = work.fuse() => (),
    }
}

/// `asked`'s answer, unless the reader resets first: a reset cancels a skipped preview. A half-close still expects the
/// response.
async fn unless_reset<T>(stream: &mut TcpStream, asked: impl Future<Output = T>) -> Option<T> {
    let mut byte = [0];
    let mut asked = std::pin::pin!(asked.fuse());
    select_biased! {
        read = stream.read(&mut byte).fuse() => match read {
            Ok(0) => Some(asked.await),
            _ => None,
        },
        reply = asked => Some(reply),
    }
}

/// A scene's page, gzipped only for a reader that checks the decoded length.
async fn answer_page(stream: &mut TcpStream, request: &Request, kind: &str, page: &[u8], mut headers: String) {
    if request.packed
        && request.encoding.gzip()
        && page.len() >= PACK_MIN
        && let Some(packed) = pack(page).await
        && packed.len() < page.len()
    {
        headers.push_str(GZIP);
        return answer(stream, StatusCode::OK, kind, &packed, &headers).await;
    }
    if !request.encoding.identity() {
        return refuse(stream, StatusCode::NOT_ACCEPTABLE).await;
    }
    answer(stream, StatusCode::OK, kind, page, &headers).await;
}

/// Off the executor, within the deadline; `None`: it failed or took too long.
async fn pack(part: &[u8]) -> Option<Vec<u8>> {
    let part = part.to_vec();
    within(blocking::unblock(move || {
        let mut gzip = GzEncoder::new(Vec::new(), Compression::fast());
        gzip.write_all(&part).ok()?;
        gzip.finish().ok()
    }))
    .await
    .flatten()
}

/// What a resource's bytes are sent as: their type, the part sent and its headers; `None` for bytes it cannot be.
fn payload(resource: MapResource, bytes: &[u8]) -> Option<(&'static str, &[u8], String)> {
    const JSON: &str = "application/json";
    if bytes.is_empty() {
        return None;
    }
    let mut headers = String::new();
    let (kind, bytes) = match resource {
        MapResource::Scene(page) if bytes.len() <= SCENE_BYTES => {
            let start = (page as usize).checked_mul(PAGE_BYTES)?;
            let part = bytes.get(start..)?.get(..PAGE_BYTES.min(bytes.len() - start))?;
            if part.is_empty() {
                return None;
            }
            if page == 0 {
                headers = format!("X-Map-Bytes: {}\r\nX-Map-Pages: {}\r\n", bytes.len(), bytes.len().div_ceil(PAGE_BYTES));
            }
            ("application/octet-stream", part)
        }
        MapResource::Pin(_) if bytes.len() <= CARD_BYTES => (JSON, bytes),
        MapResource::Symbol(_) if bytes.len() <= CARD_BYTES && image(bytes) == "image/png" => ("image/png", bytes),
        MapResource::Tile { .. } | MapResource::Picture { .. } if bytes.len() <= TILE_BYTES && image(bytes).starts_with("image/") => {
            (image(bytes), bytes)
        }
        _ => return None,
    };
    Some((kind, bytes, headers))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_exact_typed_resource_paths_reach_the_app() {
        assert_eq!(parse("/api/map/1/tile/2/3/4/5"), Some((1, MapResource::Tile { set: 2, z: 3, x: 4, y: 5 })));
        assert_eq!(parse("/api/map/1/media/2/3"), Some((1, MapResource::Picture { pin: 2, item: 3 })));
        let gone = ["progress/1", "media/2/3/preview", "media/2/3/full", "media/2/3/clip/1", "media/2", "media/2/3/", "media/2/+3"];
        let bad = ["scene/16", "pin/", "pin/+1", "pin/2/", "symbol/1?x", "pin/4294967296", "tile/1/256/1/1", "../2", "pin/%31"];
        for suffix in gone.into_iter().chain(bad) {
            assert_eq!(parse(&format!("/api/map/1/{suffix}")), None);
        }
    }

    #[test]
    fn pages_split_bytes_even_in_the_middle_of_a_character() {
        let text = format!("{}я", "a".repeat(PAGE_BYTES - 1));
        let page = |n| payload(MapResource::Scene(n), text.as_bytes());
        let (_, first, headers) = page(0).unwrap();
        let (_, last, _) = page(1).unwrap();
        assert_eq!(first.len(), PAGE_BYTES);
        assert_eq!(headers, format!("X-Map-Bytes: {}\r\nX-Map-Pages: 2\r\n", text.len()));
        assert_eq!([first, last].concat(), text.as_bytes());
        assert!(page(2).is_none());
        assert!(payload(MapResource::Scene(1), first).is_none());
        assert!(payload(MapResource::Pin(1), first).is_none());
        assert!(payload(MapResource::Symbol(0), b"<svg/>").is_none());
    }
}
