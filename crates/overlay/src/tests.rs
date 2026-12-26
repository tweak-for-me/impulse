use std::{
    env, fs,
    io::{BufRead, BufReader, Write},
    mem,
    net::TcpListener,
    sync::Arc,
    thread,
    time::{Duration, Instant},
};

use futures::{StreamExt, executor::block_on};
use model::{CanvasEvent, Cursor, Failure, FailureKind, Rect, Texture};
use parking_lot::Mutex;
use sha2::{Digest, Sha256};
use updater::Version;
use windows::{
    Win32::{
        Foundation::HMODULE,
        Graphics::{
            Direct3D::D3D_DRIVER_TYPE_HARDWARE,
            Direct3D11::*,
            Dxgi::{
                Common::{DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC},
                IDXGIResource,
            },
        },
    },
    core::Interface,
};

use super::*;

/// Windows' own DLLs of both kinds stand in for the overlay's.
const X86: &str = r"C:\Windows\SysWOW64\version.dll";
const X64: &str = r"C:\Windows\System32\version.dll";

#[test]
fn a_dll_beside_the_executable_wins_and_a_copy_changed_on_disk_is_written_again() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let files = || Files::new(root, root.join("overlay"));
    fs::copy(X86, root.join("impulse_overlay32.dll")).unwrap();
    assert!(files().release().is_none(), "32-bit games alone are not enough");
    fs::copy(X64, root.join("impulse_overlay.dll")).unwrap();
    let files = files();
    assert_eq!(files.release().as_deref(), Some("local"));
    assert!(!files.renew("http://127.0.0.1:1/never-asked").unwrap());
    for (x64, dll) in [(false, X86), (true, X64)] {
        let copy = files.image(x64).unwrap().path().to_owned();
        fs::write(&copy, b"another").unwrap();
        assert_eq!(files.image(x64).unwrap().path(), copy);
        assert_eq!(fs::read(&copy).unwrap(), fs::read(dll).unwrap());
    }
    fs::copy(X64, root.join("impulse_overlay32.dll")).unwrap();
    assert!(files.image(false).is_err(), "a 64-bit DLL for 32-bit games");
}

/// Serves `/feed` with an etag, and the files by their paths, until dropped.
struct Host {
    at: String,
    feed: Arc<Mutex<String>>,
    asked: Arc<Mutex<Vec<String>>>,
}

impl Host {
    fn new() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let at = format!("http://{}", listener.local_addr().unwrap());
        let (feed, asked) = (Arc::new(Mutex::new(String::new())), Arc::new(Mutex::new(Vec::new())));
        let (served, log) = (feed.clone(), asked.clone());
        thread::spawn(move || {
            for stream in listener.incoming() {
                let mut stream = stream.unwrap();
                let mut lines = BufReader::new(stream.try_clone().unwrap()).lines().map(Result::unwrap);
                let path = lines.next().unwrap().split(' ').nth(1).unwrap().to_owned();
                let etag =
                    lines.take_while(|line| !line.is_empty()).find_map(|line| Some(line.strip_prefix("if-none-match: ")?.to_owned()));
                let feed = served.lock().clone();
                let tag = format!("\"{:x}\"", Sha256::digest(&feed));
                let (status, body) = match path.as_str() {
                    "/feed" if etag == Some(tag.clone()) => ("304 Not Modified", Vec::new()),
                    "/feed" => ("200 OK", feed.into_bytes()),
                    "/x86" => ("200 OK", fs::read(X86).unwrap()),
                    _ => ("200 OK", fs::read(X64).unwrap()),
                };
                log.lock().push(format!("{path} {}", &status[..3]));
                let head = format!("HTTP/1.1 {status}\r\nETag: {tag}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
                stream.write_all(&[head.into_bytes(), body].concat()).unwrap();
            }
        });
        Self { at, feed, asked }
    }

