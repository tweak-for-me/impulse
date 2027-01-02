//! A table coming in: the stages the user sees, the read through CE, and the file checked to replace a table.

use std::{
    fs,
    future::Future,
    path::{Path, PathBuf},
    sync::Arc,
};

use anyhow::{Context, Result, anyhow};
use blocking::unblock;
use futures::{
    FutureExt, StreamExt,
    channel::mpsc,
    future, select,
    stream::{self, BoxStream},
};
use model::{Draft, Failure, FailureKind, ImportStage, ImportStep, Ref, Text};
use sha2::{Digest, Sha256};

use crate::{
    cheat_engine::CheatEngine,
    index::{Entry, Index, filename, missing, now},
    mapping::{Records, map},
    sheet,
    table::{self, ForCe},
    texts::{
        NOT_A_TABLE, STEP_CHECKED, STEP_CHECKED_DETAIL, STEP_COPYING, STEP_COPYING_DETAIL, STEP_READING, STEP_READING_DETAIL, app_text,
        text,
    },
};

/// Where the stages of one import or check go.
struct Steps<T>(mpsc::UnboundedSender<ImportStep<T>>);

impl<T> Steps<T> {
    fn stage(&self, name: Text, detail: Option<Text>, bytes: Option<(u64, u64)>) {
        let _ = self.0.unbounded_send(ImportStep::Stage(ImportStage { name, detail, bytes }));
    }
}

/// The stages `work` sends, then how it ended; `work` runs as the stream is polled.
fn run<T, F, Fut>(what: &'static str, work: F) -> BoxStream<'static, ImportStep<T>>
where
    T: Send + 'static,
    F: FnOnce(Steps<T>) -> Fut,
    Fut: Future<Output = Result<T>> + Send + 'static,
{
    let (tx, rx) = mpsc::unbounded();
    let working = work(Steps(tx.clone()));
    let driving = async move {
        let done = working.await.map_err(|e| crate::failed(what, e));
        let _ = tx.unbounded_send(ImportStep::Done(done));
    };
    stream::select(rx, stream::once(driving).filter_map(|()| future::ready(None))).boxed()
}

pub(super) enum Input {
    File(PathBuf),
    Bytes { name: String, filename: String, asset: Option<String>, bytes: Vec<u8> },
}

struct Original {
    asset: Option<String>,
    filename: String,
    name: String,
    file: Option<PathBuf>,
    revision: String,
    xml: String,
}

impl Original {
    fn keep(self, index: &Index, records: Records) -> Result<(Entry, bool)> {
        let Self { name, filename, file, revision, xml, asset } = self;
        let mapped = map(&records, false);
        let (cheats, lua, script) = (mapped.count(), mapped.lua, mapped.script);
        let id = crate::random();
        let entry = Entry {
            id: id.clone(),
            asset: asset.clone(),
            filename: filename.clone(),
            name: name.clone(),
            revision,
            cheats,
            lua,
            script,
            trusted: None,
            file: file.clone(),
            imported: Some(now()),
        };
        let kept = index.add(entry, xml.as_bytes(), records)?;
        if kept.asset.is_some() && asset.is_none() {
            return index.claim(&kept.id, name, filename, file);
        }
        let duplicate = kept.id != id;
        Ok((kept, duplicate))
    }
}

/// Blocking. Refused before CE starts unless UTF-8 and a `CheatTable`.
fn read(input: Input) -> Result<(Original, ForCe)> {
    let (name, filename, file, asset, bytes) = match input {
        Input::File(path) => {
            let bytes = fs::read(&path).with_context(|| format!("read {}", path.display()))?;
            let name = path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
            let filename = filename(Some(&path), &name);
            (name, filename, Some(path), None, bytes)
        }
        Input::Bytes { name, filename, asset, bytes } => (name, filename, None, asset, bytes),
    };
    let revision = format!("{:x}", Sha256::digest(&bytes));
    let not_a_table = || Failure::new(FailureKind::Unsupported).saying(text(NOT_A_TABLE));
    let xml = String::from_utf8(bytes).with_context(not_a_table)?;
    let table = table::for_ce(&xml, false).with_context(not_a_table)?;
    Ok((Original { name, filename, file, revision, xml, asset }, table))
}

/// The stage of a file read, with the count of its entries.
fn checked<T>(steps: &Steps<T>, table: &ForCe) {
    let detail = app_text(STEP_CHECKED_DETAIL).arg("count", table.entries() as u64);
    steps.stage(app_text(STEP_CHECKED), Some(detail), None);
}

/// CE's reads for one import: the copy and the reading are told once, whatever the number of reads.
struct Reader<T> {
    steps: Steps<T>,
    ce: Arc<CheatEngine>,
    /// Our copy of CE, once found or made.
    copy: Option<PathBuf>,
}

impl<T> Reader<T> {
    async fn read(&mut self, table: ForCe) -> Result<Records> {
        let copy = match &self.copy {
            Some(copy) => copy.clone(),
            None => {
                let copy = self.make_copy().await?;
                self.steps.stage(app_text(STEP_READING), Some(app_text(STEP_READING_DETAIL)), None);
                self.copy.insert(copy).clone()
            }
        };
        sheet::read(&copy, table).await
    }

    /// Our copy of CE, made first when there is none yet, with its progress told.
    async fn make_copy(&self) -> Result<PathBuf> {
        let ce = self.ce.clone();
        if !unblock(move || ce.needs_copy()).await {
            let ce = self.ce.clone();
            return unblock(move || ce.copy()).await;
        }
        let name = || app_text(STEP_COPYING);
        self.steps.stage(name(), Some(app_text(STEP_COPYING_DETAIL)), None);
        // Subscribed before the copy starts, and also by one that waits for another's copy.
        let progress = self.ce.subscribe();
        let ce = self.ce.clone();
        let (mut progress, mut copying) = (progress.fuse(), unblock(move || ce.copy()).fuse());
        loop {
            select! {
                done = progress.next() => match done {
                    Some(bytes) => self.steps.stage(name(), Some(app_text(STEP_COPYING_DETAIL)), Some(bytes)),
                    // The copy ended, or another one's did: the progress is closed.
                    None => return copying.await,
                },
                copied = copying => return copied,
            }
        }
    }
}

pub(super) fn import(index: Arc<Index>, ce: Arc<CheatEngine>, input: Input) -> BoxStream<'static, ImportStep<model::Imported>> {
    run("table import", move |steps| async move {
        let (original, table, listed) = {
            let index = index.clone();
            unblock(move || {
                let (original, table) = read(input)?;
                let listed = index.with_revision(&original.revision);
                anyhow::Ok((original, table, listed))
            })
            .await?
        };
        checked(&steps, &table);
        if let Some(listed) = listed {
            let (entry, duplicate) = if listed.asset.is_some() && original.asset.is_none() {
                unblock(move || index.claim(&listed.id, original.name, original.filename, original.file)).await?
            } else {
                (listed, true)
            };
            return Ok(model::Imported { duplicate, ..super::imported(&entry) });
        }
        let records = Reader { steps, ce, copy: None }.read(table).await?;
        let (entry, duplicate) = unblock(move || original.keep(&index, records)).await?;
        Ok(model::Imported { duplicate, ..super::imported(&entry) })
    })
}

