//! A translation kept in English's shape: its order, sections and notes; what it lacks as English commented out,
//! made again at each sync; a translation whose English changed since the last sync marked `OUTDATED` until a
//! translator takes the mark off.

use std::{
    collections::{BTreeMap, BTreeSet},
    iter, mem,
};

use crate::check::{OUTDATED, starts_entry};

enum Block<'a> {
    /// A blank line or a comment.
    Line(&'a str),
    /// A message or term: its id and its lines, attributes and variants included.
    Entry(&'a str, Vec<&'a str>),
}

fn blocks(ftl: &str) -> Vec<Block<'_>> {
    let mut out = Vec::new();
    let mut blanks = 0;
    for line in ftl.lines() {
        if line.is_empty() {
            blanks += 1;
            continue;
        }
        let continues = !line.starts_with('#') && !starts_entry(line);
        // Blank lines inside a value (between a select's variants) are its own.
        if let (true, Some(Block::Entry(_, lines))) = (continues, out.last_mut()) {
            lines.extend(iter::repeat_n("", mem::take(&mut blanks)));
            lines.push(line);
            continue;
        }
        out.extend((0..mem::take(&mut blanks)).map(|_| Block::Line("")));
        out.push(match continues || line.starts_with('#') {
            true => Block::Line(line),
            false => Block::Entry(line.split('=').next().unwrap_or_default().trim(), vec![line]),
        });
    }
    out.extend((0..blanks).map(|_| Block::Line("")));
    out
}

/// `ftl` in English's shape. A message it has stays as written; one whose id is in `changed` or already marked gets
/// the mark with English's text now. What only `ftl` has (a message English dropped, its own notes) goes.
pub fn sync(english: &str, ftl: &str, changed: &BTreeSet<String>) -> String {
    let translated = translated(ftl);
    let mut out = String::with_capacity(english.len() * 3 / 2);
    let mut push = |prefix: &str, lines: &[&str]| {
        for line in lines {
            out.extend([prefix, line, "\n"]);
        }
    };
    for block in blocks(english) {
        let (id, lines) = match block {
            Block::Line(line) => {
                push("", &[line]);
                continue;
            }
            Block::Entry(id, lines) => (id, lines),
        };
        let Some((own, marked)) = translated.get(id) else {
            push("# ", &lines);
            continue;
        };
        if *marked || changed.contains(id) {
            let now = lines[0].split_once('=').map_or("", |(_, value)| value.trim());
            push("# ", &[format!("{OUTDATED} {now}").trim_end()]);
            push("# ", &lines[1..]);
        }
        push("", own);
    }
    out
}

/// Each message of `ftl` as written, and whether it is marked `OUTDATED`.
fn translated(ftl: &str) -> BTreeMap<&str, (Vec<&str>, bool)> {
    let mut translated = BTreeMap::new();
    let mut marked = false;
    for block in blocks(ftl) {
        match block {
            Block::Line(line) => {
                marked = !line.is_empty() && (marked || line.strip_prefix("# ").is_some_and(|note| note.starts_with(OUTDATED)))
            }
            Block::Entry(id, lines) => {
                translated.entry(id).or_insert((lines, mem::take(&mut marked)));
            }
        }
    }
    translated
}

/// English's texts as `<id> <hash>` lines: what the next sync compares against.
pub fn lock(english: &str) -> String {
    hashes(english).map(|(id, hash)| format!("{id} {hash:016x}\n")).collect()
}

/// English's ids whose text differs from `lock`'s; one `lock` lacks is new, not changed.
pub fn changed(english: &str, lock: &str) -> BTreeSet<String> {
    let before: BTreeMap<&str, &str> = lock.lines().filter_map(|line| line.split_once(' ')).collect();
    let differs = |(id, hash): &(&str, u64)| before.get(id).is_some_and(|old| *old != format!("{hash:016x}"));
    hashes(english).filter(differs).map(|(id, _)| id.to_owned()).collect()
}

/// FNV-1a over each entry's lines: stable across builds, unlike `std`'s hasher.
fn hashes(english: &str) -> impl Iterator<Item = (&str, u64)> {
    blocks(english).into_iter().filter_map(|block| match block {
        Block::Entry(id, lines) => {
            let bytes = lines.iter().flat_map(|line| line.bytes().chain(*b"\n"));
            Some((id, bytes.fold(0xcbf2_9ce4_8422_2325, |hash, byte| (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3))))
        }
        Block::Line(_) => None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coverage;

    const ENGLISH: &str = "## Page\n\n# Optional selector: $count\nitems = { $count } items\nbye = Bye\n    .tip = Leave\nhello = Hi\n";

    #[test]
    fn a_translation_takes_english_shape_with_what_it_lacks_commented() {
        let ours = "## Old section\n\nhello = Salut\nbye = Au revoir\n    .tip = Partir\ngone = Parti\n";
        let made = sync(ENGLISH, ours, &BTreeSet::new());
        let lacking = "# items = { $count } items";
        assert_eq!(made, format!("## Page\n\n# Optional selector: $count\n{lacking}\nbye = Au revoir\n    .tip = Partir\nhello = Salut\n"));
        assert_eq!(sync(ENGLISH, &made, &BTreeSet::new()), made, "a second sync changes nothing");
        assert_eq!(sync(ENGLISH, ENGLISH, &BTreeSet::new()), ENGLISH, "English is its own shape");
        let (synced, kept) = (coverage(ENGLISH, &made), coverage(ENGLISH, "hello = Salut\nbye = Au revoir\n    .tip = Partir\n"));
        assert_eq!((synced.all, synced.percent()), (kept.all, kept.percent()), "English commented out counts as missing");
    }

    #[test]
    fn blank_lines_and_first_column_variants_stay_in_their_message() {
        let english = "items = { $count ->\n[one] one\n\n   *[other] many\n}\n.tip = Tip\nbye = Bye\n";
        let ours = "items = { $count ->\n[one] un\n\n   *[other] plusieurs\n}\n.tip = Astuce\n";
        let made = sync(english, ours, &BTreeSet::new());
        assert_eq!(made, format!("{ours}# bye = Bye\n"));
        assert_eq!(sync(english, &made, &BTreeSet::new()), made);
    }

    #[test]
    fn a_translation_of_changed_english_stays_marked_until_the_mark_goes() {
        let before = lock(ENGLISH);
        let english = ENGLISH.replace("bye = Bye", "bye = Goodbye");
        let changed = changed(&english, &before);
        assert_eq!(changed, BTreeSet::from(["bye".to_owned()]));
        let made = sync(&english, "bye = Au revoir\n    .tip = Partir\nhello = Salut\n", &changed);
        assert!(made.contains("# outdated, English now: Goodbye\n#     .tip = Leave\nbye = Au revoir\n"), "{made}");
        assert_eq!(coverage(&english, &made).all.outdated, 1);
        let later = english.replace("Goodbye", "See you");
        let kept = sync(&later, &made, &BTreeSet::new());
        assert!(kept.contains("# outdated, English now: See you\n") && !kept.contains("Goodbye"), "the mark follows English: {kept}");
        let fixed = kept.replace("# outdated, English now: See you\n#     .tip = Leave\n", "");
        assert_eq!(sync(&later, &fixed, &BTreeSet::new()), fixed, "a mark taken off stays off");
    }
}
