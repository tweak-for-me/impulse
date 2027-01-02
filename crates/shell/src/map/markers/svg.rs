//! Pictures made of SVG, and the text in them, measured by what draws it.

use std::{borrow::Cow, fmt::Display, sync::Arc};

use gpui_kit::{App, DevicePixels, RenderImage, SvgSize, SvgTextFont, size};

pub const FAMILY: &str = "Segoe UI, sans-serif";

pub struct TextRun<'a> {
    pub text: Cow<'a, str>,
    pub size: f32,
    pub weight: &'static str,
    pub opacity: f32,
    pub left: f32,
}

impl TextRun<'_> {
    /// In the middle of a line this `tall`.
    pub fn svg(&self, tall: f32) -> String {
        let &Self { size, weight, opacity, left, .. } = self;
        let (text, line) = (escaped(&self.text), tall / 2. + size * 0.36);
        format!(
            r##"<text xml:space="preserve" x="{left}" y="{line}" font-family="{FAMILY}" font-size="{size}" font-weight="{weight}" fill="#fff" fill-opacity="{opacity}">{text}</text>"##
        )
    }

    pub fn width(&self, cx: &App) -> Option<f32> {
        self.measured(&self.text, cx)
    }

    fn measured(&self, text: &str, cx: &App) -> Option<f32> {
        let font = SvgTextFont { family: FAMILY, size: self.size, weight: self.weight, style: "normal" };
        cx.svg_renderer().measure_text_width(text, &font).ok()
    }

    pub fn cut_to(mut self, room: f32, cx: &App) -> Self {
        let goes = |text: &str| self.measured(text, cx).is_none_or(|width| width <= room);
        if !goes(&self.text) {
            let cut = |end: usize| format!("{}…", self.text[..end].trim_end());
            let ends: Vec<_> = self.text.char_indices().map(|(end, _)| end).collect();
            let most = ends.partition_point(|&end| goes(&cut(end)));
            self.text = cut(ends[most.saturating_sub(1)]).into();
        }
        self
    }
}

pub fn escaped(text: &str) -> String {
    text.replace('&', "&#38;").replace('<', "&#60;").replace('>', "&#62;")
}

/// `view`: the left, the top, the width and the height of `body` that are seen.
pub(super) fn document<N: Display>([left, top, width, height]: [N; 4], body: &str) -> String {
    format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="{left} {top} {width} {height}">{body}</svg>"#)
}

/// `body` as `document` takes it, `scale` pixels to its unit.
pub fn picture(view: [f32; 4], body: &str, scale: f32, cx: &App) -> Option<Arc<RenderImage>> {
    let [_, _, width, height] = view.map(|side| (side * scale).round() as u32);
    render(&document(view, body), width, height, cx)
}

pub(super) fn render(svg: &str, width: u32, height: u32, cx: &App) -> Option<Arc<RenderImage>> {
    raster(svg, width, height, &cx.svg_renderer())
}

pub(super) fn raster(svg: &str, width: u32, height: u32, renderer: &gpui_kit::SvgRenderer) -> Option<Arc<RenderImage>> {
    let parsed = renderer.parse_svg(svg.as_bytes()).map_err(|e| log::debug!("map icon: {e}")).ok()?;
    let exact = SvgSize::ExactSize(size(DevicePixels(width as i32), DevicePixels(height as i32)));
    renderer.render_parsed(&parsed, exact).ok()
}

#[test]
fn no_text_ends_what_it_is_in() {
    assert_eq!(escaped("A]]>B & <C>"), "A]]&#62;B &#38; &#60;C&#62;");
}
