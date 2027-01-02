//! No literal caption in `shell`: a text the user reads comes from a catalog.

use std::{fs, str::FromStr};

use proc_macro2::{Delimiter, TokenStream, TokenTree};

use crate::{files, root, verdict};

/// Calls whose string arguments the user never reads.
const QUIET: &[&str] = &[
    "Key",
    "id",
    "expect",
    "context",
    "with_context",
    "trace",
    "debug",
    "info",
    "warn",
    "error",
    "anyhow",
    "bail",
    "include_str",
    "include_bytes",
    "font",
    "assert",
    "assert_eq",
    "debug_assert",
    "unreachable",
    "panic",
    "var",
    "var_os",
    "env",
];
/// Calls that show every string they take: an id-shaped literal given to one is a caption (`button`: see `caption`).
const SINKS: &[&str] = &[
    "child",
    "text",
    "hint",
    "name",
    "title",
    "eyebrow",
    "tracked",
    "mono",
    "flash_button",
    "segment",
    "badge",
    "tip",
    "notice",
    "placeholder",
    "row",
    "label",
    "button",
];
/// Names, not words: fonts, key contexts, the saved accent ids, the brand.
const NAMES: &[&str] = &[
    "Chakra Petch",
    // The release list's query, joined to a repository address.
    "/releases?per_page=30",
    // The bug form's address: its `version` field arrives filled in.
    "{REPO}/issues/new?template=bug_report.yml&version={VERSION}",
    // The Android app's releases, found by their tag.
    "{REPO}/releases?q=%22Impulse+for+Android%22&expanded=true",
    "Exo 2",
    "Microsoft YaHei UI",
    "JetBrains Mono",
    "Segoe UI",
    "Segoe UI, sans-serif",
    // Language tags the panel's script follows.
    "zh-TW",
    "zh-CN",
    "Dialog",
    "Conflict",
    "MapView",
    "MapStage",
    "LIME",
    "AMBER",
    "CYAN",
    "WHITE",
    "Impulse",
    "IMPULSE",
    // The brand before the version in the status bar.
    "IMPULSE ",
    // What is printed on a controller and on two keys.
    "A",
    "B",
    "X",
    "Y",
    "LB",
    "RB",
    "Q",
    "E",
];

/// Which of a call's arguments, of how many.
type Place = (usize, usize);

/// A string literal outside tests and attributes: its line, the call it is an argument of and where.
struct Literal {
    line: usize,
    text: String,
    call: Option<String>,
    place: Place,
}

fn literals(source: &str) -> Vec<Literal> {
    let mut found = Vec::new();
    walk(TokenStream::from_str(source).expect("the file parses"), None, None, &mut found);
    found
}

/// `call`: the call or macro these tokens are arguments of; a block, a tuple or an array keeps its parent's, and its
/// `place` among them.
fn walk(tokens: TokenStream, call: Option<&str>, place: Option<Place>, found: &mut Vec<Literal>) {
    let tokens: Vec<TokenTree> = tokens.into_iter().collect();
    let comma = |token: &TokenTree| matches!(token, TokenTree::Punct(punct) if punct.as_char() == ',');
    let (mut arg, args) = (0, 1 + tokens.iter().filter(|token| comma(token)).count());
    let mut i = 0;
    while i < tokens.len() {
        if let Some(after) = after_attribute(&tokens, i) {
            i = after;
            continue;
        }
        match &tokens[i] {
            TokenTree::Group(group) => {
                let bang = i > 0 && punct(&tokens, i - 1, '!');
                let named = match i.checked_sub(1 + usize::from(bang)).map(|at| &tokens[at]) {
                    Some(TokenTree::Ident(ident)) if bang || group.delimiter() == Delimiter::Parenthesis => Some(ident.to_string()),
                    _ => None,
                };
                match named {
                    Some(name) => walk(group.stream(), Some(&name), None, found),
                    None => walk(group.stream(), call, Some(place.unwrap_or((arg, args))), found),
                }
            }
            TokenTree::Literal(literal) => {
                if let Some(text) = text(&literal.to_string()) {
                    let (line, call) = (literal.span().start().line, call.map(str::to_owned));
                    found.push(Literal { line, text, call, place: place.unwrap_or((arg, args)) });
                }
            }
            token if comma(token) => arg += 1,
            _ => {}
        }
        i += 1;
    }
}

