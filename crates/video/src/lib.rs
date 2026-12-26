//! Short MP4 clips decoded to NV12 textures on the window's D3D11 device. Data only, no UI. Windows only.
#![cfg(windows)]

mod decoder;
mod gpu;
mod playback;
mod reader;
mod runtime;

use std::{fmt, time::Duration};

pub use windows::Win32::Graphics::Direct3D11::ID3D11Device;

pub use gpu::Texture;
pub use playback::{Playback, Timed};

pub struct Frame {
    /// NV12, the picture's own size; back to the decoder once the frame is dropped.
    pub texture: Texture,
    pub width: u32,
    pub height: u32,
    /// From the start of the playback; it keeps growing across loops.
    pub at: Duration,
}

/// An AV1 clip on a Windows with no AV1 decoder: Windows 10 and Windows 11 before 24H2 lack it until the user adds
/// Microsoft's free extension.
#[derive(Debug)]
pub struct NoAv1Decoder;

impl fmt::Display for NoAv1Decoder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("no AV1 decoder: Microsoft's AV1 Video Extension adds one")
    }
}

impl std::error::Error for NoAv1Decoder {}

impl Timed for Frame {
    fn at(&self) -> Duration {
        self.at
    }
}
