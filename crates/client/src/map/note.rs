//! A pin's note, the source's or the user's: Markdown everywhere it shows.

use comrak::{Arena, Options, nodes::NodeValue, parse_document};

// More than any preview shows; a pack's note may be far longer.
const PREVIEW_BYTES: usize = 1 << 10;

pub(crate) fn markdown() -> Options<'static> {
    let mut options = Options::default();
    options.extension.table = true;
    options.extension.autolink = true;
    options.extension.strikethrough = true;
    options.extension.tasklist = true;
    options
}

/// What a note starts with, in one plain line: no tables, which say little without their lines.
pub fn plain(note: &str) -> String {
    let arena = Arena::new();
    let root = parse_document(&arena, &note[..note.floor_char_boundary(PREVIEW_BYTES)], &markdown());
    let blocks = root.descendants().filter(|node| matches!(node.data().value, NodeValue::Paragraph | NodeValue::Heading(_)));
    let said: Vec<String> = blocks.map(|block| block.collect_text().trim().to_owned()).filter(|text| !text.is_empty()).collect();
    said.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_and_emphasis_leave_their_words() {
        assert_eq!(plain("\n**Read** [Fallout](https://w/Fallout_(series)) or [Gate][g].\n\n[g]: pin:a"), "Read Fallout or Gate.");
        assert_eq!(plain("Use the red_key, _not_ ~~this~~"), "Use the red_key, not this");
    }

    #[test]
    fn rules_empty_headings_and_tables_are_skipped() {
        let note = "***\n#\n|Reward|\n|:-:|\n|EXP|\n##\n***NOTE:***\n- *Explore the land*\n- Rest";
        assert_eq!(plain(note), "NOTE: Explore the land Rest");
        assert_eq!(plain("***\n#\n"), "");
    }

    #[test]
    fn signs_that_mark_nothing_stay() {
        assert_eq!(plain("\n Lift #2 > [A]*\nNext floor"), "Lift #2 > [A]* Next floor");
    }

    #[test]
    fn a_long_note_is_cut_between_letters() {
        assert!(plain(&"\u{436}".repeat(PREVIEW_BYTES)).len() <= PREVIEW_BYTES);
        assert_eq!(plain(&"\n".repeat(PREVIEW_BYTES * 2)), "");
    }
}
