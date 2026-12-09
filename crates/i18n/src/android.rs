//! The Android app's cut of the dictionary: a locale's `android-*` messages as the `strings.xml` its resources take.

use fluent_syntax::{
    ast::{Entry, PatternElement},
    parser,
};

/// The Android app's messages: they ship alone, in its APK.
pub const ANDROID: &str = "android-";

/// `ftl`'s `android-*` messages as an Android `strings.xml`, leaving out those equal to `english`'s (Android falls back
/// to the English file); `None` when nothing is left. Plain text only: a placeable has no form there.
pub fn android_strings(ftl: &str, english: Option<&str>) -> Result<Option<String>, Vec<String>> {
    let own = texts(ftl)?;
    let english = english.map(texts).transpose()?.unwrap_or_default();
    let kept: Vec<_> = own.iter().filter(|text| !english.contains(text)).collect();
    if kept.is_empty() {
        return Ok(None);
    }
    let mut xml = String::from(concat!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n",
        "<!-- Made from locales/ by `IMPULSE_BLESS=1 cargo test -p checks android`: edit the .ftl, not this. -->\n",
        "<resources>\n",
    ));
    for (id, text) in kept {
        xml.push_str(&format!("    <string name=\"{}\">{}</string>\n", id.replace('-', "_"), escape(text)));
    }
    xml.push_str("</resources>\n");
    Ok(Some(xml))
}

/// The resource folder's language qualifier: `pt-BR` is `pt-rBR`, Indonesian keeps Android's old `in`.
pub fn android_qualifier(tag: &str) -> String {
    match tag {
        "id" => "in".into(),
        _ => tag.replacen('-', "-r", 1),
    }
}

/// Each `android-*` message's id and text, in file order.
fn texts(ftl: &str) -> Result<Vec<(String, String)>, Vec<String>> {
    let resource =
        parser::parse(ftl).map_err(|(_, errors)| errors.iter().map(|error| format!("does not parse: {error:?}")).collect::<Vec<_>>())?;
    let mut texts = Vec::new();
    let mut problems = Vec::new();
    for entry in resource.body {
        let Entry::Message(message) = entry else { continue };
        let id = message.id.name;
        if !id.starts_with(ANDROID) {
            continue;
        }
        let elements = message.value.map(|value| value.elements).unwrap_or_default();
        let text: Option<String> = elements
            .iter()
            .map(|element| match element {
                PatternElement::TextElement { value } => Some(*value),
                PatternElement::Placeable { .. } => None,
            })
            .collect();
        match text {
            Some(_) if !message.attributes.is_empty() => problems.push(format!("{id}: no attributes in the Android app's texts")),
            Some(text) => texts.push((id.to_owned(), text)),
            None => problems.push(format!("{id}: plain text only in the Android app's texts")),
        }
    }
    if problems.is_empty() { Ok(texts) } else { Err(problems) }
}

/// XML's and Android's own escapes: quotes, a backslash, a leading `@` or `?`, a line break, and the whitespace Android
/// would collapse.
fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 8);
    if text.starts_with(['@', '?']) {
        out.push('\\');
    }
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '\\' => out.push_str("\\\\"),
            '\'' => out.push_str("\\'"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            ' ' if out.ends_with(' ') => out.push_str("\\u0020"),
            _ => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_android_messages_escaped() {
        let ftl = "title = Desktop\nandroid-a = Can't reach \"it\" & <go>\nandroid-b = @home\n";
        let xml = android_strings(ftl, None).unwrap().unwrap();
        assert!(xml.contains("<string name=\"android_a\">Can\\'t reach \\\"it\\\" &amp; &lt;go&gt;</string>\n"));
        assert!(xml.contains("<string name=\"android_b\">\\@home</string>\n"));
        assert!(!xml.contains("Desktop"));
        let xml = android_strings("android-a = a   b\tc\n", None).unwrap().unwrap();
        assert!(xml.contains(">a \\u0020 b\\tc<"));
    }

    #[test]
    fn a_translation_keeps_only_what_differs_from_english() {
        let english = "android-a = Retry\nandroid-b = Update\n";
        let xml = android_strings("android-a = Retry\nandroid-b = Aktualisieren\n", Some(english)).unwrap().unwrap();
        assert!(xml.contains("android_b") && !xml.contains("android_a"));
        assert_eq!(android_strings(english, Some(english)), Ok(None));
    }

    #[test]
    fn refuses_what_android_cannot_take() {
        let errors = android_strings("android-a = Hi { $name }\nandroid-b = Hi\n    .label = x\n", None).unwrap_err();
        assert_eq!(errors.len(), 2);
    }

    #[test]
    fn names_android_folders() {
        assert_eq!(android_qualifier("de"), "de");
        assert_eq!(android_qualifier("pt-BR"), "pt-rBR");
        assert_eq!(android_qualifier("id"), "in");
    }
}