    /// Releases by tag, each with the path of its 32-bit and its 64-bit DLL.
    fn list(&self, releases: &[(&str, [&str; 2])]) {
        let hash = |path: &str| format!("{:x}", Sha256::digest(fs::read(if path == "x86" { X86 } else { X64 }).unwrap()));
        let asset = |name, path: &str| {
            format!(r#"{{"name":"{name}","browser_download_url":"{}/{path}","digest":"sha256:{}"}}"#, self.at, hash(path))
        };
        let releases = releases.iter().map(|(tag, [x86, x64])| {
            let assets = [asset("impulse_overlay32.dll", x86), asset("impulse_overlay.dll", x64)].join(",");
            format!(r#"{{"tag_name":"{tag}","assets":[{assets}]}}"#)
        });
        *self.feed.lock() = format!("[{}]", releases.collect::<Vec<_>>().join(","));
    }

    fn asked(&self) -> Vec<String> {
        mem::take(&mut self.asked.lock())
    }
}

#[test]
fn the_newest_release_of_the_sdks_line_is_fetched_once_and_again_when_a_file_is_gone() {
    let temp = tempfile::tempdir().unwrap();
    let files = Files::new(temp.path(), temp.path().join("overlay"));
    let (host, sdk) = (Host::new(), Version::parse(overlay_sdk::VERSION).unwrap());
    let feed = format!("{}/feed", host.at);
    let of = |minor: u64, patch: &str| format!("v{}.{minor}.{patch}", sdk.major);
    let (next, pre, newest, older) = (of(sdk.minor + 1, "0"), of(sdk.minor, "9-pre"), of(sdk.minor, "8"), of(sdk.minor, "7"));
    let good = ["x86", "x64"];

    host.list(&[(&next, good)]);
    assert!(files.renew(&feed).is_err() && files.release().is_none(), "of another line alone");
    host.list(&[(&next, good), (&pre, good), (&older, good), (&newest, good)]);
    host.asked();
    assert!(files.renew(&feed).unwrap());
    assert_eq!(host.asked(), ["/feed 200", "/x86 200", "/x64 200"]);
    assert_eq!(files.release().as_deref(), newest.strip_prefix('v'));
    assert!([false, true].iter().all(|&x64| files.image(x64).unwrap().x64() == x64));

    assert!(!files.renew(&feed).unwrap());
    assert_eq!(host.asked(), ["/feed 304"]);
    let x64 = files.image(true).unwrap().path().to_owned();
    fs::remove_file(x64).unwrap();
    assert!(files.release().is_none());
    assert!(files.renew(&feed).unwrap());
    assert_eq!(host.asked(), ["/feed 200", "/x64 200"]);
}

#[test]
fn a_withdrawn_release_goes_back_and_swapped_dlls_leave_what_is_here() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path().join("overlay");
    let files = Files::new(temp.path(), dir.clone());
    let host = Host::new();
    let feed = format!("{}/feed", host.at);
    let sdk = Version::parse(overlay_sdk::VERSION).unwrap();
    let of = |patch: u64| format!("v{}.{}.{patch}", sdk.major, sdk.minor);
    host.list(&[(&of(8), ["x86", "x64"]), (&of(7), ["x86", "x64"])]);
    files.renew(&feed).unwrap();
    let old = dir.join("impulse_overlay-0123456789abcdef.dll");
    fs::write(&old, b"a release before").unwrap();

    host.list(&[(&of(9), ["x64", "x86"]), (&of(7), ["x86", "x64"])]);
    assert!(files.renew(&feed).is_err());
    assert_eq!(Failure::from(files.renew("http://127.0.0.1:1/feed").unwrap_err()).kind, FailureKind::Offline);
    assert_eq!(files.release().as_deref(), of(8).strip_prefix('v'));
    assert!(files.image(true).is_ok() && old.exists());
    host.list(&[(&of(7), ["x86", "x64"])]);
    assert!(!files.renew(&feed).unwrap(), "the same files");
    assert_eq!(files.release().as_deref(), of(7).strip_prefix('v'));
    assert!(!old.exists() && files.image(false).is_ok());
}

/// A shared texture of one premultiplied BGRA colour; it lives as long as the second value.
fn texture(width: u32, height: u32, colour: [u8; 4]) -> (Texture, ID3D11Texture2D) {
    let desc = D3D11_TEXTURE2D_DESC {
        Width: width,
        Height: height,
        MipLevels: 1,
        ArraySize: 1,
        Format: DXGI_FORMAT_B8G8R8A8_UNORM,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        BindFlags: (D3D11_BIND_RENDER_TARGET.0 | D3D11_BIND_SHADER_RESOURCE.0) as u32,
        MiscFlags: D3D11_RESOURCE_MISC_SHARED.0 as u32,
        ..Default::default()
    };
    let pixels = colour.repeat((width * height) as usize);
    let data = D3D11_SUBRESOURCE_DATA { pSysMem: pixels.as_ptr().cast(), SysMemPitch: width * 4, SysMemSlicePitch: 0 };
    let (mut device, mut context, mut image) = (None, None, None);
    // SAFETY: local outputs, and pixels that cover the texture.
    unsafe {
        let flags = D3D11_CREATE_DEVICE_BGRA_SUPPORT;
        let (kind, none) = (D3D_DRIVER_TYPE_HARDWARE, HMODULE::default());
        D3D11CreateDevice(None, kind, none, flags, None, D3D11_SDK_VERSION, Some(&mut device), None, Some(&mut context)).unwrap();
        device.unwrap().CreateTexture2D(&desc, Some(&data), Some(&mut image)).unwrap();
        context.unwrap().Flush();
        let image = image.unwrap();
        let handle = image.cast::<IDXGIResource>().unwrap().GetSharedHandle().unwrap().0 as usize;
        (Texture { handle, width, height, adapter: 0, ready: None }, image)
    }
}

/// Needs a game that draws on the first GPU, its pid in `IMPULSE_OVERLAY_PID` (impulse-overlay's `demo game
/// d3d11 60 fixed` will do), and the folder of our DLLs in `IMPULSE_OVERLAY_DLL`. Two squares show for a while, and the mouse is the
/// overlay's.
#[test]
#[ignore]
fn the_dll_in_a_running_game_shows_layers_and_the_next_canvas_follows_at_once() {
    let process = agent::of(env::var("IMPULSE_OVERLAY_PID").unwrap().parse().unwrap()).expect("the game runs");
    let copies = env::temp_dir().join("impulse-own-overlay");
    let overlay = Overlay::new(Path::new(&env::var("IMPULSE_OVERLAY_DLL").unwrap()), copies);
    let (big, _big) = texture(200, 120, [200, 60, 20, 255]);
    let (small, _small) = texture(60, 60, [20, 200, 60, 255]);
    for seconds in [4, 1] {
        let started = Instant::now();
        let Canvas { layers, mut events } = overlay.enter(&process).unwrap();
        println!("entered in {:?}", started.elapsed());
        assert_eq!(block_on(events.next()), Some(CanvasEvent::Ready));
        let Some(CanvasEvent::Resized { width, height }) = block_on(events.next()) else { panic!("no size") };
        println!("ready in {:?}, {width}x{height}", started.elapsed());
        layers.interact(0, true);
        layers.cursor(0, Cursor::Hand);
        layers.block(true);
        layers.show(0, Rect { x: 40, y: 40, width: big.width, height: big.height }, big);
        layers.show(1, Rect { x: 200, y: 120, width: small.width, height: small.height }, small);
        std::thread::sleep(Duration::from_secs(seconds));
        layers.hide(1);
        drop(layers);
        let (closed, _) = (Instant::now(), block_on(events.count()));
        println!("its events ended in {:?}", closed.elapsed());
    }
}
