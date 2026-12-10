//! Icons drawn by the app, for the notification area and the window, in place of the executable's.

use std::{io, mem, ptr, slice};

use windows_sys::Win32::{
    Foundation::HWND,
    Graphics::Gdi::{BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CreateBitmap, CreateDIBSection, DIB_RGB_COLORS, DeleteObject},
    UI::{
        HiDpi::{GetDpiForWindow, GetSystemMetricsForDpi},
        WindowsAndMessaging::{
            CreateIconIndirect, DestroyIcon, HICON, ICON_BIG, ICON_SMALL, ICONINFO, SM_CXICON, SM_CXSMICON, SendMessageW, WM_GETICON,
            WM_SETICON,
        },
    },
};

/// Pixels of a square icon of the side asked: rows of straight RGBA.
pub type Draw<'a> = &'a dyn Fn(u32) -> Vec<u8>;

/// An icon made here; destroyed on drop.
pub(crate) struct Drawn(pub(crate) HICON);

impl Drawn {
    pub(crate) fn new(side: i32, draw: Draw) -> io::Result<Self> {
        let rgba = draw(side as u32);
        if side <= 0 || rgba.len() != (side * side * 4) as usize {
            return Err(io::Error::other("the icon's pixels do not fill its size"));
        }
        // SAFETY: plain data, valid all zero.
        let mut info: BITMAPINFO = unsafe { mem::zeroed() };
        info.bmiHeader.biSize = mem::size_of::<BITMAPINFOHEADER>() as u32;
        info.bmiHeader.biWidth = side;
        // Negative: rows from the top, as `draw` gives them.
        info.bmiHeader.biHeight = -side;
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        info.bmiHeader.biCompression = BI_RGB;
        let mut bits = ptr::null_mut();
        // SAFETY: `info` is a full header; `bits` gets the section's pixels.
        let color = unsafe { CreateDIBSection(ptr::null_mut(), &info, DIB_RGB_COLORS, &mut bits, ptr::null_mut(), 0) };
        if color.is_null() {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: the section holds `side` rows of `side` 4-byte pixels, `rgba.len()` bytes, until it is deleted below.
        let pixels = unsafe { slice::from_raw_parts_mut(bits.cast::<u8>(), rgba.len()) };
        for (to, from) in pixels.as_chunks_mut::<4>().0.iter_mut().zip(rgba.as_chunks::<4>().0) {
            *to = [from[2], from[1], from[0], from[3]];
        }
        // The alpha draws the shape; the mask, set where a pixel is clear, is for what draws by it alone.
        let (side_px, stride) = (side as usize, (side as usize).div_ceil(16) * 2);
        let mut mask_bits = vec![0u8; stride * side_px];
        for (at, _) in rgba.as_chunks::<4>().0.iter().enumerate().filter(|(_, pixel)| pixel[3] == 0) {
            let (y, x) = (at / side_px, at % side_px);
            mask_bits[y * stride + x / 8] |= 0x80 >> (x % 8);
        }
        // SAFETY: `side` rows of word-aligned 1-bit pixels, copied by the call.
        let mask = unsafe { CreateBitmap(side, side, 1, 1, mask_bits.as_ptr().cast()) };
        // SAFETY: plain call; the icon keeps its own copies of the bitmaps.
        let icon = unsafe { CreateIconIndirect(&ICONINFO { fIcon: 1, xHotspot: 0, yHotspot: 0, hbmMask: mask, hbmColor: color }) };
        for bitmap in [mask, color] {
            // SAFETY: made above and used no more; a null one only fails the call.
            unsafe { DeleteObject(bitmap) };
        }
        if icon.is_null() { Err(io::Error::last_os_error()) } else { Ok(Self(icon)) }
    }
}

impl Drop for Drawn {
    fn drop(&mut self) {
        // SAFETY: the handle is ours and no longer set anywhere.
        unsafe { DestroyIcon(self.0) };
    }
}

/// The window's own icons (title bar, taskbar, Alt+Tab); the window shows them while this lives.
pub struct WindowIcon {
    window: HWND,
    small: Drawn,
    big: Drawn,
}

impl Drop for WindowIcon {
    fn drop(&mut self) {
        // A window still showing them (Impulse quits before it is gone) is left with none, not destroyed ones.
        for (kind, icon) in [(ICON_SMALL, &self.small), (ICON_BIG, &self.big)] {
            // SAFETY: a plain call; a stale handle only fails it.
            if unsafe { SendMessageW(self.window, WM_GETICON, kind as usize, 0) } == icon.0 as isize {
                // SAFETY: as above.
                unsafe { SendMessageW(self.window, WM_SETICON, kind as usize, 0) };
            }
        }
    }
}

/// Sets the window's icons as `draw` makes them at its DPI's sizes. Keep the value until the next one is set.
pub fn window_icon(window: isize, draw: Draw) -> io::Result<WindowIcon> {
    let window = window as HWND;
    // SAFETY: plain calls; a stale handle gives no DPI, and the system's is used.
    let dpi = unsafe { GetDpiForWindow(window) }.max(96);
    // SAFETY: a plain call.
    let side = |metric| unsafe { GetSystemMetricsForDpi(metric, dpi) };
    let (small, big) = (Drawn::new(side(SM_CXSMICON), draw)?, Drawn::new(side(SM_CXICON), draw)?);
    for (kind, icon) in [(ICON_SMALL, &small), (ICON_BIG, &big)] {
        // SAFETY: the icons outlive their use: the caller keeps them until the next ones are set.
        unsafe { SendMessageW(window, WM_SETICON, kind as usize, icon.0 as isize) };
    }
    Ok(WindowIcon { window, small, big })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_icon_is_made_only_from_pixels_that_fill_it() {
        let clear_corner = |side: u32| {
            let mut rgba = vec![255; (side * side * 4) as usize];
            rgba[3] = 0;
            rgba
        };
        assert!(!Drawn::new(16, &clear_corner).unwrap().0.is_null());
        assert!(Drawn::new(16, &|_| vec![0; 4]).is_err());
    }
}
