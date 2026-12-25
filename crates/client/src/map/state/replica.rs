//! A map's mergeable state as one document another PC reads and merges: the marks and the user's own records. Not this
//! device's views, nor how My map was last exported, nor the packs.

use std::fmt;

use anyhow::{Context, Result, ensure};
use model::Ref;
use serde::{Deserialize, Serialize};

use super::{
    Preset, Progress, Saved,
    packs::unique,
    records::{Record, merge_flags, merge_records},
};
use crate::{map::media, storage::Paths};

/// The format of the document; a newer one is left as it is: never merged, never written over.
const VERSION: u32 = 1;
/// A mark's key, an id of the map's source: bounded, as it is read from a file another PC wrote.
const MAX_KEY: usize = 512;
/// A stamp is milliseconds since 1970: this is past the year 30000, so a stamp can always be moved past.
const MAX_STAMP: u64 = 1 << 50;

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Replica {
    v: u32,
    /// The map as `Ref` text: the document says which map it is, whatever it is named.
    map: String,
    #[serde(default)]
    progress: Progress,
    #[serde(default)]
    mine: Preset,
}

/// Why a document was not taken.
#[derive(Debug, PartialEq)]
pub enum Unread {
    /// Of a format this build does not know: the app is older than the PC that wrote it.
    Newer,
    Damaged(String),
}

impl fmt::Display for Unread {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::Newer => f.write_str("a document of a newer format"),
            Self::Damaged(why) => write!(f, "a document not read: {why}"),
        }
    }
}

impl std::error::Error for Unread {}

/// Whether `head` (JSON with a `v`) is of a format up to `newest`, which this build reads.
pub(crate) fn readable(head: &[u8], newest: u32) -> Result<(), Unread> {
    #[derive(Deserialize)]
    struct Head {
        v: u32,
    }
    let head: Head = serde_json::from_slice(head).map_err(|e| Unread::Damaged(e.to_string()))?;
    if head.v > newest { Err(Unread::Newer) } else { Ok(()) }
}

impl Replica {
    /// A document read from where another PC kept it, checked.
    pub fn parse(bytes: &[u8]) -> Result<Self, Unread> {
        readable(bytes, VERSION)?;
        let damaged = |why: &dyn fmt::Display| Unread::Damaged(why.to_string());
        let mut replica: Self = serde_json::from_slice(bytes).map_err(|e| damaged(&e))?;
        replica.check().map_err(|e| damaged(&format_args!("{e:#}")))?;
        replica.mine.sort();
        Ok(replica)
    }

    /// The same content, the same bytes: keys and records in order of their ids.
    pub fn bytes(&self) -> Vec<u8> {
        let mut value = serde_json::to_value(self).unwrap_or_default();
        // GPUI turns on serde_json's `preserve_order`: a map's keys would come out in its hash order, a new one each load.
        value.sort_all_objects();
        serde_json::to_vec(&value).unwrap_or_default()
    }

    pub fn map(&self) -> Option<Ref> {
        Ref::parse(&self.map)
    }

    /// The files its live pins and icons show.
    pub fn media(&self) -> impl Iterator<Item = &str> {
        let pins = self.mine.pins.iter().filter(|pin| !pin.deleted).flat_map(|pin| pin.media.iter().map(String::as_str));
        pins.chain(self.mine.icons.iter().filter(|icon| !icon.deleted).map(|icon| &*icon.media))
    }

