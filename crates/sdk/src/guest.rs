//! The guest's side: implement [`Provider`], then `sdk::export!(Type);` at the crate's root.
//!
//! The ABI it emits, imports from module `impulse`: `impulse_api() -> i32` (asked first), `impulse_alloc(len) -> ptr`
//! (the host writes the request there), `impulse_call(ptr, len) -> i64` (the request in; the reply's
//! `ptr << 32 | len` out). Host imports: `host(ptr, len) -> i64` (a request in JSON, told by its `kind`; a pending
//! result of `n` bytes: the raw answer when `n >= 0`, else a `Reply` error of `-n` bytes), `take(ptr)` (copies the
//! pending result out and drops it; a trap when none is pending), `log(ptr, len)`. A module with another import or a
//! start function is refused. An instance lives for one call: nothing here is freed.

use serde::Serialize;
use serde_json::{Map as Object, Value, json};

use crate::wire::{Call, Error, ErrorKind, Map, MapOffer, Point, Reply, Request, Title};

pub struct Context {
    /// One of the manifest's `locales`, the closest to the user's.
    pub locale: String,
    /// Each manifest field's value, checked against it.
    pub settings: Object<String, Value>,
}

/// What a plugin answers. A call it does not is `unsupported`.
pub trait Provider {
    fn titles(_: &Context) -> Result<Vec<Title>, Error> {
        Err(unsupported())
    }

    fn maps(_: &Context, _title: &str) -> Result<Vec<MapOffer>, Error> {
        Err(unsupported())
    }

    fn map(_: &Context, _map: &str) -> Result<Map, Error> {
        Err(unsupported())
    }

    /// Whatever a plugin adds beyond maps.
    fn extension(_: &Context, _input: Value) -> Result<Value, Error> {
        Err(unsupported())
    }
}

fn unsupported() -> Error {
    Error::new(ErrorKind::Unsupported, "not served")
}

/// Emits the module's exports for a [`Provider`].
#[macro_export]
macro_rules! export {
    ($provider:ty) => {
        #[unsafe(no_mangle)]
        pub extern "C" fn impulse_api() -> u32 {
            $crate::API
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn impulse_alloc(len: u32) -> u32 {
            $crate::guest::alloc(len)
        }

        /// # Safety
        /// Only the host calls it, with `len` bytes at `ptr` from `impulse_alloc`.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn impulse_call(ptr: u32, len: u32) -> u64 {
            // SAFETY: the caller holds `call`'s contract.
            unsafe { $crate::guest::call::<$provider>(ptr, len) }
        }
    };
}

#[doc(hidden)]
pub fn alloc(len: u32) -> u32 {
    Box::leak(vec![0u8; len as usize].into_boxed_slice()).as_mut_ptr() as usize as u32
}

/// # Safety
/// `len` bytes at `ptr` are readable and stay so: memory `alloc` gave, which nothing frees.
#[doc(hidden)]
pub unsafe fn call<P: Provider>(ptr: u32, len: u32) -> u64 {
    // SAFETY: the caller's contract above.
    let bytes = unsafe { std::slice::from_raw_parts(ptr as usize as *const u8, len as usize) };
    let reply = match serde_json::from_slice::<Request>(bytes) {
        Ok(request) => answer::<P>(request),
        Err(e) => encode(&Reply::<()>::Error(Error::new(ErrorKind::Internal, format!("request: {e}")))),
    };
    let reply = Box::leak(reply.into_boxed_slice());
    ((reply.as_ptr() as usize as u64) << 32) | reply.len() as u64
}

fn answer<P: Provider>(request: Request) -> Vec<u8> {
    let context = Context { locale: request.locale, settings: request.settings };
    match request.call {
        Call::Titles => encode(&Reply::from(P::titles(&context))),
        Call::Maps { title } => encode(&Reply::from(P::maps(&context, &title))),
        Call::Map { map } => encode(&Reply::from(P::map(&context, &map))),
        Call::Extension { input } => encode(&Reply::from(P::extension(&context, input))),
        Call::Unknown => encode(&Reply::<()>::Error(unsupported())),
    }
}

