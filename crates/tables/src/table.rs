//! A table file as Cheat Engine gets it from us.

use anyhow::{Context, Result, bail};

/// The newest version CE reads for more than a message box: older tables wait on the threads they start.
const OLD: u32 = 30;

/// The table without its own Lua script, which CE runs as it loads it, nor a version CE would answer with a message
/// box no one sees on its desktop (newer than CE, or no number); the rest byte for byte but a leading BOM.
pub fn for_ce(xml: &str) -> Result<String> {
    let xml = xml.strip_prefix('\u{feff}').unwrap_or(xml);
    let document = roxmltree::Document::parse(xml).context("read the table")?;
    let root = document.root_element();
    if !root.has_tag_name("CheatTable") {
        bail!("not a Cheat Engine table");
    }
    let version = root.attributes().filter(|attribute| {
        attribute.name() == "CheatEngineTableVersion" && !attribute.value().parse::<u32>().is_ok_and(|version| version <= OLD)
    });
    let scripts = root.children().filter(|node| node.has_tag_name("LuaScript")).map(|node| node.range());
    // In document order: the start tag's attribute, then the scripts.
    let cuts: Vec<_> = version.map(|attribute| attribute.range()).chain(scripts).collect();
    let mut staged = xml.to_owned();
    for range in cuts.into_iter().rev() {
        staged.replace_range(range, "");
    }
    Ok(staged)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_tables_own_script_goes() {
        let table = "\u{feff}<CheatTable CheatEngineTableVersion=\"30\"><CheatEntries><CheatEntry><LuaScript>kept</LuaScript>\
                     </CheatEntry></CheatEntries><LuaScript>os.execute('x')</LuaScript></CheatTable>";
        let expected = "<CheatTable CheatEngineTableVersion=\"30\"><CheatEntries><CheatEntry><LuaScript>kept</LuaScript></CheatEntry>\
                        </CheatEntries></CheatTable>";
        assert_eq!(for_ce(table).unwrap(), expected);
    }

    #[test]
    fn a_table_without_a_script_is_unchanged() {
        let table = r#"<?xml version="1.0" encoding="utf-8"?>
<CheatTable CheatEngineTableVersion="12"><CheatEntries/></CheatTable>"#;
        assert_eq!(for_ce(table).unwrap(), table);
        assert_eq!(for_ce("<CheatTable/>").unwrap(), "<CheatTable/>");
    }

    #[test]
    fn a_version_ce_would_answer_with_a_message_box_goes() {
        let table = |version| format!("<CheatTable Other=\"1\" CheatEngineTableVersion=\"{version}\"><CheatEntries/></CheatTable>");
        let expected = "<CheatTable Other=\"1\" ><CheatEntries/></CheatTable>";
        assert_eq!((for_ce(&table("46")).unwrap(), for_ce(&table("x")).unwrap()), (expected.into(), expected.into()));
    }

    #[test]
    fn other_files_are_refused() {
        assert!(for_ce("<html/>").is_err());
        assert!(for_ce("<CheatTable CheatEngineTableVersion=\"46\">").is_err(), "not well formed");
    }
}
