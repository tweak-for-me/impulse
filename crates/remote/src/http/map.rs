//! `GET /map/<scene>/…`: one resource of a scene, asked of the app for the paired device. Nothing here reads a file or
//! fetches a URL; a request names a number, never a path.

use std::{
    str::FromStr,
    sync::atomic::{AtomicUsize, Ordering},
};

use async_net::TcpStream;
use client::api::{Ask, MAP_BODY, MAP_SCENE, MapResource, ServerSide};
use http::StatusCode;

use super::{Request, answer, ask, device, raster, refuse};

/// Map reads the app is answering at once; below `CONNECTIONS`, so pairing and the trainer's socket stay reachable.
const INFLIGHT: usize = 8;

/// Map reads in flight, across connections.
#[derive(Default)]
pub struct Busy(AtomicUsize);

/// One of `INFLIGHT`, given back on drop.
struct Permit<'a>(&'a AtomicUsize);

impl<'a> Permit<'a> {
    fn take(busy: &'a Busy) -> Option<Self> {
        let count = busy.0.fetch_add(1, Ordering::Relaxed);
        (count < INFLIGHT).then_some(Self(&busy.0))
    }
}

impl Drop for Permit<'_> {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::AcqRel);
    }
}

pub(super) async fn get(stream: &mut TcpStream, path: &str, request: &Request, side: &ServerSide, busy: &Busy) {
    let Some((scene, resource, page)) = parse(path) else { return refuse(stream, StatusCode::NOT_FOUND).await };
    if request.length.is_some_and(|length| length > 0) {
        return refuse(stream, StatusCode::BAD_REQUEST).await;
    }
    let Some(_permit) = Permit::take(busy) else { return refuse(stream, StatusCode::SERVICE_UNAVAILABLE).await };
    let Some(device) = device(request, side).await else { return refuse(stream, StatusCode::UNAUTHORIZED).await };
    let json = matches!(resource, MapResource::Scene | MapResource::Progress(_) | MapResource::Pin(_));
    let Some(bytes) = ask(side, |reply| Ask::MapGet { device, scene, resource, reply }).await.flatten() else {
        return refuse(stream, StatusCode::NOT_FOUND).await;
    };
    if resource == MapResource::Scene && bytes.len() <= MAP_SCENE && (page > 0 || bytes.len() > MAP_BODY) {
        let mut pages = bytes.chunks(MAP_BODY);
        let header = format!("X-Map-Pages: {}\r\n", pages.len());
        let Some(body) = pages.nth(page) else { return refuse(stream, StatusCode::NOT_FOUND).await };
        return answer(stream, StatusCode::OK, "application/octet-stream", body, &header).await;
    }
    let kind = if json { Some("application/json") } else { raster(&bytes) };
    match kind.filter(|_| bytes.len() <= MAP_BODY) {
        Some(kind) => answer(stream, StatusCode::OK, kind, &bytes, "").await,
        None => {
            log::warn!("remote: the app gave a map resource this server will not serve");
            refuse(stream, StatusCode::BAD_GATEWAY).await;
        }
    }
}

/// A page is a slice of the same authorized, immutable scene.
fn parse(path: &str) -> Option<(u32, MapResource, usize)> {
    let mut parts = path.strip_prefix("/map/")?.split('/');
    let scene = number(parts.next()?)?;
    let mut page = 0;
    let resource = match parts.next()? {
        "scene" => {
            if let Some(index) = parts.next() {
                page = number(index).filter(|p| (1..MAP_SCENE / MAP_BODY).contains(p))?;
            }
            MapResource::Scene
        }
        "progress" => MapResource::Progress(number(parts.next()?)?),
        "pin" => MapResource::Pin(number(parts.next()?)?),
        "icon" => MapResource::Icon(number(parts.next()?)?),
        "tile" => MapResource::Tile {
            set: number(parts.next()?)?,
            z: number(parts.next()?)?,
            x: number(parts.next()?)?,
            y: number(parts.next()?)?,
        },
        _ => return None,
    };
    parts.next().is_none().then_some((scene, resource, page))
}

/// Plain decimal digits, no sign and no leading zero: one spelling per number.
fn number<T: FromStr>(text: &str) -> Option<T> {
    let plain = !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit()) && (text == "0" || !text.starts_with('0'));
    plain.then(|| text.parse().ok()).flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_resource_is_read_from_its_path() {
        assert_eq!(parse("/map/3/scene"), Some((3, MapResource::Scene, 0)));
        assert_eq!(parse("/map/3/scene/1"), Some((3, MapResource::Scene, 1)));
        assert_eq!(parse("/map/3/scene/0"), None);
        assert_eq!(parse("/map/3/scene/4"), None);
        assert_eq!(parse("/map/3/scene/1/2"), None);
        assert_eq!(parse("/map/3/progress/12"), Some((3, MapResource::Progress(12), 0)));
        assert_eq!(parse("/map/3/pin/0"), Some((3, MapResource::Pin(0), 0)));
        assert_eq!(parse("/map/3/icon/7"), Some((3, MapResource::Icon(7), 0)));
        assert_eq!(parse("/map/3/tile/1/5/20/21"), Some((3, MapResource::Tile { set: 1, z: 5, x: 20, y: 21 }, 0)));
    }

    #[test]
    fn a_path_that_is_not_exactly_a_resource_is_refused() {
        for path in [
            "/map/",
            "/map/3",
            "/map/3/",
            "/map/x/scene",
            "/map/-1/scene",
            "/map/+1/scene",
            "/map/03/scene",
            "/map/3/scene/",
            "/map/3/scene?x=1",
            "/map/3/progress",
            "/map/3/progress/1/2",
            "/map/3/tile/1/5/20",
            "/map/3/tile/1/256/20/21",
            "/map/3/tile/1/5/-20/21",
            "/map/4294967296/scene",
            "/map/3/pin/1%2F",
            "/map/3/../scene",
            "/map/3/file/1",
            "/map//scene",
        ] {
            assert_eq!(parse(path), None, "{path}");
        }
    }

    #[test]
    fn the_cap_leaves_room_and_gives_each_slot_back() {
        let busy = Busy::default();
        let held: Vec<_> = (0..INFLIGHT).map(|_| Permit::take(&busy).unwrap()).collect();
        assert!(Permit::take(&busy).is_none());
        drop(held);
        assert!(Permit::take(&busy).is_some());
        const { assert!(INFLIGHT < crate::CONNECTIONS) };
    }
}