/// Past the attribute (`#[..]`, `#![..]`) at `at`: it holds no caption. A test one hides the item after it too, up to its
/// block or the `;` or `,` that ends it. `None` when no attribute is there.
fn after_attribute(tokens: &[TokenTree], at: usize) -> Option<usize> {
    if !punct(tokens, at, '#') {
        return None;
    }
    let group = at + 1 + usize::from(punct(tokens, at + 1, '!'));
    let Some(TokenTree::Group(attribute)) = tokens.get(group) else { return None };
    let body = attribute.stream().to_string().replace(' ', "");
    let after = group + 1;
    if body != "test" && !body.starts_with("cfg(test") {
        return Some(after);
    }
    let ends = |token: &TokenTree| match token {
        TokenTree::Group(group) => group.delimiter() == Delimiter::Brace,
        TokenTree::Punct(punct) => matches!(punct.as_char(), ';' | ','),
        _ => false,
    };
    Some(tokens[after..].iter().position(ends).map_or(tokens.len(), |end| after + end + 1))
}

fn punct(tokens: &[TokenTree], at: usize, char: char) -> bool {
    matches!(tokens.get(at), Some(TokenTree::Punct(punct)) if punct.as_char() == char)
}

/// A string literal's text as written; `None` for bytes, chars and numbers.
fn text(written: &str) -> Option<String> {
    if let Some(quoted) = written.strip_prefix('"') {
        return quoted.strip_suffix('"').map(str::to_owned);
    }
    let raw = written.strip_prefix('r')?;
    let fence = raw.len() - raw.trim_start_matches('#').len();
    raw.get(fence..raw.len() - fence)?.strip_prefix('"')?.strip_suffix('"').map(str::to_owned)
}

/// A literal the user would read: a word that is not a name, markup, path data or a time format, or an id kept off the screen.
fn caption(literal: &Literal) -> bool {
    let (mut depth, mut escaped) = (0, false);
    let words: String = literal
        .text
        .chars()
        .filter(|&c| {
            depth += i32::from(c == '{');
            let outside = depth == 0 && !escaped && c != '\\';
            depth -= i32::from(c == '}' && depth > 0);
            escaped = c == '\\' && !escaped;
            outside && c != '}'
        })
        .collect();
    let text = literal.text.as_str();
    let path = text.starts_with('M') && text[1..].starts_with(|c: char| c.is_ascii_digit());
    let call = literal.call.as_deref().unwrap_or("");
    // The kit's `button` takes an element id first; the old one, its label alone.
    let (arg, args) = literal.place;
    let sink = SINKS.contains(&call) && (call != "button" || args == 1 || arg > 0);
    let id = words.bytes().all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'_' | b'.' | b':' | b'/' | b'-'));
    // A web or mail address, or a percent-encoded one, written without a space.
    let escape = text.as_bytes().windows(3).any(|at| at[0] == b'%' && at[1].is_ascii_hexdigit() && at[2].is_ascii_hexdigit());
    let address = !text.contains(char::is_whitespace) && (text.contains("://") || (text.contains('@') && text.contains('.')) || escape);
    words.chars().any(char::is_alphabetic)
        && !address
        && !text.starts_with('<')
        && !text.starts_with('%')
        && !path
        && !QUIET.contains(&call)
        && !NAMES.contains(&text)
        && (!id || sink)
}

#[test]
fn shell_has_no_literal_caption() {
    let mut complaints = Vec::new();
    let ours = |path: &&String| path.starts_with("crates/shell/src/") && path.ends_with(".rs") && !path.ends_with("/tests.rs");
    for path in files().iter().filter(ours) {
        let source = fs::read_to_string(root().join(path)).unwrap();
        let found = literals(&source).into_iter().filter(caption);
        complaints.extend(found.map(|literal| format!("{path}:{}: {:?}", literal.line, literal.text)));
    }
    verdict(complaints);
}

