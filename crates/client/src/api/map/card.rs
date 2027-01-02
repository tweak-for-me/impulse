use std::fmt::{self, Write};

use comrak::{
    Arena,
    html::{self, ChildRendering},
    nodes::{Node, NodeValue},
    try_parse_document,
};

use super::{CARD_BYTES, MapIndex, MapTeleport, encode};
use crate::map::{Content, Destination, PinRef, note};

const TEXT_BYTES: usize = 64 << 10;
const MAX_NODES: usize = 2048;

#[derive(serde::Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct MapCard {
    pub teleport: Option<MapTeleport>,
    description_html: String,
    pub position: Option<[Option<f64>; 3]>,
    pub pictures: usize,
}

impl MapIndex {
    /// Capture only the selected pin. Parse its markdown off the UI thread.
    pub fn card(&self, content: &Content, handle: u32) -> Option<impl FnOnce() -> MapCard + Send + use<>> {
        let pin = self.resolve(content, handle)?.1;
        let pictures = self.photos(content, pin).count();
        let (text, position) = match pin {
            PinRef::Map(pin) => (&pin.description, pin.position),
            PinRef::Mine(pin) => (&pin.description, pin.position_on(content.map())),
        };
        let position = position.map(|axes| axes.map(|v| v.is_finite().then_some(v)));
        let text = if text.len() <= TEXT_BYTES { text.to_owned() } else { String::new() };
        let teleport = pin.destination(content.map()).map(|to| match to {
            Destination::Plane(_) => MapTeleport::NeedsHeight,
            _ => MapTeleport::Position,
        });
        Some(move || MapCard { description_html: description(&text), position, pictures, teleport })
    }
}

impl MapCard {
    pub fn encode(mut self) -> anyhow::Result<Vec<u8>> {
        encode(&self, CARD_BYTES).or_else(|_| {
            self.description_html.clear();
            encode(&self, CARD_BYTES)
        })
    }
}

fn description(text: &str) -> String {
    if text.is_empty() {
        return String::new();
    }
    let mut options = note::markdown();
    options.render.hardbreaks = true;
    let arena = Arena::new();
    // A short row expands to one node per column, including the missing cells.
    let full = || arena.len() > MAX_NODES;
    let Ok(root) = try_parse_document(&arena, text, &options, &full) else { return String::new() };
    if full() {
        return String::new();
    }
    let mut out = String::new();
    html::format_document_with_formatter(root, &options, &mut out, &Default::default(), render, ()).map(|()| out).unwrap_or_default()
}

// Destinations may contain private pin ids and media locations. Only emit the label.
fn render(out: &mut html::Context<()>, node: Node<'_>, entering: bool) -> Result<ChildRendering, fmt::Error> {
    match &node.data().value {
        NodeValue::Link(link) | NodeValue::Image(link) => {
            let label = node.collect_text();
            let url = link.url.trim();
            if ["", "mailto:", "http://", "https://"].iter().any(|prefix| url.strip_prefix(prefix) == Some(label.trim())) {
                return Ok(ChildRendering::Skip);
            }
            if matches!(node.data().value, NodeValue::Link(_)) {
                out.write_str(if entering { "<span>" } else { "</span>" })?;
            }
        }
        NodeValue::HtmlInline(tag) => {
            if entering && matches!(tag.to_ascii_lowercase().as_str(), "<br>" | "<br/>" | "<br />") {
                out.write_str("<br>")?;
            }
        }
        NodeValue::HtmlBlock(_) | NodeValue::Raw(_) => return Ok(ChildRendering::Skip),
        NodeValue::Table(_) => {
            if entering {
                out.write_str("<div>")?;
            }
            html::format_node_default(out, node, entering)?;
            if !entering {
                out.write_str("</div>")?;
            }
        }
        _ => return html::format_node_default(out, node, entering),
    }
    Ok(ChildRendering::HTML)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tables_keep_inline_styles_empty_cells_and_surrounding_text() {
        let html = description("Before\n\nOrder | Details\n--- | ---\n**008** | [Previous](pin:private)\n009 | A \\| B\n010\n\nAfter");
        assert!(html.starts_with("<p>Before</p>") && html.trim_end().ends_with("<p>After</p>"));
        assert!(html.split_once("<div>").unwrap().1.trim_start().starts_with("<table>"));
        assert!(html.contains("<th>Order</th>") && html.contains("<th>Details</th>"));
        assert!(html.contains("<td><strong>008</strong></td>") && html.contains("<td><span>Previous</span></td>"));
        assert!(html.contains("<td>A | B</td>") && html.contains("<td></td>"));
        assert!(!html.contains("private"));
    }

    #[test]
    fn only_labels_and_escaped_text_reach_the_panel() {
        let html = description(
            "[Go][ref] ![Gate](private.png) <img src='private'> `</b>`\n\n[ref]: pin:private \"private\"\n\n\
             <script>private</script>\n\n<https://private.test> www.private.test https://private.test/a \
             private@private.test [**pin:private**](pin:private) <https://private.test/path&#32;>",
        );
        assert!(html.contains("<span>Go</span> Gate") && html.contains("&lt;/b&gt;"));
        for hidden in ["private", "<script", "<img", "href=", "src="] {
            assert!(!html.contains(hidden), "{html}");
        }
    }

    #[test]
    fn lists_keep_their_numbers_breaks_and_checkmarks() {
        let html = description("3. `Key`<br>~~Wait~~\n\n- [x] Gate\n- [ ] Key");
        assert!(html.contains("<ol start=\"3\">") && html.contains("<code>Key</code><br><del>Wait</del>"));
        assert_eq!(html.matches("<input").count(), 2);
        assert_eq!(html.matches("checked=\"").count(), 1);
    }

    #[test]
    fn oversized_descriptions_do_not_crowd_out_the_card() {
        assert!(description(&"**a** b ".repeat(1000)).is_empty());
        let sparse = format!("{}\n{}\n{}", "a|".repeat(100), "---|".repeat(100), "a|\n".repeat(5000));
        assert!(description(&sparse).is_empty());
        let card = MapCard { description_html: description(&"&".repeat(TEXT_BYTES)), position: None, pictures: 1, teleport: None };
        let json: serde_json::Value = serde_json::from_slice(&card.encode().unwrap()).unwrap();
        assert_eq!(json["description_html"], "");
        assert_eq!(json["pictures"], 1);
    }
}