    fn check(&self) -> Result<()> {
        ensure!(self.map().is_some(), "a document of no map");
        let (marks, mine) = (self.progress.marks(), &self.mine);
        let every_mark = || marks.iter().flat_map(|flags| flags.iter());
        ensure!(every_mark().all(|(key, _)| (1..=MAX_KEY).contains(&key.len())), "a mark of an odd key");
        ensure!(every_mark().all(|(_, flag)| flag.updated <= MAX_STAMP), "a mark of an odd stamp");
        let stamps = mine.categories.iter().map(Record::updated).chain(mine.groups.iter().map(Record::updated));
        let mut stamps =
            stamps.chain(mine.icons.iter().map(Record::updated)).chain(mine.pins.iter().flat_map(|pin| [pin.updated, pin.created]));
        ensure!(stamps.all(|stamp| stamp <= MAX_STAMP), "a record of an odd stamp");
        unique(mine.categories.iter().map(Record::id))?;
        unique(mine.groups.iter().map(Record::id))?;
        unique(mine.icons.iter().map(Record::id))?;
        unique(mine.pins.iter().map(Record::id))?;
        mine.check()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Merge {
    Progress,
    Content,
}

/// A map as this PC holds it once merged, as crosses threads: its document's bytes and the files it names.
pub struct Merged {
    pub bytes: Vec<u8>,
    pub media: Vec<String>,
}

/// Merges the documents other PCs wrote into map `id`'s files, a map no board holds, and gives what this PC then holds.
/// Nothing is written when nothing is new. Blocking.
pub(crate) fn merge_files(paths: &Paths, id: &Ref, documents: &[Vec<u8>]) -> Result<Merged> {
    let mut saved = Saved::open(paths, id).context("the map's older state is not taken over")?;
    ensure!(saved.progress.saves() && saved.mine.saves(), "the map's state is of another version");
    if saved.merge_documents(documents)?.is_some() {
        saved.commit()?;
    }
    Ok(saved.merged(id))
}

impl Preset {
    /// Its places and the names of its files, as they come from another PC or a pack.
    pub(super) fn check(&self) -> Result<()> {
        ensure!(self.icons.iter().all(|icon| media::canonical(&icon.media, true)), "an icon of an odd name");
        for pin in &self.pins {
            let placed = [pin.at.0, pin.at.1].into_iter().chain(pin.position.into_iter().flatten()).all(f64::is_finite);
            ensure!(placed && pin.media.iter().all(|name| media::canonical(name, false)), "a pin out of place or of odd files");
        }
        Ok(())
    }

    /// Its records in order of their ids: they are a set, and the same set has the same bytes.
    fn sort(&mut self) {
        self.categories.sort_by(|a, b| a.id().cmp(b.id()));
        self.groups.sort_by(|a, b| a.id().cmp(b.id()));
        self.icons.sort_by(|a, b| a.id().cmp(b.id()));
        self.slots.take();
        self.pins.sort_by(|a, b| a.id().cmp(b.id()));
    }
}

impl Saved {
    /// What this PC holds of map `id` once merged.
    pub fn merged(&self, id: &Ref) -> Merged {
        let replica = self.replica(id);
        Merged { bytes: replica.bytes(), media: replica.media().map(str::to_owned).collect() }
    }

    /// This PC's state of map `id` as the document another PC reads.
    pub(crate) fn replica(&self, id: &Ref) -> Replica {
        let mut mine = (*self.mine).clone();
        mine.pack = None;
        mine.sort();
        Replica { v: VERSION, map: id.to_string(), progress: (*self.progress).clone(), mine }
    }

    /// Takes in documents other PCs wrote, as bytes (a `Replica` holds `Rc`s and does not cross threads): all read before
    /// any is merged. Whether anything changed.
    pub fn merge_documents(&mut self, documents: &[Vec<u8>]) -> Result<Option<Merge>> {
        let replicas = documents.iter().map(|bytes| Replica::parse(bytes)).collect::<Result<Vec<_>, _>>()?;
        Ok(replicas.iter().filter_map(|replica| self.merge(replica)).max())
    }

    fn merge(&mut self, replica: &Replica) -> Option<Merge> {
        let (mut progress, mut mine) = ((*self.progress).clone(), (*self.mine).clone());
        let flags = &replica.progress;
        let visibility = merge_flags(&mut progress.hidden, &flags.hidden) | merge_flags(&mut progress.shown, &flags.shown);
        let marks = merge_flags(&mut progress.found, &flags.found) | merge_flags(&mut progress.mine, &flags.mine);
        let theirs = &replica.mine;
        let mut records = merge_records(&mut mine.categories, &theirs.categories);
        records |= merge_records(&mut mine.groups, &theirs.groups);
        records |= merge_records(&mut mine.icons, &theirs.icons);
        records |= merge_records(&mut mine.pins, &theirs.pins);
        if marks || visibility {
            *self.progress.get_mut() = progress;
        }
        if records {
            mine.slots.take();
            *self.mine.get_mut() = mine;
        }
        if records || visibility { Some(Merge::Content) } else { marks.then_some(Merge::Progress) }
    }
}

#[cfg(test)]
mod tests {
    use std::{thread::sleep, time::Duration};

    use model::Point;

    use super::*;
    use crate::{
        map::state::{
            PinEdit,
            tests::{id, map},
        },
        storage::temp_paths,
    };

    fn names(saved: &Saved) -> Vec<String> {
        let mut names: Vec<_> = saved.my_pins().map(|pin| pin.name.clone()).collect();
        names.sort();
        names
    }

    /// Both ways, each from what the other had before.
    fn exchange(a: &mut Saved, b: &mut Saved, map: &Ref) {
        let (from_a, from_b) = (a.replica(map), b.replica(map));
        a.merge(&from_b);
        b.merge(&from_a);
        assert_eq!(a.replica(map).bytes(), b.replica(map).bytes(), "the two end alike");
    }

    #[test]
    fn a_sync_of_marks_only_does_not_replace_the_scene() {
        let (mut a, mut b, m) = (Saved::default(), Saved::default(), id("m"));
        b.toggle_found("p");
        let found = b.replica(&m).bytes();
        assert_eq!(a.merge_documents(std::slice::from_ref(&found)).unwrap(), Some(Merge::Progress));
        assert_eq!(a.merge_documents(&[found]).unwrap(), None);
        b.toggle_hidden("q");
        assert_eq!(a.merge_documents(&[b.replica(&m).bytes()]).unwrap(), Some(Merge::Content));
    }

    #[test]
    fn two_devices_that_exchange_documents_end_alike_and_the_later_change_wins() {
        let (a_paths, b_paths, m) = (temp_paths(), temp_paths(), id("m"));
        let (mut a, mut b) = (Saved::load(&a_paths, &m, &map()), Saved::load(&b_paths, &m, &map()));
        a.toggle_found("p");
        let spring = a.add_pin(Point { x: 0.1, y: 0.2 }, None, "Spring".to_owned(), None);
        b.toggle_found("q");
        let camp = b.add_pin(Point { x: 0.3, y: 0.4 }, None, "Camp".to_owned(), None);
        assert!(a.pin(&camp).is_none() && b.pin(&spring).is_none());
        exchange(&mut a, &mut b, &m);
        assert_eq!(a.pin(&camp).unwrap().name, "Camp");
        assert_eq!(b.pin(&spring).unwrap().name, "Spring");
        assert!(a.found("p") && a.found("q") && b.found("p") && b.found("q"));
        assert_eq!(names(&a), ["Camp", "Spring"]);
        assert_eq!(a.merge(&b.replica(&m)), None, "a second time brings nothing");

        // One deletes a pin, the other renames it afterwards: the later change is the one that stays.
        a.delete_pin(&spring);
        sleep(Duration::from_millis(3));
        b.edit_pin(&spring, PinEdit::Name("Spring 2".to_owned()));
        exchange(&mut a, &mut b, &m);
        assert_eq!(names(&a), ["Camp", "Spring 2"]);
        sleep(Duration::from_millis(3));
        a.delete_pin(&spring);
        exchange(&mut a, &mut b, &m);
        assert_eq!(names(&b), ["Camp"], "a delete is carried over");
        assert!(b.pin(&spring).is_none());
        // Nothing was flushed, so no folder was made.
        assert!(!a_paths.map_data().exists() && !b_paths.map_data().exists());
    }

    fn pin_doc(name: &str, deleted: bool) -> Replica {
        let json = format!(
            r#"{{"v":1,"map":"s:m","progress":{{"found":{{"x":{{"on":{deleted},"updated":5}}}}}},"mine":{{"pins":[{{"id":"x","at":[0.5,0.5],"name":"{name}","color":0,"updated":5,"deleted":{deleted}}}]}}}}"#
        );
        Replica::parse(json.as_bytes()).unwrap()
    }

    #[test]
    fn a_tie_is_settled_the_same_way_whichever_document_comes_first() {
        let m = id("m");
        let take = |first: &Replica, second: &Replica| {
            let mut saved = Saved::default();
            saved.merge(first);
            saved.merge(second);
            saved.replica(&m).bytes()
        };
        // The same stamp: a delete beats an edit, a mark that is on beats one that is off, else the larger text.
        let (live, gone, other) = (pin_doc("a", false), pin_doc("a", true), pin_doc("b", false));
        assert_eq!(take(&live, &gone), take(&gone, &live));
        assert_eq!(take(&live, &other), take(&other, &live));
        let mut saved = Saved::default();
        saved.merge(&live);
        saved.merge(&gone);
        assert!(saved.found("x") && saved.my_pins().next().is_none());
    }

    #[test]
    fn documents_merged_as_bytes_land_in_the_files_and_come_back_as_bytes() {
        let paths = temp_paths();
        let m = id("m");
        let claim = crate::map::state::claim(&m).unwrap();
        let (theirs, ours) = (pin_doc("a", false).bytes(), claim.merge(&paths, &[pin_doc("a", false).bytes()]).unwrap());
        assert_eq!(Replica::parse(&ours.bytes).unwrap().bytes(), theirs, "what was taken in is what is held");
        assert_eq!(names(&Saved::open(&paths, &m).unwrap()), ["a"], "and it is on disk");
        assert!(claim.merge(&paths, &[b"{".to_vec()]).is_err());
    }

    #[test]
    fn a_document_has_the_same_bytes_whatever_order_its_marks_came_in() {
        let found = |ids: &mut dyn Iterator<Item = usize>| {
            let marks: Vec<_> = ids.map(|id| format!(r#""k{id:02}":{{"on":true,"updated":{id}}}"#)).collect();
            format!(r#"{{"v":1,"map":"s:m","progress":{{"found":{{{}}}}}}}"#, marks.join(","))
        };
        let doc = |text: String| Replica::parse(text.as_bytes()).unwrap().bytes();
        let (up, down) = (doc(found(&mut (0..64))), doc(found(&mut (0..64).rev())));
        assert_eq!(up, down);
        // In order, not in a map's hash order: the app's serde_json keeps maps as they were filled.
        let text = String::from_utf8(up).unwrap();
        let at: Vec<_> = (0..64).map(|id| text.find(&format!(r#""k{id:02}""#)).unwrap()).collect();
        assert!(at.is_sorted());
    }

    #[test]
    fn a_document_of_a_newer_format_or_a_wrong_one_is_not_taken() {
        let parse = |text: &str| Replica::parse(text.as_bytes()).err();
        let pin = |extra: &str| format!(r#"{{"v":1,"map":"s:m","mine":{{"pins":[{{"id":"x","at":[0.5,0.5],"color":0{extra}}}]}}}}"#);
        assert_eq!(parse(r#"{"v":2,"map":"s:m","something":"new"}"#), Some(Unread::Newer));
        assert!(matches!(parse(r#"{"v":1,"map":"not a ref"}"#), Some(Unread::Damaged(_))));
        assert!(matches!(
            parse(r#"{"v":1,"map":"s:m","mine":{"pins":[{"id":"x","at":[0,0],"color":0},{"id":"x","at":[0,0],"color":0}]}}"#),
            Some(Unread::Damaged(_))
        ));
        assert!(matches!(parse(&pin(r#","media":["../x.png"]"#)), Some(Unread::Damaged(_))));
        assert!(matches!(parse("{"), Some(Unread::Damaged(_))));
        // A stamp no clock reaches could never be moved past.
        let far = r#"{"v":1,"map":"s:m","progress":{"found":{"a":{"on":true,"updated":18446744073709551615}}}}"#;
        assert!(matches!(parse(far), Some(Unread::Damaged(_))));
        assert_eq!(parse(&pin("")), None);
    }
}
