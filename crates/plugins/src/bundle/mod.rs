//! A plugin's files read once, from a folder or a `.zip`, each with its hash: what is shown for approval, written at
//! install and opened later all come from one read. A zip is read in memory, never extracted.

use std::{
    collections::{BTreeMap, HashMap, HashSet},
    fs::{self, File},
    io::BufReader,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, anyhow, ensure};
use model::{Failure, FailureKind, Files, Mistake, PluginPage, Refusal};
use sdk::manifest::Manifest;
use sha2::{Digest, Sha256};
use zip::{CompressionMethod, ZipArchive};

use crate::{
    MODULE, assets, manifest,
    mistakes::{Located as _, plain},
    refused,
    scope::Scope,
};

const MOST_CATALOGS: usize = 16;
const CATALOG: u64 = 256 << 10;
const ENTRIES: usize = 1024;
pub(crate) const MANIFEST: &str = "manifest.json";
/// What the plugin's page reads, beside the manifest.
const README: &str = "README.md";
const CHANGELOG: &str = "CHANGELOG.md";
const TEXT: u64 = 256 << 10;
const ICON: u64 = 512 << 10;

/// Lower-case hex sha256: how a file is pinned.
pub(crate) fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

/// One hash over every name and file hash: the same files give the same digest, whichever way they came.
pub(crate) fn digest(hashes: &BTreeMap<String, String>) -> String {
    let mut sha = Sha256::new();
    for (name, hash) in hashes {
        sha.update(name);
        sha.update([0]);
        sha.update(hash);
        sha.update(b"\n");
    }
    format!("{:x}", sha.finalize())
}

/// A plugin's manifest, module, catalogs and assets, all within their bounds.
pub struct Bundle {
    pub(crate) manifest: Manifest,
    pub(crate) scope: Scope,
    pub(crate) contributions: crate::contributions::Contributions,
    pub(crate) module: Vec<u8>,
    manifest_bytes: Vec<u8>,
    /// Tag and text; a catalog that broke a rule is not here.
    catalogs: Vec<(String, String)>,
    /// Its `assets/`, `README.md`, `CHANGELOG.md` and icon; none in a bundle `installed` read.
    assets: Vec<(String, Vec<u8>)>,
    /// Lower-case hex sha256 by file name.
    hashes: BTreeMap<String, String>,
    /// What its author wrote and nothing here reads.
    pub(crate) notes: Vec<Mistake>,
}

impl Bundle {
    /// The plugin in the folder or `.zip` at `pick` (blocking). Anything else is `Refused`; the manifest is checked
    /// before the module is read.
    pub fn read(pick: &Path) -> Result<Self, Refusal> {
        Self::load(pick, true)
    }

    /// The version installed in `folder`, whose files must be as `approved` pins them (blocking). An asset and what the
    /// page shows are only named here: `Assets::read` checks them.
    pub fn installed(folder: &Path, approved: &BTreeMap<String, String>) -> Result<Self> {
        let mut bundle = Self::load(folder, false).map_err(Failure::from)?;
        let assets = approved.iter().filter(|(name, _)| assets::late(name));
        bundle.hashes.extend(assets.map(|(name, hash)| (name.clone(), hash.clone())));
        ensure!(bundle.hashes == *approved, "a file differs");
        Ok(bundle)
    }

    pub fn hashes(&self) -> &BTreeMap<String, String> {
        &self.hashes
    }

    pub fn digest(&self) -> String {
        digest(&self.hashes)
    }

    /// Every file by name, as it is written when installed.
    pub fn files(&self) -> Vec<(String, &[u8])> {
        let kept = [(MANIFEST.to_owned(), self.manifest_bytes.as_slice())];
        let module = self.manifest.module.as_ref().map(|name| (name.clone(), self.module.as_slice()));
        let catalogs = self.catalogs.iter().map(|(tag, text)| (format!("locales/{tag}.ftl"), text.as_bytes()));
        let assets = self.assets.iter().map(|(name, bytes)| (name.clone(), bytes.as_slice()));
        kept.into_iter().chain(module).chain(catalogs).chain(assets).collect()
    }

    /// Of all its files, bytes.
    pub fn size(&self) -> u64 {
        self.files().iter().map(|(_, bytes)| bytes.len() as u64).sum()
    }

    pub fn asset(&self, name: &str) -> Result<&[u8]> {
        self.assets
            .iter()
            .find(|(file, _)| file == name)
            .map(|(_, bytes)| bytes.as_slice())
            .ok_or_else(|| refused(anyhow!("missing {name}")))
    }

    pub fn page(&self) -> PluginPage {
        let file = |name: &str| self.assets.iter().find(|(file, _)| file == name).map(|(_, bytes)| bytes.as_slice());
        let text = |name| file(name).and_then(|bytes| std::str::from_utf8(bytes).ok()).map(model::clean);
        PluginPage {
            looks: self.contributions.looks.clone(),
            readme: text(README),
            changelog: text(CHANGELOG),
            icon: self.manifest.icon.as_deref().and_then(file).map(<[u8]>::to_vec),
        }
    }

