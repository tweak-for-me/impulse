//! TEMPORARY, never merged: a game to play Impulse beside. A walker on hills, seen from behind, with a post at every pin the generated map
//! has near it. Where the walker is follows from the clock alone: the generated trainer tells the same without a look into the game.

use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use camera::Pose;
use windows::{
    Win32::{
        Foundation::{LPARAM, LRESULT, WPARAM},
        Graphics::{
            Direct3D::D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST,
            Direct3D11::*,
            Dxgi::{Common::*, DXGI_PRESENT},
        },
        System::LibraryLoader::GetModuleHandleW,
        UI::{
            Input::{GetRawInputData, HRAWINPUT, RAWINPUT, RAWINPUTDEVICE, RAWINPUTHEADER, RID_INPUT, RIM_TYPEMOUSE, RegisterRawInputDevices},
            WindowsAndMessaging::*,
        },
    },
    core::{s, w},
};

use super::Game;
use crate::{Result, game::{HWND, scene, shader}};

fn number(name: &str, default: f64) -> f64 {
    std::env::var(name).ok().and_then(|value| value.parse().ok()).unwrap_or(default)
}

fn high(x: f64, y: f64) -> f64 {
    1200. + 150. * (x / 1500.).sin() * (y / 1300.).cos()
}

/// The walker's place and the camera's turn. `WALK` and `TURN`: 0 stands, 0 keeps the camera still.
fn play() -> ([f64; 3], [f64; 2]) {
    let clock = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs_f64() % 86400.;
    let along = clock * number("WALK", 6.) * 100. / 6000.;
    let (x, y) = (50000. + 6000. * along.cos(), 30000. + 6000. * along.sin());
    let turn = number("TURN", 1.);
    let yaw = along.to_degrees() + 90. + turn * 35. * (clock * 0.9).sin();
    ([x, y, high(x, y)], [-10. + turn * 5. * (clock * 0.6).sin(), yaw])
}

/// What `C:\\walk.txt` says now: `look <n>` the crosshair on the n-th nearest post's foot, `beside` it, `blank` no camera in the memory, `anew` a camera
/// elsewhere in it, `cursor` the cursor shows, `bare` no walker.
fn told() -> String {
    std::fs::read_to_string("C:\\walk.txt").unwrap_or_default()
}

/// The turn that has the foot of the `n`-th nearest post under the crosshair, the walker at `place`.
fn towards(n: usize, beside: f64, [x, y, z]: [f64; 3]) -> [f64; 2] {
    let post = |i: i32| ((i / 21 - 10) as f64 * 1500. + 50000., (i % 21 - 10) as f64 * 1500. + 30000.);
    let mut posts: Vec<_> = (0..441).map(post).map(|(px, py)| [px - x, py - y, high(px, py) - z - 160.]).collect();
    posts.sort_by(|a, b| a[0].hypot(a[1]).total_cmp(&b[0].hypot(b[1])));
    let [dx, dy, _] = posts[n];
    let (dx, dy) = (dx + beside, dy + beside);
    let dz = high(x + dx, y + dy) - z - 160.;
    [dz.atan2(dx.hypot(dy)).to_degrees(), dy.atan2(dx).to_degrees()]
}

unsafe extern "system" fn procedure(window: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match message {
        WM_SETCURSOR if number("CURSOR", 0.) == 0. && !told().contains("cursor") => {
            unsafe { SetCursor(None) };
            return LRESULT(1);
        }
        WM_INPUT => {
            let mut input = RAWINPUT::default();
            let mut size = size_of_val(&input) as u32;
            let read = unsafe { GetRawInputData(HRAWINPUT(lparam.0 as *mut _), RID_INPUT, Some((&raw mut input).cast()), &mut size, size_of::<RAWINPUTHEADER>() as u32) };
            let buttons = unsafe { input.data.mouse.Anonymous.Anonymous.usButtonFlags };
            if read != u32::MAX && input.header.dwType == RIM_TYPEMOUSE.0 && buttons != 0 {
                println!("raw button {buttons:x}");
            }
        }
        WM_KEYDOWN | WM_SYSKEYDOWN => println!("key {:x}", wparam.0),
        WM_LBUTTONDOWN | WM_RBUTTONDOWN => println!("button {message:x}"),
        WM_DESTROY => std::process::exit(0),
        _ => {}
    }
    unsafe { DefWindowProcW(window, message, wparam, lparam) }
}

