use std::{
    env, fs,
    time::{Duration, Instant},
};

use futures::{StreamExt, executor::block_on};
use model::{CanvasEvent, Cursor, Rect, Texture};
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

#[test]
fn without_the_dll_beside_there_is_no_overlay_and_a_copy_changed_on_disk_is_written_again() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    assert!(Overlay::find(root, root.join("copies")).is_none());
    fs::copy(r"C:\Windows\SysWOW64\version.dll", root.join(DLLS[0])).unwrap();
    assert!(Overlay::find(root, root.join("copies")).is_none(), "32-bit games alone are not enough");
    fs::copy(r"C:\Windows\System32\version.dll", root.join(DLLS[1])).unwrap();
    let overlay = Overlay::find(root, root.join("copies")).unwrap();
    for x64 in [false, true] {
        let copy = overlay.copy(x64).unwrap().path().to_owned();
        fs::write(&copy, b"another").unwrap();
        assert_eq!(overlay.copy(x64).unwrap().path(), copy);
        assert_eq!(fs::read(&copy).unwrap(), fs::read(&overlay.dlls[usize::from(x64)]).unwrap());
    }
    fs::copy(&overlay.dlls[1], &overlay.dlls[0]).unwrap();
    assert!(overlay.copy(false).is_err(), "a 64-bit DLL for 32-bit games");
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
    let overlay = Overlay::find(Path::new(&env::var("IMPULSE_OVERLAY_DLL").unwrap()), copies).unwrap();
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