    /// Its catalogs as the plugin's `Source::texts`.
    pub(crate) fn texts(&self) -> Files {
        self.catalogs.iter().map(|(tag, text)| (tag.as_str().into(), text.as_str().into())).collect()
    }

    fn load(pick: &Path, whole: bool) -> Result<Self, Refusal> {
        let meta = fs::metadata(pick).with_context(|| format!("open {}", pick.display()))?;
        let mut files: Box<dyn Reader> = if meta.is_dir() {
            Box::new(Folder(pick.to_owned()))
        } else if pick.extension().is_some_and(|extension| extension.eq_ignore_ascii_case("zip")) {
            Box::new(Archive::open(pick)?)
        } else {
            return Err(refused(anyhow!("{} is neither a folder nor a .zip", pick.display())).into());
        };
        let manifest_bytes = files.get(MANIFEST, manifest::MANIFEST)?;
        let manifest::Parsed { manifest, scope, contributions, mut notes } = manifest::parse(&manifest_bytes)?;
        let module = match &manifest.module {
            Some(name) => files.get(name, if name.ends_with(".js") { 512 << 10 } else { MODULE })?,
            None => Vec::new(),
        };
        let mut names: Vec<_> = files.names("locales").into_iter().filter(|name| name.ends_with(".ftl") && !name.contains('/')).collect();
        names.sort();
        if names.len() > MOST_CATALOGS {
            notes.push(plain("locales", format!("{} catalogs, the first {MOST_CATALOGS} are used", names.len())));
            names.truncate(MOST_CATALOGS);
        }
        // Names that differ only by case cannot coexist on Windows: the first one read wins.
        let mut taken = HashSet::new();
        let catalogs: Vec<_> = names
            .iter()
            .filter_map(|name| {
                let found = catalog(&mut *files, name).inspect_err(|e| notes.push(plain("locales", format!("{e:#}")))).ok()?;
                if !taken.insert(found.0.to_ascii_lowercase()) {
                    notes.push(plain("locales", format!("{name} differs only by case from another")));
                    return None;
                }
                Some(found)
            })
            .collect();
        let mut assets = if whole { assets(&mut *files, &mut notes)? } else { Vec::new() };
        if whole {
            if let Some(n) = manifest.tables.iter().position(|table| !assets.iter().any(|(name, _)| *name == table.file)) {
                Err::<(), _>(anyhow!("its file is missing")).at(&format!("tables.{n}.file"))?;
            }
            page(&mut *files, manifest.icon.as_deref(), &mut assets, &mut notes);
        }
        let mut bundle = Self { manifest, scope, contributions, module, manifest_bytes, catalogs, assets, hashes: BTreeMap::new(), notes };
        bundle.hashes = bundle.files().into_iter().map(|(name, bytes)| (name, hash(bytes))).collect();
        Ok(bundle)
    }
}

/// Adds what the plugin's page shows to `assets`. None of it is needed to run: one that cannot be used goes to `notes`.
fn page(files: &mut dyn Reader, icon: Option<&str>, assets: &mut Vec<(String, Vec<u8>)>, notes: &mut Vec<Mistake>) {
    for (name, most) in [(README, TEXT), (CHANGELOG, TEXT)].into_iter().chain(icon.map(|name| (name, ICON))) {
        if assets.iter().any(|(file, _)| file == name) {
            continue;
        }
        let read = files.get(name, most).and_then(|bytes| {
            ensure!(icon == Some(name) || std::str::from_utf8(&bytes).is_ok(), "not UTF-8 text");
            Ok(bytes)
        });
        match read {
            Ok(bytes) => assets.push((name.to_owned(), bytes)),
            Err(e) if icon != Some(name) && kind(&e) == Some(FailureKind::NotFound) => {}
            Err(e) => notes.push(plain(name, format!("not used: {e:#}"))),
        }
    }
}

fn kind(error: &anyhow::Error) -> Option<FailureKind> {
    error.downcast_ref::<Failure>().map(|failure| failure.kind)
}

/// Every asset within the bounds; a file that cannot be one goes to `notes`.
fn assets(files: &mut dyn Reader, notes: &mut Vec<Mistake>) -> Result<Vec<(String, Vec<u8>)>> {
    let mut names: Vec<_> = files.names("assets").into_iter().map(|name| format!("{}{name}", assets::FOLDER)).collect();
    names.sort();
    let mut taken = HashSet::new();
    names.retain(|name| {
        let used = assets::check(name).and_then(|()| {
            ensure!(taken.insert(name.to_ascii_lowercase()), "differs only by case from another");
            Ok(())
        });
        used.inspect_err(|why| notes.push(plain(name, format!("not used: {why}")))).is_ok()
    });
    if names.len() > assets::MOST {
        return Err(refused(anyhow!("{} files in assets, past {}", names.len(), assets::MOST)));
    }
    let mut left = assets::TOTAL;
    let mut read = Vec::with_capacity(names.len());
    for name in names {
        let bytes = files
            .get(&name, assets::FILE.min(left))
            .with_context(|| format!("{name} (at most {} MB a file, {} MB together)", assets::FILE >> 20, assets::TOTAL >> 20))?;
        left -= bytes.len() as u64;
        read.push((name, bytes));
    }
    Ok(read)
}

