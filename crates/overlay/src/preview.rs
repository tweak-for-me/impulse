//! Draw the actual mark stages against a fixed camera. No window or overlay session.

use std::slice;

use anyhow::{Context, Result, anyhow};
use model::{
    Body, Solid, Stand,
    styles::{Samples, Uniforms},
};
use overlay_types::{Code, Shader, Shape};
use windows::{
    Win32::Graphics::{
        Direct3D::D3D11_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP,
        Direct3D11::*,
        Dxgi::Common::{DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_FORMAT_R32G32B32A32_FLOAT, DXGI_SAMPLE_DESC},
    },
    core::s,
};

use crate::models;

const SIDE: u32 = 160;

pub fn draw(shader: &Shader, values: Option<Uniforms>, poses: &[Stand]) -> Result<Samples> {
    let device = overlay_gpu::d3d11(0).map_err(|e| anyhow!("preview device: {e}"))?;
    let vertex = shader.code(Code::Vertex4).context("missing vertex stage")?;
    let pixel = shader.code(Code::Pixel4).context("missing pixel stage")?;
    let mut layout = None;
    let (mut vs, mut ps, mut raster, mut blend) = (None, None, None, None);
    let inputs = [0, 1, 2, 3].map(|i| D3D11_INPUT_ELEMENT_DESC {
        SemanticName: s!("LOC"),
        SemanticIndex: i,
        Format: DXGI_FORMAT_R32G32B32A32_FLOAT,
        InputSlot: 1,
        AlignedByteOffset: i * 16,
        InputSlotClass: D3D11_INPUT_PER_INSTANCE_DATA,
        InstanceDataStepRate: 1,
    });
    let state = D3D11_RASTERIZER_DESC { FillMode: D3D11_FILL_SOLID, CullMode: D3D11_CULL_NONE, ..Default::default() };
    let mut mix = D3D11_BLEND_DESC::default();
    mix.RenderTarget[0] = D3D11_RENDER_TARGET_BLEND_DESC {
        BlendEnable: true.into(),
        SrcBlend: D3D11_BLEND_ONE,
        DestBlend: D3D11_BLEND_INV_SRC_ALPHA,
        BlendOp: D3D11_BLEND_OP_ADD,
        SrcBlendAlpha: D3D11_BLEND_ONE,
        DestBlendAlpha: D3D11_BLEND_INV_SRC_ALPHA,
        BlendOpAlpha: D3D11_BLEND_OP_ADD,
        RenderTargetWriteMask: D3D11_COLOR_WRITE_ENABLE_ALL.0 as u8,
    };
    let target = texture(&device, false)?;
    let read = texture(&device, true)?;
    let mut view = None;
    // SAFETY: one private device, local outputs and live shader slices.
    let context = unsafe {
        device.CreateInputLayout(&inputs, vertex, Some(&mut layout))?;
        device.CreateVertexShader(vertex, None, Some(&mut vs))?;
        device.CreatePixelShader(pixel, None, Some(&mut ps))?;
        device.CreateRasterizerState(&state, Some(&mut raster))?;
        device.CreateBlendState(&mix, Some(&mut blend))?;
        device.CreateRenderTargetView(&target, None, Some(&mut view))?;
        device.GetImmediateContext()?
    };
    let view = view.context("no preview target")?;
    let (shape, half) = models::model(Body { custom: values, count: 1, solid: Solid::Chevrons, metre: 1., share: 1. }, SIDE);
    let lens = 5.4 / shape.top.max(2. * half);
    let mut stage = [0.; 24 + Shape::NUMBERS];
    stage[..20].copy_from_slice(&[
        lens,
        0.,
        0.,
        0.,
        0.,
        0.98 * lens,
        -0.199 * lens,
        0.,
        0.,
        -0.199,
        -0.98,
        0.,
        0.,
        1.,
        0.,
        0.,
        SIDE as f32,
        SIDE as f32,
        0.8,
        0.,
    ]);
    stage[24..].copy_from_slice(&shape.numbers);
    let uniforms = [Some(buffer(&device, &stage, D3D11_BIND_CONSTANT_BUFFER)?)];
    let viewport = D3D11_VIEWPORT { Width: SIDE as f32, Height: SIDE as f32, MaxDepth: 1., ..Default::default() };
    // SAFETY: the constant and input slots are the mark shader's. All objects live through readback.
    unsafe {
        context.RSSetState(raster.as_ref());
        context.RSSetViewports(Some(&[viewport]));
        context.OMSetRenderTargets(Some(&[Some(view.clone())]), None);
        context.OMSetBlendState(blend.as_ref(), None, u32::MAX);
        context.IASetInputLayout(layout.as_ref());
        context.IASetPrimitiveTopology(D3D11_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP);
        context.VSSetShader(vs.as_ref(), None);
        context.PSSetShader(ps.as_ref(), None);
        context.VSSetConstantBuffers(1, Some(&uniforms));
        context.PSSetConstantBuffers(1, Some(&uniforms));
    }
    let mut pixels = Vec::with_capacity(poses.len());
    for &stand in poses {
        let mut marks = Vec::new();
        for part in models::parts(stand) {
            let overlay_types::Stand::Body(own) = part else { continue };
            marks.extend([0., -0.812 - shape.top * 0.5, -4., 1., 0., 0., 0., 1., 0., 0., 0., 0.]);
            marks.extend(own.map(|channel| f32::from(channel) / 255.));
        }
        let instances = buffer(&device, &marks, D3D11_BIND_VERTEX_BUFFER)?;
        // SAFETY: each mark is four vec4s and the staging copy matches the target.
        unsafe {
            context.ClearRenderTargetView(&view, &[0.; 4]);
            context.IASetVertexBuffers(1, 1, Some(&Some(instances)), Some(&64), Some(&0));
            context.DrawInstanced(4, (marks.len() / 16) as u32, 0, 0);
            context.CopyResource(&read, &target);
        }
        pixels.push(readback(&context, &read)?);
    }
    Ok(Samples { side: SIDE, pixels })
}

