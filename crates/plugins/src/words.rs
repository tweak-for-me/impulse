//! What a stranger's manifest or index may have shown: one line of plain text, a web address.

use anyhow::{Result, bail, ensure};
use url::Url;

pub const NAME: usize = 64;
pub const TITLE: usize = 96;
pub const LINE: usize = 160;
const ADDRESS: usize = 2048;

/// Whether `text` can be shown as it is: one line of at most `most` characters, each of them seen.
pub fn line(text: &str, most: usize) -> Result<()> {
    ensure!(!text.trim().is_empty(), "is empty");
    ensure!(text.chars().count() <= most, "is longer than {most} characters");
    ensure!(!text.contains(model::unseen), "has a character that cannot be seen");
    Ok(())
}

pub fn maybe_line(text: &Option<String>, most: usize) -> Result<()> {
    text.as_deref().map_or(Ok(()), |text| line(text, most))
}

/// `text` as a whole https address; `base` resolves a relative one.
pub fn address(text: &str, base: Option<&Url>) -> Result<Url> {
    ensure!(text.len() <= ADDRESS, "is longer than {ADDRESS} bytes");
    ensure!(!text.contains(model::unseen), "has a character that cannot be seen");
    let Ok(url) = Url::options().base_url(base).parse(text) else { bail!("is not an address") };
    ensure!(url.scheme() == "https" && url.has_host(), "is not an https address");
    ensure!(url.username().is_empty() && url.password().is_none(), "has a name or a password in it");
    Ok(url)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_has_no_character_that_hides_or_turns_the_rest() {
        assert!(line("Kartenfortschritt-Abgleich für Sammelnde", NAME).is_ok() && line("ボス攻略タイマー", 8).is_ok());
        for bad in ["", "  ", "a\nb", "invoice\u{202e}gpj.exe", "a\u{2066}b", "a\u{feff}", "tag\u{e0041}", "longer than"] {
            assert!(line(bad, 10).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn an_address_is_whole_or_relative_and_always_https_without_credentials() {
        let base = Url::parse("https://raw.githubusercontent.com/a/b/HEAD/index.json").unwrap();
        let at = |text: &str| address(text, Some(&base)).map(String::from).ok();
        assert_eq!(at("icons/a.png").as_deref(), Some("https://raw.githubusercontent.com/a/b/HEAD/icons/a.png"));
        assert_eq!(at("//cdn.example/a.png").as_deref(), Some("https://cdn.example/a.png"));
        for bad in ["http://a.example/x", "file:///c:/x", "javascript:alert(1)", "https://me:pw@a.example/", "data:text/html,x", "https://"]
        {
            assert_eq!(at(bad), None, "{bad}");
        }
        assert!(address("icons/a.png", None).is_err());
    }
}