fn catalog(files: &mut dyn Reader, name: &str) -> Result<(String, String)> {
    let tag = name.strip_suffix(".ftl").unwrap_or(name);
    ensure!(manifest::language_tag(tag), "{name}: not a language tag");
    let source = String::from_utf8(files.get(&format!("locales/{name}"), CATALOG)?).with_context(|| format!("{name} is not text"))?;
    Ok((tag.to_owned(), source))
}

/// Where the files come from.
trait Reader {
    /// The file `name` (`manifest.json`, `locales/en.ftl`) of at most `most` bytes. Missing: `NotFound`; larger:
    /// `Refused`.
    fn get(&mut self, name: &str, most: u64) -> Result<Vec<u8>>;
    /// Every file below `folder` by its path from there, `/` between folders.
    fn names(&self, folder: &str) -> Vec<String>;
}

struct Folder(PathBuf);

impl Reader for Folder {
    fn get(&mut self, name: &str, most: u64) -> Result<Vec<u8>> {
        crate::read(&self.0.join(name), most)
    }

    fn names(&self, folder: &str) -> Vec<String> {
        let mut names = Vec::new();
        walk(&self.0.join(folder), "", &mut names);
        names
    }
}

/// Links are not followed: they may lead anywhere.
fn walk(dir: &Path, above: &str, names: &mut Vec<String>) {
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        let (Ok(name), Ok(kind)) = (entry.file_name().into_string(), entry.file_type()) else { continue };
        if names.len() >= ENTRIES {
            return;
        }
        if kind.is_file() {
            names.push(format!("{above}{name}"));
        } else if kind.is_dir() && above.len() < 128 {
            walk(&entry.path(), &format!("{above}{name}/"), names);
        }
    }
}

struct Archive {
    zip: ZipArchive<BufReader<File>>,
    /// Entry index by name below the plugin's folder.
    index: HashMap<String, usize>,
}

impl Archive {
    fn open(path: &Path) -> Result<Self> {
        let file = File::open(path).with_context(|| format!("open {}", path.display()))?;
        let zip = ZipArchive::new(BufReader::new(file)).context("not a zip").map_err(refused)?;
        let entries = zip.len();
        if entries > ENTRIES {
            return Err(refused(anyhow!("{entries} entries, past {ENTRIES}")));
        }
        let names: Vec<_> = (0..entries).filter_map(|n| Some((zip.name_for_index(n)?.ok()?.replace('\\', "/"), n))).collect();
        let top = root(&names).map_err(refused)?;
        let index = names.into_iter().filter_map(|(name, n)| Some((name.strip_prefix(&top)?.to_owned(), n))).collect();
        Ok(Self { zip, index })
    }
}

/// The folder prefix of the files: none when `manifest.json` is at the root, else the one top folder that holds it.
fn root(names: &[(String, usize)]) -> Result<String> {
    if names.iter().any(|(name, _)| name == MANIFEST) {
        return Ok(String::new());
    }
    let suffix = format!("/{MANIFEST}");
    let tops: Vec<_> =
        names.iter().filter_map(|(name, _)| name.strip_suffix(&suffix)).filter(|top| !top.is_empty() && !top.contains('/')).collect();
    match tops[..] {
        [top] => Ok(format!("{top}/")),
        _ => Err(anyhow!("no {MANIFEST} at the root of the zip or in its one top folder")),
    }
}

pub fn member(entry: zip::read::ZipFile<'_, impl std::io::Read>, most: u64) -> Result<Vec<u8>> {
    let plain = matches!(entry.compression(), CompressionMethod::Stored | CompressionMethod::Deflated);
    ensure!(entry.is_file() && plain && !entry.encrypted(), "not a plain file");
    ensure!(entry.size() <= most, "past {most} bytes");
    // Do not rely on the advertised size while inflating.
    Ok(disk::bounded(entry, most)?)
}

impl Reader for Archive {
    fn get(&mut self, name: &str, most: u64) -> Result<Vec<u8>> {
        let n = *self.index.get(name).ok_or_else(|| anyhow!("{name} is not in the zip")).context(Failure::new(FailureKind::NotFound))?;
        let entry = self.zip.by_index(n).map_err(|e| refused(anyhow!("{name} in the zip: {e}")))?;
        member(entry, most).with_context(|| format!("read {name} from the zip")).map_err(refused)
    }

    fn names(&self, folder: &str) -> Vec<String> {
        let inside = self.index.keys().filter_map(|name| name.strip_prefix(folder)?.strip_prefix('/'));
        inside.filter(|name| !name.is_empty() && !name.ends_with('/')).map(str::to_owned).collect()
    }
}

#[cfg(test)]
mod tests;