/// The cheats that set something, by id and name, as mapped with or without the table's Lua trusted.
fn listed(records: &Records, trusted: bool) -> Vec<(String, String)> {
    map(records, trusted).setting().map(|cheat| (cheat.id.clone(), cheat.name.clone())).collect()
}

/// What the draft's token holds: the revision the entry had, the file's and where it is. Revisions are hex.
fn token(base: &str, revision: &str, path: &Path) -> String {
    format!("{base}:{revision}:{}", path.display())
}

pub fn check(index: Arc<Index>, ce: Arc<CheatEngine>, id: String, path: PathBuf) -> BoxStream<'static, ImportStep<Draft>> {
    run("table check", move |steps| async move {
        let found = {
            let (index, path, id) = (index.clone(), path.clone(), id.clone());
            unblock(move || {
                let entry = index.get(&id).ok_or_else(missing)?;
                let (original, table) = read(Input::File(path))?;
                let known = index.records(&original.revision);
                anyhow::Ok((entry.revision.clone(), entry.allows_lua(), original, table, known))
            })
            .await?
        };
        let (base, trusted, Original { revision, xml, .. }, table, known) = found;
        checked(&steps, &table);
        let mut reader = Reader { steps, ce, copy: None };
        let after = match known {
            Some(records) => records,
            None => reader.read(table).await?,
        };
        // The same file keeps its answer; another is asked again.
        let now_listed = listed(&after, trusted && revision == base);
        let before = if revision == base {
            now_listed.clone()
        } else {
            let kept = {
                let (index, base) = (index.clone(), base.clone());
                unblock(move || index.records(&base)).await
            };
            let records = match kept {
                Some(records) => records,
                None => reader.read(sheet::stripped(index.clone(), base.clone()).await?).await?,
            };
            listed(&records, trusted)
        };
        if revision != base {
            // Apart from the live files until `replace`.
            let (index, revision) = (index.clone(), revision.clone());
            unblock(move || index.stage(&revision, xml.as_bytes(), after)).await?;
        }
        Ok(Draft { id: Ref::new(&crate::source(), &id), token: token(&base, &revision, &path), before, after: now_listed })
    })
}

/// Commits the draft: refused when the table changed since the check.
pub async fn replace(index: Arc<Index>, draft: Draft) -> Result<Entry> {
    let invalid = || anyhow!("a draft of another source").context(Failure::new(FailureKind::Internal));
    let mut parts = draft.token.splitn(3, ':');
    let (Some(base), Some(revision), Some(path)) = (parts.next(), parts.next(), parts.next()) else { return Err(invalid()) };
    let (id, base, revision, path) = (draft.id.id().to_owned(), base.to_owned(), revision.to_owned(), PathBuf::from(path));
    unblock(move || index.commit(&id, &base, &revision, Some(path))).await
}