#[test]
fn captions_are_told_from_names() {
    let source = r##"
        fn f() { div().id("row-1").child("SAVE").child(format!("{n:02} MODS")).placeholder("name").font_family("x").child("100%OFF"); badge("alpha", 1); }
        fn g() { tracing::warn!("no file: {e}"); x.context("reading the file")?; let a = '"'; let s = r#"<svg/>"#; open("https://a.b/C", "me@a.dev", env!("CARGO_PKG_VERSION")); }
        fn h<'a>(x: &'a str) { if open { "OPEN" } else { "shut" }; vec!["ROW"]; b"BYTES \" B"; format!("{}\n{}"); "M1 2z"; }
        // child("COMMENT")
        /* child("BLOCK") */
        #[cfg(test)]
        mod tests { fn t() { child("TEST") } }
        #[derive(Clone)] struct S; fn k() { child("LAST") }
        fn n() { x.child(if a { "on" } else { "off" }); }
        #[expect(clippy::x, reason = "a ] b")] fn p() { x.child("REAL"); }
        struct T { #[cfg(test)] a: u8, b: u8 } fn q() { x.child("MORE"); }
        fn r() { button("keep"); button("look-save", label, cx); button(("look-x", 1), "shown", cx); }
    "##;
    let shown: Vec<_> = literals(source).into_iter().filter(caption).map(|literal| (literal.line, literal.text)).collect();
    let expected = [(2, "SAVE"), (2, "{n:02} MODS"), (2, "name"), (2, "100%OFF"), (2, "alpha"), (4, "OPEN"), (4, "ROW"), (9, "LAST")];
    let expected = expected.into_iter().chain([(10, "on"), (10, "off"), (11, "REAL"), (12, "MORE"), (13, "keep"), (13, "shown")]);
    assert_eq!(shown, expected.map(|(line, text)| (line, text.to_owned())).collect::<Vec<_>>());
}

/// Attributes the user reads or hears: the page's, and the copy the kit's components take by prop.
const SPOKEN: [&str; 12] = [
    " aria-label=\"",
    " title=\"",
    " placeholder=\"",
    " alt=\"",
    " label=\"",
    " description=\"",
    " clear=\"",
    " close-label=\"",
    " off-label=\"",
    " on-label=\"",
    " decrement-label=\"",
    " increment-label=\"",
];

/// The panel's literal captions: template text, and spoken attributes written as strings. Text between a `>` and a
/// `<` or `{` with code marks in it, or that goes on from code (`: null}`), is code, not markup; a lone `&` and an
/// apostrophe inside a word are prose.
fn panel_captions(source: &str) -> Vec<(usize, String)> {
    let line = |at: usize| source[..at].matches('\n').count() + 1;
    let worded = |text: &str| text.chars().any(char::is_alphabetic) && !NAMES.contains(&text);
    let mut found = Vec::new();
    // Text follows a tag's end, or an interpolation's (`{{ n }} mods`).
    let tags = source.match_indices('>').filter(|(at, _)| !source[..*at].ends_with(['=', '-']));
    for (at, mark) in tags.chain(source.match_indices("}}")) {
        let after = at + mark.len();
        let rest = &source[after..];
        let text = rest[..rest.find(['<', '{']).unwrap_or(rest.len())].trim_end();
        let start = after + text.len() - text.trim_start().len();
        let text = text.trim_start();
        let quoted = text
            .char_indices()
            .any(|(i, c)| c == '\'' && !(text[..i].ends_with(char::is_alphabetic) && text[i + 1..].starts_with(char::is_alphabetic)));
        let code = text.contains(['(', ')', ';', '=', '|', '[', ']', '}', '"', '`'])
            || text.contains("&&")
            || quoted
            || text.starts_with([',', ':', '?', '.']);
        if worded(text) && !code {
            found.push((line(start), text.to_owned()));
        }
    }
    for spoken in SPOKEN {
        for (at, _) in source.match_indices(spoken) {
            let value = source[at + spoken.len()..].split('"').next().unwrap_or_default();
            if worded(value) {
                found.push((line(at), value.to_owned()));
            }
        }
    }
    found
}

#[test]
fn the_panel_has_no_literal_caption() {
    let mut complaints = Vec::new();
    let ours = |path: &&String| path.starts_with("web/panel/src/") && path.ends_with(".vue");
    for path in files().iter().filter(ours) {
        let source = template(&fs::read_to_string(root().join(path)).unwrap());
        complaints.extend(panel_captions(&source).into_iter().map(|(line, text)| format!("{path}:{line}: {text:?}")));
    }
    verdict(complaints);
}

/// A component's template alone, its lines where they were: the script is code, `t()` calls only.
fn template(source: &str) -> String {
    let (Some(start), Some(end)) = (source.find("<template>"), source.rfind("</template>")) else { return String::new() };
    source.char_indices().map(|(at, c)| if (start..end).contains(&at) || c == '\n' { c } else { ' ' }).collect()
}

#[test]
fn panel_captions_are_told_from_code() {
    let source = r#"const a = useState<string | null>(null);
const f = (x: number) => x < 2 && y > 1;
<p className="[&>svg]:size-4">{t('ok')}</p>
<button aria-label="Close" title={t('close')}>
    Save mods
</button>
<span>IMPULSE</span><i alt="" />
<p>Save & close</p><p>Don't close</p>{open ? 'a' : 'b'}
<TwDrawer :close-label="t('x')" close-label="Shut" decrement-label="Less" text="headline">{{ n }} mods</TwDrawer>"#;
    let expected = [(5, "Save mods"), (8, "Save & close"), (8, "Don't close"), (9, "mods"), (4, "Close"), (9, "Shut"), (9, "Less")];
    assert_eq!(panel_captions(source), expected.map(|(line, text)| (line, text.to_owned())));
}
