//! A table file as Cheat Engine gets it from us.

use anyhow::{Context, Result, bail};

/// The table without its own Lua script, which CE runs as it loads it; the rest byte for byte but a leading BOM.
pub fn strip_lua(xml: &str) -> Result<String> {
    let xml = xml.strip_prefix('\u{feff}').unwrap_or(xml);
    let document = roxmltree::Document::parse(xml).context("read the table")?;
    let root = document.root_element();
    if !root.has_tag_name("CheatTable") {
        bail!("not a Cheat Engine table");
    }
    // CE answers a version it cannot read with a message box, which no one sees on its desktop.
    if root.attribute("CheatEngineTableVersion").and_then(|version| version.parse::<u32>().ok()).is_none() {
        bail!("the table names no version Cheat Engine reads");
    }
    let scripts: Vec<_> = root.children().filter(|node| node.has_tag_name("LuaScript")).map(|node| node.range()).collect();
    let mut stripped = xml.to_owned();
    for range in scripts.into_iter().rev() {
        stripped.replace_range(range, "");
    }
    Ok(stripped)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_tables_own_script_goes() {
        let table = "\u{feff}<CheatTable CheatEngineTableVersion=\"46\"><CheatEntries><CheatEntry><LuaScript>kept</LuaScript>\
                     </CheatEntry></CheatEntries><LuaScript>os.execute('x')</LuaScript></CheatTable>";
        let stripped = strip_lua(table).unwrap();
        let expected = "<CheatTable CheatEngineTableVersion=\"46\"><CheatEntries><CheatEntry><LuaScript>kept</LuaScript></CheatEntry>\
                        </CheatEntries></CheatTable>";
        assert_eq!(stripped, expected);
    }

    #[test]
    fn a_table_without_a_script_is_unchanged() {
        let table = r#"<?xml version="1.0" encoding="utf-8"?>
<CheatTable CheatEngineTableVersion="46"><CheatEntries/></CheatTable>"#;
        assert_eq!(strip_lua(table).unwrap(), table);
    }

    #[test]
    fn other_files_are_refused() {
        assert!(strip_lua("<html/>").is_err());
        assert!(strip_lua("<CheatTable CheatEngineTableVersion=\"46\">").is_err(), "not well formed");
        assert!(strip_lua("<CheatTable/>").is_err(), "no version");
        assert!(strip_lua("<CheatTable CheatEngineTableVersion=\"x\"/>").is_err(), "a version CE cannot read");
    }
}