#[cfg(test)]
mod tests {
    use async_io::block_on;
    use model::{ImportKind, Imports, Trust};

    use super::*;
    use crate::Tables;

    #[test]
    fn a_file_and_bytes_share_the_original_revision_and_its_trust() {
        let temp = tempfile::tempdir().unwrap();
        let tables = Tables::new(temp.path());
        let xml = "\u{feff}<CheatTable><LuaScript>ignored</LuaScript></CheatTable>";
        let bytes = xml.as_bytes();
        let name = tables.kind().byte_name("Demo v1.2.cT").unwrap();
        let (original, table) =
            read(Input::Bytes { name: name.into(), filename: "Demo v1.2.cT".into(), asset: None, bytes: bytes.to_vec() }).unwrap();
        assert_eq!(table.as_str(), "<CheatTable></CheatTable>");
        // Supply the read's records without starting CE.
        let (entry, duplicate) = original.keep(&tables.index, Records { script: table.script(), ..Records::default() }).unwrap();
        assert!(!duplicate);
        assert_eq!(entry.name, "Demo v1.2");
        assert!(entry.file.is_none() && entry.trusted.is_none() && entry.script);
        assert_eq!(entry.revision, format!("{:x}", Sha256::digest(bytes)));
        assert_eq!(tables.index.text(&entry.revision).unwrap(), xml);
        let trusted = tables.index.trust(&entry.id, &entry.revision, true).unwrap();

        let path = temp.path().join("Local.CT");
        fs::write(&path, bytes).unwrap();
        for mut steps in [tables.import(path), tables.import_bytes("Other".into(), bytes.to_vec())] {
            assert!(matches!(block_on(steps.next()), Some(ImportStep::Stage(stage)) if stage.name == app_text(STEP_CHECKED)));
            let Some(ImportStep::Done(Ok(imported))) = block_on(steps.next()) else { panic!("already listed") };
            assert!(imported.duplicate);
            assert_eq!(imported.filename, "Demo v1.2.cT");
            assert_eq!(imported.offer.id.id(), entry.id);
            assert_eq!(imported.offer.revision, Some(trusted.offered()));
            assert_eq!(imported.code.unwrap().trust, Trust::Trusted);
            assert_eq!(imported.name, entry.name);
            assert!(imported.file.is_none());
        }
    }

    #[test]
    fn a_plugin_choice_stays_private_until_the_user_adds_the_same_file() {
        let temp = tempfile::tempdir().unwrap();
        let tables = Tables::new(temp.path());
        let bytes = b"<CheatTable/>".to_vec();
        let input = Input::Bytes {
            name: "Example".into(),
            filename: "v1.ct".into(),
            asset: Some("plugin-demo:assets/v1.ct".into()),
            bytes: bytes.clone(),
        };
        let (original, _) = read(input).unwrap();
        let (entry, _) = original.keep(&tables.index, Records::default()).unwrap();
        assert!(tables.index.rename(&entry.id, "Other").is_err());
        assert!(tables.index.remove(&entry.id, Some(&entry.revision)).is_err());
        let listed = block_on(tables.imported().next()).unwrap();
        assert_eq!(listed[0].asset, Ref::parse("plugin-demo:assets/v1.ct"));
        let mut steps = tables.import_bytes("Mine.CT".into(), bytes);
        let _ = block_on(steps.next());
        let Some(ImportStep::Done(Ok(table))) = block_on(steps.next()) else { panic!() };
        assert!(table.asset.is_none() && !table.duplicate);
        assert_eq!(table.name, "Mine");
        assert_eq!(table.offer.id.id(), entry.id);
    }

    #[test]
    fn invalid_labels_and_oversized_bytes_are_refused_before_verification() {
        let temp = tempfile::tempdir().unwrap();
        let tables = Tables::new(temp.path());
        let refused = |name: &str, bytes| {
            let mut steps = tables.import_bytes(name.into(), bytes);
            assert!(matches!(block_on(steps.next()), Some(ImportStep::Done(Err(e))) if e.kind == FailureKind::Refused));
        };
        for name in ["", " ", ".", "..", ".CT", "../file.CT", r"a\file.CT", "C:file.CT", "a\0b", "a\nb", &"x".repeat(256)] {
            refused(name, vec![0]);
        }
        refused("Demo", vec![0; ImportKind::MAX_BYTES + 1]);
    }

    #[test]
    fn neither_input_accepts_invalid_utf8_or_a_non_table() {
        let temp = tempfile::tempdir().unwrap();
        let tables = Tables::new(temp.path());
        let path = temp.path().join("Demo.CT");
        for bytes in [b"<html/>".as_slice(), &[0xff]] {
            fs::write(&path, bytes).unwrap();
            for mut steps in [tables.import(path.clone()), tables.import_bytes("Demo.CT".into(), bytes.to_vec())] {
                let Some(ImportStep::Done(Err(error))) = block_on(steps.next()) else { panic!("not a table") };
                assert_eq!(error.kind, FailureKind::Unsupported);
                assert_eq!(error.message, Some(text(NOT_A_TABLE)));
            }
        }
    }
}
