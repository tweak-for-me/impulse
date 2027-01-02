//! Where things are in a JSON text that is known to read: serde tells no place once a value is out of it.

use std::ops::Range;

/// Where each line of a text starts.
pub struct Lines<'a> {
    text: &'a str,
    starts: Vec<usize>,
}

impl<'a> Lines<'a> {
    pub fn of(text: &'a str) -> Self {
        let starts = std::iter::once(0).chain(text.bytes().enumerate().filter(|(_, b)| *b == b'\n').map(|(n, _)| n + 1)).collect();
        Self { text, starts }
    }

    /// The line and column of byte `offset`, both from 1; a column counts characters.
    pub fn at(&self, offset: usize) -> (usize, usize) {
        let line = self.starts.partition_point(|start| *start <= offset);
        (line, self.text[self.starts[line - 1]..offset].chars().count() + 1)
    }
}

/// The byte where `path` starts in `text`: its key, or its value in a list. A step that is not there ends at the last one
/// that is: a missing field is told at the object it is missing from.
pub fn locate(text: &str, path: &[String]) -> usize {
    let mut walk = Walk { text: text.as_bytes(), at: 0 };
    walk.space();
    let mut found = walk.at;
    for step in path {
        let Some(at) = walk.enter(step) else { break };
        found = at;
    }
    found
}

/// The bytes of each element of the list `key` of the object `text`.
pub fn elements(text: &str, key: &str) -> Vec<Range<usize>> {
    let mut walk = Walk { text: text.as_bytes(), at: 0 };
    let mut found = Vec::new();
    walk.space();
    if walk.enter(key).is_some() && walk.peek() == b'[' {
        walk.at += 1;
        while !walk.done(b']') {
            let start = walk.at;
            walk.skip();
            found.push(start..walk.at);
        }
    }
    found
}

struct Walk<'a> {
    text: &'a [u8],
    at: usize,
}

impl Walk<'_> {
    fn peek(&self) -> u8 {
        self.text.get(self.at).copied().unwrap_or_default()
    }

    fn space(&mut self) {
        while self.peek().is_ascii_whitespace() {
            self.at += 1;
        }
    }

    /// Past the spaces and a comma; whether the list or object ends there, or the text does.
    fn done(&mut self, end: u8) -> bool {
        self.space();
        if self.peek() == b',' {
            self.at += 1;
            self.space();
        }
        self.peek() == end || self.at >= self.text.len()
    }

    /// From an object's or a list's first byte to the value of `step`, and where its key starts.
    fn enter(&mut self, step: &str) -> Option<usize> {
        let object = self.peek() == b'{';
        if !object && self.peek() != b'[' {
            return None;
        }
        self.at += 1;
        let mut n = 0;
        while !self.done(if object { b'}' } else { b']' }) {
            let start = self.at;
            let found = if object {
                self.string();
                let key = serde_json::from_slice::<String>(&self.text[start..self.at]).ok();
                self.space();
                self.at += 1;
                self.space();
                key.as_deref() == Some(step)
            } else {
                n += 1;
                step.parse() == Ok(n - 1)
            };
            if found {
                return Some(start);
            }
            self.skip();
        }
        None
    }

    fn string(&mut self) {
        self.at += 1;
        while self.at < self.text.len() && self.peek() != b'"' {
            self.at += if self.peek() == b'\\' { 2 } else { 1 };
        }
        self.at += 1;
    }

    fn skip(&mut self) {
        let mut depth = 0usize;
        loop {
            match self.peek() {
                b'"' => self.string(),
                b'{' | b'[' => {
                    depth += 1;
                    self.at += 1;
                }
                b'}' | b']' => {
                    depth -= 1;
                    self.at += 1;
                }
                b',' | b':' | b' ' | b'\n' | b'\r' | b'\t' => self.at += 1,
                _ => {
                    while !matches!(self.peek(), b',' | b':' | b'}' | b']' | b'"' | 0) && !self.peek().is_ascii_whitespace() {
                        self.at += 1;
                    }
                }
            }
            if depth == 0 || self.at >= self.text.len() {
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = r#"{
  "a \"b\"": [1, {"x": "}]", "y": -2.5e3}, [[], {}]],
  "é": {"deep": {"er": null}}, "last": true
}"#;

    fn place(path: &str) -> (usize, usize) {
        let path: Vec<_> = path.split('/').map(str::to_owned).collect();
        Lines::of(TEXT).at(locate(TEXT, &path))
    }

    #[test]
    fn a_path_is_found_past_strings_with_brackets_and_a_missing_step_stops_at_its_parent() {
        assert_eq!(place(r#"a "b"/1/y"#), (2, 30));
        assert_eq!(place(r#"a "b"/2/1"#), (2, 49));
        assert_eq!(place("é/deep/er"), (3, 18));
        assert_eq!(place("last"), (3, 32));
        assert_eq!(place("é/gone/er"), (3, 3));
        assert_eq!(place("gone"), (1, 1));
    }

    #[test]
    fn a_lists_elements_are_cut_whole() {
        let cut: Vec<_> = elements(TEXT, "a \"b\"").into_iter().map(|range| &TEXT[range]).collect();
        assert_eq!(cut, ["1", r#"{"x": "}]", "y": -2.5e3}"#, "[[], {}]"]);
        assert!(elements(TEXT, "last").is_empty() && elements(TEXT, "gone").is_empty());
    }
}
