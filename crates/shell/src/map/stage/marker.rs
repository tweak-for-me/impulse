//! A pin's marker on the stage: its shape and its icon, snapped to whole device pixels.

use std::sync::Arc;

use client::map::state::Face;
use gpui_kit::{App, Bounds, Corners, RenderImage, Window, point, px, size};

use super::Stage;
use crate::map::markers::{GroupIcon, Look, Marker, MarkerPalette, PICTURE, TIP};
use map_scene::camera::Pixel;

impl Stage {
    /// A marker in `face`: a glyph on it, or a picture over its head; with none, the default mark. Its tip on `tip`.
    pub(super) fn paint_grouped(
        &mut self,
        marker: Marker,
        face: Option<&Face>,
        tip: Pixel,
        palette: MarkerPalette,
        window: &mut Window,
        cx: &App,
    ) {
        let icon = self.board.read(cx).icon(face, cx);
        let (look, found) = (marker.look, marker.found);
        let (scale, device) = (look.scale(), window.scale_factor());
        if let Some(image) = self.images.marker(marker, icon, device, palette, cx) {
            self.paint_snapped(image, (tip.0 - TIP.0 * scale, tip.1 - TIP.1 * scale), false, window);
        }
        let GroupIcon::Picture(face, picture) = icon else { return };
        let (left, top, side) = PICTURE;
        // Selected, the head turns bright: the picture takes the mark's ink, as a glyph does.
        let tint = (look == Look::Selected).then(|| marker.ink(palette));
        let image = self.images.picture(face, picture, (side * scale * f64::from(device)).round() as u32, tint);
        let corner = (tip.0 - (TIP.0 - left) * scale, tip.1 - (TIP.1 - top) * scale);
        // Gray as the faded shape under it, once found.
        self.paint_snapped(image, corner, found && look != Look::Selected, window);
    }

    /// An image made at device pixels, its top left at `corner` on a whole device pixel so it stays sharp.
    fn paint_snapped(&self, image: Arc<RenderImage>, corner: Pixel, gray: bool, window: &mut Window) {
        let device = window.scale_factor();
        let snap = |at: f64| ((at * f64::from(device)).round() / f64::from(device)) as f32;
        let corner = self.bounds.origin + point(px(snap(corner.0)), px(snap(corner.1)));
        let (pixels, shrink) = (image.size(0), 1. / device);
        let rect = Bounds::new(corner, size(px(pixels.width.0 as f32 * shrink), px(pixels.height.0 as f32 * shrink)));
        let _ = window.paint_image(rect, rect, Corners::default(), image, 0, gray);
    }
}