fn window((width, height): (i32, i32)) -> Result<HWND> {
    unsafe {
        let instance = GetModuleHandleW(None)?.into();
        let name = w!("audit-game");
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(procedure), hInstance: instance, lpszClassName: name, ..Default::default() });
        let window = CreateWindowExW(WS_EX_APPWINDOW, name, w!("AuditGame"), WS_POPUP | WS_VISIBLE, 0, 0, width, height, None, None, Some(instance), None)?;
        let _ = SetForegroundWindow(window);
        let mouse = RAWINPUTDEVICE { usUsagePage: 1, usUsage: 2, hwndTarget: window, ..Default::default() };
        RegisterRawInputDevices(&[mouse], size_of::<RAWINPUTDEVICE>() as u32)?;
        Ok(window)
    }
}

pub fn run(time: Duration) -> Result<()> {
    let (width, height) = (number("WIDTH", 1600.) as i32, number("HEIGHT", 900.) as i32);
    let window = window((width, height))?;
    let game = Game::new(window, false)?;
    let (device, context) = (&game.device, &game.context);
    let source = include_str!("walk.hlsl");
    let vertex = |entry| -> Result<ID3D11VertexShader> {
        let (code, mut made) = (shader::compile(source, entry, s!("vs_5_0"))?, None);
        unsafe { device.CreateVertexShader(shader::bytes(&code), None, Some(&mut made))? };
        made.ok_or_else(|| "no shader".into())
    };
    let pixel = |entry| -> Result<ID3D11PixelShader> {
        let (code, mut made) = (shader::compile(source, entry, s!("ps_5_0"))?, None);
        unsafe { device.CreatePixelShader(shader::bytes(&code), None, Some(&mut made))? };
        made.ok_or_else(|| "no shader".into())
    };
    let (ground, post, walker) = (vertex(s!("ground"))?, vertex(s!("post"))?, vertex(s!("walker"))?);
    let (ground_color, plain) = (pixel(s!("ground_color"))?, pixel(s!("plain"))?);
    let depth = D3D11_TEXTURE2D_DESC {
        Width: width as u32,
        Height: height as u32,
        MipLevels: 1,
        ArraySize: 1,
        Format: DXGI_FORMAT_R32_TYPELESS,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        BindFlags: (D3D11_BIND_DEPTH_STENCIL.0 | D3D11_BIND_SHADER_RESOURCE.0) as u32,
        ..Default::default()
    };
    let view = D3D11_DEPTH_STENCIL_VIEW_DESC { Format: DXGI_FORMAT_D32_FLOAT, ViewDimension: D3D11_DSV_DIMENSION_TEXTURE2D, ..Default::default() };
    let buffer = D3D11_BUFFER_DESC { ByteWidth: 96, BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32, ..Default::default() };
    let sides = D3D11_RASTERIZER_DESC { FillMode: D3D11_FILL_SOLID, CullMode: D3D11_CULL_NONE, DepthClipEnable: true.into(), ..Default::default() };
    // The near plane at 1, the horizon at 0.
    let farther = D3D11_DEPTH_STENCIL_DESC { DepthEnable: true.into(), DepthWriteMask: D3D11_DEPTH_WRITE_MASK_ALL, DepthFunc: D3D11_COMPARISON_GREATER, ..Default::default() };
    let (mut target, mut dsv, mut constants, mut raster, mut tested, mut texture) = (None, None, None, None, None, None);
    unsafe {
        let back: ID3D11Texture2D = game.chain.GetBuffer(0)?;
        device.CreateRenderTargetView(&back, None, Some(&mut target))?;
        device.CreateTexture2D(&depth, None, Some(&mut texture))?;
        device.CreateDepthStencilView(&texture.ok_or("no depth")?, Some(&view), Some(&mut dsv))?;
        device.CreateBuffer(&buffer, None, Some(&mut constants))?;
        device.CreateRasterizerState(&sides, Some(&mut raster))?;
        device.CreateDepthStencilState(&farther, Some(&mut tested))?;
        let (target, dsv, constants) = (target.ok_or("no target")?, dsv.ok_or("no depth view")?, constants.ok_or("no buffer")?);
        // `BALLAST` GB more in use, as a real game has.
        let ballast: Vec<u64> = (0..(number("BALLAST", 0.) * (1 << 27) as f64) as u64).map(|word| word.wrapping_mul(0x9E3779B97F4A7C15) >> 1).collect();
        std::hint::black_box(&ballast);
        let mut camera = Box::new([0_f32; 24]);
        scene::known(camera.as_ptr());
        let (started, mut frames, mut told_at) = (Instant::now(), 0_u32, Instant::now());
        let (mut asked, mut read, mut anew) = (told(), Instant::now(), false);
        while started.elapsed() < time {
            let mut message = MSG::default();
            while PeekMessageW(&mut message, None, 0, 0, PM_REMOVE).as_bool() {
                let _ = TranslateMessage(&message);
                DispatchMessageW(&message);
            }
            if read.elapsed() > Duration::from_millis(200) {
                (asked, read) = (told(), Instant::now());
            }
            if asked.contains("anew") != anew {
                anew = !anew;
                // The one before stays as it was, as an engine may leave it.
                std::mem::forget(std::mem::replace(&mut camera, Box::new([0_f32; 24])));
                scene::known(camera.as_ptr());
                println!("camera at {:x}", camera.as_ptr() as usize);
            }
            let ([x, y, z], [mut pitch, mut yaw]) = play();
            if let Some(n) = asked.split_once("look ").and_then(|(_, n)| n.split_whitespace().next()?.parse().ok()) {
                [pitch, yaw] = towards(n, if asked.contains("beside") { 300. } else { 0. }, [x, y, z]);
            }
            let turn = [pitch as f32, yaw as f32, 0.];
            let pose = Pose { at: [0.; 3], turn, fov: 80. };
            let [forward, right, _] = pose.axes();
            let at = [0, 1, 2].map(|i| ([x, y, z + 160.][i] - 400. * f64::from(forward[i])) as f32);
            camera[..16].copy_from_slice(&Pose { at, ..pose }.matrix(width as f32 / height as f32));
            camera[16..20].copy_from_slice(&[x as f32, y as f32, z as f32, 1.]);
            camera[20..24].copy_from_slice(&[right[0], right[1], 0., 0.]);
            std::hint::black_box(&camera);
            context.UpdateSubresource(&constants, 0, None, camera.as_ptr().cast(), 0, 0);
            if asked.contains("blank") {
                camera.fill(0.);
                std::hint::black_box(&camera);
            }
            context.RSSetViewports(Some(&[D3D11_VIEWPORT { Width: width as f32, Height: height as f32, MaxDepth: 1., ..Default::default() }]));
            context.RSSetState(raster.as_ref());
            context.OMSetDepthStencilState(tested.as_ref(), 0);
            context.OMSetRenderTargets(Some(&[Some(target.clone())]), &dsv);
            context.ClearRenderTargetView(&target, &[0.45, 0.6, 0.8, 1.]);
            context.ClearDepthStencilView(&dsv, D3D11_CLEAR_DEPTH.0, 0., 0);
            context.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            context.VSSetConstantBuffers(0, Some(&[Some(constants.clone())]));
            context.VSSetShader(&ground, None);
            context.PSSetShader(&ground_color, None);
            context.Draw(96 * 96 * 6, 0);
            context.VSSetShader(&post, None);
            context.PSSetShader(&plain, None);
            context.DrawInstanced(6, 441, 0, 0);
            context.VSSetShader(&walker, None);
            if !asked.contains("bare") {
                context.Draw(6, 0);
            }
            game.chain.Present(1, DXGI_PRESENT(0)).ok()?;
            frames += 1;
            if told_at.elapsed() > Duration::from_secs(5) {
                println!("{:.1} frames a second", f64::from(frames) / told_at.elapsed().as_secs_f64());
                (frames, told_at) = (0, Instant::now());
            }
        }
    }
    Ok(())
}