fn buffer(device: &ID3D11Device, data: &[f32], bind: D3D11_BIND_FLAG) -> Result<ID3D11Buffer> {
    let desc = D3D11_BUFFER_DESC {
        ByteWidth: size_of_val(data) as u32,
        Usage: D3D11_USAGE_IMMUTABLE,
        BindFlags: bind.0 as u32,
        ..Default::default()
    };
    let init = D3D11_SUBRESOURCE_DATA { pSysMem: data.as_ptr().cast(), ..Default::default() };
    let mut buffer = None;
    // SAFETY: D3D copies the whole input slice before returning.
    unsafe { device.CreateBuffer(&desc, Some(&init), Some(&mut buffer))? };
    buffer.context("no preview buffer")
}

fn texture(device: &ID3D11Device, staging: bool) -> Result<ID3D11Texture2D> {
    let desc = D3D11_TEXTURE2D_DESC {
        Width: SIDE,
        Height: SIDE,
        MipLevels: 1,
        ArraySize: 1,
        Format: DXGI_FORMAT_B8G8R8A8_UNORM,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Usage: if staging { D3D11_USAGE_STAGING } else { D3D11_USAGE_DEFAULT },
        BindFlags: if staging { 0 } else { D3D11_BIND_RENDER_TARGET.0 as u32 },
        CPUAccessFlags: if staging { D3D11_CPU_ACCESS_READ.0 as u32 } else { 0 },
        MiscFlags: 0,
    };
    let mut texture = None;
    // SAFETY: a local descriptor and output, no initial data.
    unsafe { device.CreateTexture2D(&desc, None, Some(&mut texture))? };
    texture.context("no preview texture")
}

fn readback(context: &ID3D11DeviceContext, read: &ID3D11Texture2D) -> Result<Vec<u8>> {
    let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
    let mut pixels = Vec::with_capacity((SIDE * SIDE * 4) as usize);
    // SAFETY: successful Map lends SIDE rows of SIDE BGRA texels until Unmap.
    unsafe {
        context.Map(read, 0, D3D11_MAP_READ, 0, Some(&mut mapped))?;
        for row in 0..SIDE {
            let data = mapped.pData.cast::<u8>().add((row * mapped.RowPitch) as usize);
            pixels.extend_from_slice(slice::from_raw_parts(data, SIDE as usize * 4));
        }
        context.Unmap(read, 0);
    }
    for texel in pixels.as_chunks_mut::<4>().0 {
        let alpha = u16::from(texel[3]).max(1);
        for c in &mut texel[..3] {
            *c = (u16::from(*c) * 255 / alpha).min(255) as u8;
        }
    }
    Ok(pixels)
}

#[cfg(test)]
fn roles() -> [Stand; 3] {
    [0, 1, 2].map(|i| Stand::Body { colour: [0x7c, 0xe6, 0xab], quiet: false, target: i == 1, aimed: i == 2 })
}

#[test]
fn a_custom_body_draws_three_distinct_roles_without_a_game() {
    let source = "fn body(at: vec3f, time: f32) -> f32 { return length(at - vec3f(0., .5, 0.)) - .4; }
        fn tint(at: vec3f, time: f32) -> vec4f { return vec4f(select(ink(), vec3f(1.,0.,0.), aimed()), .8); }";
    let shader = overlay_shader::safe::marks(source, crate::BODY_HOST).unwrap();
    let values = Uniforms { size: [0.45, 1.], numbers: [0.; 16] };
    let samples = draw(&shader, Some(values), &roles()).unwrap();
    let [normal, tracked, aimed] = samples.pixels.as_slice() else { panic!() };
    assert!(normal.as_chunks::<4>().0.iter().filter(|c| c[3] > 128).count() > 1000);
    assert!(normal != tracked && normal != aimed && tracked != aimed);
}

#[test]
fn pending_art_draws_stock_even_on_the_previous_custom_shader() {
    let source = "fn body(at: vec3f, time: f32) -> f32 { return -1e30; }";
    let shader = overlay_shader::safe::marks(source, crate::BODY_HOST).unwrap();
    let stock = draw(&models::SHADER, None, &roles()).unwrap();
    let pending = draw(&shader, None, &roles()).unwrap();
    for (original, fallback) in stock.pixels.iter().zip(pending.pixels) {
        let different = original.iter().zip(fallback).filter(|(a, b)| a.abs_diff(*b) > 8).count();
        assert!(different < original.len() / 100);
    }
}

#[test]
fn a_false_distance_cannot_paint_past_the_box() {
    let values = Uniforms { size: [0.1, 1.], numbers: [0.; 16] };
    for distance in ["-1e30", "bitcast<f32>(0x7fc00000u | u32(number(0)))", "1e30"] {
        let source = format!("fn body(at: vec3f, time: f32) -> f32 {{ return {distance}; }}");
        let shader = overlay_shader::safe::marks(&source, crate::BODY_HOST).unwrap();
        let samples = draw(&shader, Some(values), &roles()[..1]).unwrap();
        let visible = samples.pixels[0].as_chunks::<4>().0.iter().enumerate().filter(|(_, c)| c[3] > 128);
        let mut painted = 0;
        for (i, _) in visible {
            assert!((i as u32 % SIDE).abs_diff(SIDE / 2) < 15);
            painted += 1;
        }
        assert_eq!(painted > 0, distance == "-1e30", "{distance}: {painted}");
    }
}
