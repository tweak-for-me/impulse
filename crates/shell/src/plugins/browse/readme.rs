use std::sync::Arc;

use client::plugins::{Plugins, Readme};
use gpui_kit::{App, ImageSource, ScrollHandle, SharedString, prelude::*, retain_all};
use tweak_ui::{
    Text, tokens,
    widgets::{MeasuredRows, Row, Rows, rows, strict_markdown, text},
};

use crate::ui::open_web;

pub(super) struct Article {
    source: Arc<Readme>,
    blocks: Arc<[Block]>,
}

struct Block {
    body: SharedString,
    literal: bool,
}

impl Article {
    pub fn new(mut source: Readme) -> Self {
        let blocks = split(std::mem::take(&mut source.text));
        Self { source: Arc::new(source), blocks: blocks.into() }
    }

    pub fn show(&self, client: Arc<Plugins>, scroll: ScrollHandle, cx: &App) -> Rows {
        let blocks = self.blocks.clone();
        let source = self.source.clone();
        let run = MeasuredRows {
            scroll,
            count: blocks.len(),
            revision: 0,
            estimate: tokens(cx).px(240.),
            tabs: Default::default(),
            retain: vec![],
        };
        rows().flush().measured(
            "article",
            run,
            |i, _| i.into(),
            move |i, _, cx| {
                let section = &blocks[i];
                if section.literal {
                    return Row::from(text(Text::Body, section.body.clone(), cx));
                }
                let (client, images, links) = (client.clone(), source.clone(), source.clone());
                let block = strict_markdown(
                    ("readme", i),
                    section.body.clone(),
                    move |url| client.readme_picture(&images, url).map(|url| ImageSource::from(SharedString::from(url))),
                    cx,
                )
                .on_link_click(move |url, _, _, cx| {
                    if let Some(url) = links.link(url) {
                        open_web(&url, cx)
                    }
                });
                Row::from(gpui_kit::div().image_cache(retain_all(("pictures", i))).child(block))
            },
        )
    }
}

// A blank line outside a code fence is a natural break for a long document. Keep small documents intact.
fn split(source: String) -> Vec<Block> {
    const BLOCK: usize = 4096;
    if source.len() <= BLOCK {
        return vec![Block { body: source.into(), literal: false }];
    }
    let mut chunks = Vec::new();
    let mut add = |mut section: &str| {
        // A single giant paragraph or fence has no safe Markdown cut. Never interpret a fragment as a new link or image.
        let literal = section.len() > 4 * BLOCK;
        while !section.is_empty() {
            let end = if literal { section.floor_char_boundary(BLOCK) } else { section.len() };
            chunks.push(Block { body: section[..end].to_owned().into(), literal });
            section = &section[end..];
        }
    };
    let (mut from, mut end, mut last) = (0, 0, 0);
    let mut fence = None;
    for line in source.split_inclusive('\n') {
        let text = line.trim();
        if let Some((marker, width)) = fence {
            if text.len() >= width && text.trim_matches(marker).is_empty() {
                fence = None;
            }
        } else if text.starts_with("```") || text.starts_with("~~~") {
            let marker = text.as_bytes()[0] as char;
            fence = Some((marker, text.len() - text.trim_start_matches(marker).len()));
        }
        end += line.len();
        if fence.is_none() && text.is_empty() {
            last = end;
        }
        if end - from >= BLOCK && last > from {
            add(&source[from..last]);
            from = last;
        }
    }
    add(&source[from..]);
    chunks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_megabyte_with_fifty_pictures_is_read_in_small_sections() {
        let part = format!("![Map](pic.png)\n\n{}", "A paragraph of notes.\n\n".repeat(912));
        let source = part.repeat(50);
        let blocks = split(source.clone());
        assert!(blocks.len() > 200);
        assert!(blocks.iter().all(|s| !s.literal && s.body.len() < 4200));
        assert_eq!(blocks.iter().map(|s| s.body.as_ref()).collect::<String>(), source);
    }

    #[test]
    fn a_fence_with_no_break_stays_bounded_and_cannot_start_a_picture() {
        let source = format!("```\n{}\n![Not a picture](pic.png)\n```", "文".repeat(340_000));
        let blocks = split(source.clone());
        assert!(blocks.iter().all(|s| s.literal && s.body.len() <= 4096));
        assert_eq!(blocks.iter().map(|s| s.body.as_ref()).collect::<String>(), source);
    }

    #[test]
    fn a_picture_in_a_code_sample_stays_inside_the_fence() {
        let example = format!("````md\n{}\n```\n\n![Not a picture](pic.png)\n````\n\n", "x\n\n".repeat(1800));
        let blocks = split(format!("Intro\n\n{example}End"));
        assert!(blocks.iter().any(|s| !s.literal && s.body.contains(&example)));
    }
}
