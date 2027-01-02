use model::styles::Mark;
use resvg::{tiny_skia, usvg};
use roxmltree::{Document, ParsingOptions};
use svgtypes::{NumberListParser, PathParser, TransformListParser};

const SVG: &str = "http://www.w3.org/2000/svg";
const MAX: usize = 16 << 10;

/// Only closed, local geometry goes between the host's SVG and its icon.
pub fn read(text: &str) -> Result<Mark, String> {
    if text.len() > MAX {
        return Err("line 1: a mark takes at most 16 KB".into());
    }
    let options = ParsingOptions { nodes_limit: 384, ..Default::default() };
    let doc = Document::parse_with_options(text, options).map_err(|e| format!("line {}: {e}", e.pos().row))?;
    let root = doc.root_element();
    let error = |at, why: &str| format!("line {}: {why}", doc.text_pos_at(at).row);
    let bad = |why: &str| error(root.range().start, why);
    if !root.has_tag_name((SVG, "svg")) {
        return Err(bad("expected svg with xmlns=\"http://www.w3.org/2000/svg\""));
    }
    // Its shapes are drawn inside a root of ours, which knows no prefix.
    if root.namespaces().any(|space| space.name().is_some() && space.uri() == SVG) {
        return Err(bad("expected plain svg elements, without a prefix"));
    }
    let [left, top, width, height] = fields(root.attribute("viewBox")).ok_or_else(|| bad("viewBox needs left, top, width and height"))?;
    if !(8. ..=64.).contains(&width) || !(8. ..=64.).contains(&height) || !(-width..=0.).contains(&left) || !(-height..=0.).contains(&top) {
        return Err(bad("the viewBox must contain 0,0 and measure 8 to 64 units each way"));
    }
    let [x, y, side] = fields(root.attribute("data-icon")).ok_or_else(|| bad("data-icon needs the icon's left, top and side"))?;
    if !(4. ..=40.).contains(&side) || x < left || y < top || x + side > left + width || y + side > top + height {
        return Err(bad("the icon must fit inside the viewBox and measure 4 to 40 units"));
    }
    let mut count = 0;
    let mut commands = 0;
    for node in doc.descendants() {
        let at = node.range().start;
        if node.is_pi() || node.is_text() && !node.text().unwrap_or_default().trim().is_empty() {
            return Err(error(at, "a mark takes shapes, not text or instructions"));
        }
        if !node.is_element() {
            continue;
        }
        count += 1;
        if count > 96 || node.ancestors().filter(|n| n.has_tag_name("g")).count() > 8 {
            return Err(error(at, "a mark takes at most 96 elements and 8 nested groups"));
        }
        let tag = node.tag_name();
        if node != root
            && (tag.namespace() != Some(SVG)
                || !matches!(tag.name(), "g" | "circle" | "ellipse" | "path" | "rect" | "line" | "polygon" | "polyline"))
        {
            return Err(error(at, "only groups, paths and plain shapes are allowed"));
        }
        for attr in node.attributes() {
            let value = attr.value();
            let name = attr.name();
            let valid = if node == root {
                matches!(name, "viewBox" | "data-icon")
            } else {
                match name {
                    "fill" | "stroke" => matches!(value, "none" | "{fill}" | "{rim}") || value.parse::<svgtypes::Color>().is_ok(),
                    "fill-rule" => matches!(value, "nonzero" | "evenodd"),
                    "stroke-linecap" => matches!(value, "butt" | "round" | "square"),
                    "stroke-linejoin" => matches!(value, "round" | "bevel" | "miter"),
                    "opacity" | "fill-opacity" | "stroke-opacity" => value.parse::<f32>().is_ok_and(|v| (0. ..=1.).contains(&v)),
                    "stroke-width" | "width" | "height" | "rx" | "ry" | "r" => {
                        value.parse::<f32>().is_ok_and(|v| (0. ..=128.).contains(&v))
                    }
                    "cx" | "cy" | "x" | "y" | "x1" | "x2" | "y1" | "y2" => value.parse::<f32>().is_ok_and(|v| v.abs() <= 256.),
                    "transform" => TransformListParser::from(value).enumerate().all(|(i, t)| i < 8 && t.is_ok()),
                    "d" if tag.name() == "path" => {
                        !value.is_empty()
                            && PathParser::from(value).all(|segment| {
                                commands += 1;
                                segment.is_ok()
                            })
                    }
                    "points" if matches!(tag.name(), "polygon" | "polyline") => {
                        let mut numbers = 0usize;
                        let valid = NumberListParser::from(value).all(|n| {
                            numbers += 1;
                            n.is_ok_and(|n| n.abs() <= 256.)
                        });
                        commands += numbers / 2;
                        valid && numbers.is_multiple_of(2) && numbers >= if tag.name() == "polygon" { 6 } else { 4 }
                    }
                    _ => false,
                }
            };
            if commands > 512 {
                return Err(error(at, "a mark takes at most 512 path segments and points"));
            }
            if !valid || attr.namespace().is_some() || text[attr.range()].contains('&') {
                return Err(error(attr.range().start, &format!("invalid or unsupported {name} in a plain SVG mark")));
            }
        }
    }
    let sample = text.replace("{fill}", "#123456").replace("{rim}", "#ffffff");
    let tree = usvg::Tree::from_str(&sample, &usvg::Options::default()).map_err(|_| bad("cannot draw this SVG"))?;
    let mut image = tiny_skia::Pixmap::new(64, 64).unwrap();
    resvg::render(&tree, tiny_skia::Transform::identity(), &mut image.as_mut());
    if image.data().iter().all(|v| *v == 0) {
        return Err(bad("no visible shape inside the viewBox"));
    }
    let svg = root.children().filter(|n| n.is_element()).map(|n| &text[n.range()]).collect();
    Ok(Mark { view: [left, top, width, height], icon: [x, y, side], svg })
}