fn encode<T: Serialize>(reply: &Reply<T>) -> Vec<u8> {
    serde_json::to_vec(reply).unwrap_or_else(|e| format!(r#"{{"error":{{"kind":"internal","message":"reply: {e}"}}}}"#).into_bytes())
}

/// Asks the host, by the request's `kind`; its raw answer. A call that may only compute gets `unsupported`.
pub fn host(request: &impl Serialize) -> Result<Vec<u8>, Error> {
    let request = serde_json::to_vec(request).map_err(|e| Error::new(ErrorKind::Internal, e.to_string()))?;
    let length = imports::host(&request)?;
    let mut out = vec![0; length.unsigned_abs() as usize];
    imports::take(&mut out);
    if length >= 0 {
        return Ok(out);
    }
    match serde_json::from_slice::<Reply<()>>(&out) {
        Ok(Reply::Error(error)) => Err(error),
        _ => Err(Error::new(ErrorKind::Internal, "an unreadable host error")),
    }
}

/// A GET on a host of the manifest's `hosts`, over https; the body of a 2xx answer. The host follows redirects,
/// and refuses a host outside the manifest or a private address.
pub fn http_get(url: &str) -> Result<Vec<u8>, Error> {
    host(&json!({ "kind": "http", "url": url }))
}

/// One line in the host's log, prefixed with the plugin; the host keeps a few per call.
pub fn log(message: &str) {
    imports::log(message.as_bytes());
}

/// Web Mercator from degrees, clipping polar latitudes to the edges of the tile pyramid.
pub fn mercator(lat: f64, lng: f64) -> Point {
    let lat = lat.clamp(-90., 90.).to_radians();
    let y = (1. - lat.tan().asinh() / std::f64::consts::PI) / 2.;
    Point { x: (lng + 180.) / 360., y: y.clamp(0., 1.) }
}

#[cfg(target_arch = "wasm32")]
mod imports {
    use crate::wire::Error;

    #[link(wasm_import_module = "impulse")]
    unsafe extern "C" {
        #[link_name = "host"]
        fn ask(ptr: *const u8, len: usize) -> i64;
        #[link_name = "take"]
        fn take_into(ptr: *mut u8);
        #[link_name = "log"]
        fn write(ptr: *const u8, len: usize);
    }

    pub fn host(request: &[u8]) -> Result<i64, Error> {
        // SAFETY: the host reads `request` within this call only.
        Ok(unsafe { ask(request.as_ptr(), request.len()) })
    }

    pub fn take(out: &mut [u8]) {
        // SAFETY: `out` is as long as the pending result the host reported.
        unsafe { take_into(out.as_mut_ptr()) }
    }

    pub fn log(message: &[u8]) {
        // SAFETY: the host reads `message` within this call only.
        unsafe { write(message.as_ptr(), message.len()) }
    }
}

/// Outside a module there is no host: a provider's logic still runs in native tests.
#[cfg(not(target_arch = "wasm32"))]
mod imports {
    use crate::wire::{Error, ErrorKind};

    pub fn host(_: &[u8]) -> Result<i64, Error> {
        Err(Error::new(ErrorKind::Unsupported, "no host outside a plugin"))
    }

    pub fn take(_: &mut [u8]) {}

    pub fn log(_: &[u8]) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mercator_puts_the_equator_and_the_meridian_in_the_middle() {
        let middle = mercator(0., 0.);
        assert!((middle.x - 0.5).abs() < 1e-12 && (middle.y - 0.5).abs() < 1e-12);
        let north_west = mercator(85.051_128_779_806_59, -180.);
        assert!(north_west.x.abs() < 1e-12 && north_west.y.abs() < 1e-9, "{north_west:?}");
    }

    #[test]
    fn mercator_keeps_tile_bounds_inside_the_unit_square_up_to_the_poles() {
        for latitude in [85.051_128_779_806_6, 86., 90.] {
            let top = mercator(latitude, -180.);
            let bottom = mercator(-latitude, 180.);
            assert!((0. ..=1e-12).contains(&top.y), "{top:?}");
            assert!((1. - 1e-12..=1.).contains(&bottom.y), "{bottom:?}");
        }
        let north = mercator(45., 90.);
        assert!((north.x - 0.75).abs() < 1e-12 && (north.y - 0.359_725_036_915_205).abs() < 1e-12);
    }

    struct Maps;

    impl Provider for Maps {
        fn titles(context: &Context) -> Result<Vec<Title>, Error> {
            Ok(vec![Title { id: "t".into(), name: context.locale.clone(), stores: Vec::new() }])
        }

        fn extension(context: &Context, input: Value) -> Result<Value, Error> {
            Ok(json!([context.locale, input]))
        }
    }

    #[test]
    fn a_request_is_answered_through_the_provider_and_an_unknown_call_is_unsupported() {
        let ask = |call: &str| {
            let request = format!(r#"{{"call": {call}, "locale": "fr"}}"#);
            serde_json::from_slice::<Value>(&answer::<Maps>(serde_json::from_str(&request).unwrap())).unwrap()
        };
        assert_eq!(ask(r#"{"kind": "titles"}"#)["ok"][0]["name"], "fr");
        assert_eq!(ask(r#"{"kind": "extension", "input": {"a": 1}}"#)["ok"], json!(["fr", {"a": 1}]));
        assert_eq!(ask(r#"{"kind": "map", "map": "m"}"#)["error"]["kind"], "unsupported");
        assert_eq!(ask(r#"{"kind": "heatmap"}"#)["error"]["kind"], "unsupported");
    }

    #[test]
    fn outside_a_module_every_request_is_unsupported() {
        for asked in [host(&json!({ "kind": "topic" })), http_get("https://a.example")] {
            assert_eq!(asked.unwrap_err().kind, ErrorKind::Unsupported);
        }
    }
}