fn fields<const N: usize>(value: Option<&str>) -> Option<[f64; N]> {
    let mut words = value?.split_ascii_whitespace();
    let mut values = [0.; N];
    for v in &mut values {
        *v = words.next()?.parse::<f64>().ok().filter(|v| v.is_finite())?;
    }
    words.next().is_none().then_some(values)
}

#[cfg(test)]
mod tests {
    use super::*;

    const OPEN: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="-16 -32 32 32" data-icon="-8 -24 16">"#;
    const SIGN: &str = r#"<circle cy="-16" r="14" fill="{fill}" stroke="{rim}"/>"#;

    #[test]
    fn only_local_shapes_reach_a_sprite() {
        let mark = |shape: &str| read(&format!("{OPEN}\n{SIGN}\n{shape}</svg>"));
        assert_eq!(mark("").unwrap().svg, SIGN);
        for bad in [
            "<script/>",
            "<polygon points='0,0 1,2 2,3 invalid'/>",
            "<polyline points='1,2 3,4 5'/>",
            "<image href='file:///x'/>",
            "<text/>",
            "<filter/>",
            "<a/>",
            "<path fill='url(#x)'/>",
            "<g onclick='x'/>",
            "<use/>",
            "<path d='M nonsense'/>",
            "<circle style='font:inherit'/>",
        ] {
            assert!(mark(bad).is_err_and(|e| e.starts_with("line 3:")), "{bad}");
        }
        assert!(mark(&SIGN.repeat(96)).is_err());
        assert!(mark(&" ".repeat(MAX)).is_err());
        assert!(mark(&format!("<path d='M0 0 {}'/>", "L2 4 ".repeat(512))).is_err());
        let prefixed = format!("{OPEN}<s:circle r='4'/></svg>").replace("<svg ", &format!("<svg xmlns:s='{SVG}' "));
        assert!(read(&prefixed).is_err_and(|e| e.contains("prefix")));
        for bad in ["NaN -14 8", "0 -10 20", "0 0 -2"] {
            assert!(read(&format!("{OPEN}{SIGN}</svg>").replace("-8 -24 16", bad)).is_err());
        }
    }
}
