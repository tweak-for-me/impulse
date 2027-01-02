//! The installed plugins: their files, the lock of what the user approved, their settings and their answers.
//! Ids at the surface are source ids (`plugin-<manifest id>`); the lock is keyed by their text.

mod install;
mod lock;
#[cfg(test)]
mod tests;
mod view;

use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    sync::{Arc, Weak},
    time::{SystemTime, UNIX_EPOCH},
};

use anyhow::anyhow;
use disk::Stored;
use model::{
    Approval, Capabilities, Failure, FailureKind, Installed, PluginHost, PluginOrigin, Refusal, Replaced, SourceId, Value, Wrong,
    extensions::{Active, Lifetime, Opened, Slot},
    market::{Listed, Part, Reading},
};
use parking_lot::Mutex;

use self::lock::{Entry, Lock};
use crate::{
    Bundle, Plugin,
    assets::{self, Assets},
    bundle, cache, index,
    manifest::{self, Parsed},
    media::Media,
    mistakes,
    net::net,
    refused, runtime, settings,
};

/// The installed plugins. Every call blocks; the lock file has no other writer.
pub struct Store {
    dir: PathBuf,
    caches: PathBuf,
    shaders: Option<Arc<dyn model::looks::Shaders>>,
    state: Mutex<State>,
}

struct State {
    lock: Stored<Lock>,
    /// The plugins `open` made, for their last failure.
    running: HashMap<String, Weak<Plugin>>,
    /// Stays reachable after the last registration drops, while a stream can still be running.
    retired: HashMap<String, Arc<Lifetime>>,
    /// Why the last `open` failed.
    failed: HashMap<String, Failure>,
}

impl State {
    fn edit(&mut self, key: &str, change: impl FnOnce(&mut Entry)) -> Result<bool, Failure> {
        let enabled = self
            .lock
            .try_edit(|lock| {
                let entry = lock.plugins.get_mut(key)?;
                change(entry);
                Some(entry.enabled)
            })?
            .ok_or_else(|| missing(key))?;
        self.invalidate(key);
        Ok(enabled)
    }

    fn invalidate(&mut self, key: &str) {
        if let Some(life) = self.retired.remove(key) {
            life.retire();
        }
        self.running.remove(key);
    }

    fn failure(&self, key: &str) -> Option<Failure> {
        let running = self.running.get(key).and_then(Weak::upgrade).and_then(|plugin| plugin.failure());
        running.or_else(|| self.failed.get(key).cloned())
    }
}

fn plugin_id(key: &str) -> Option<SourceId> {
    SourceId::new(key).filter(|source| source.plugin_id().is_some())
}

fn missing(key: &str) -> Failure {
    fail(FailureKind::NotFound, format!("{key} is not installed"))
}

fn fail(kind: FailureKind, detail: impl Into<String>) -> Failure {
    Failure { detail: detail.into(), ..Failure::new(kind) }
}

impl Store {
    fn storage(&self, source: &SourceId) -> PathBuf {
        self.dir.join(".data").join(source.as_str())
    }

    /// `dir` holds the installed plugins, `lock` is `plugins.lock`, `caches` holds their answers.
    pub fn new(dir: PathBuf, lock: PathBuf, caches: PathBuf) -> Self {
        let state = State { lock: Stored::load(lock), running: HashMap::new(), retired: HashMap::new(), failed: HashMap::new() };
        Self { dir, caches, state: Mutex::new(state), shaders: None }
    }

    /// Without a compiler this host refuses packages with programmable layers.
    pub fn with_shaders(mut self, shaders: Arc<dyn model::looks::Shaders>) -> Self {
        self.shaders = Some(shaders);
        self
    }
}

impl PluginHost for Store {
    fn enabled(&self) -> Vec<SourceId> {
        let state = self.state.lock();
        state.lock.plugins.iter().filter(|(_, entry)| entry.enabled).filter_map(|(key, _)| plugin_id(key)).collect()
    }

    fn list(&self) -> Vec<Installed> {
        let entries: Vec<_> = {
            let state = self.state.lock();
            state.lock.plugins.iter().map(|(key, entry)| (key.clone(), entry.clone(), state.failure(key))).collect()
        };
        let installed = |(key, entry, failure): (String, Entry, Option<Failure>)| {
            let source = plugin_id(&key)?;
            let mut row = view::installed(&source, &entry, self.approved_manifest(&entry).map_err(Failure::from), failure);
            row.folder = self.folder(&entry.dir).unwrap_or_default();
            row.file_bytes = disk::size(&row.folder);
            row.bytes = disk::size(&cache::folder(&self.caches, &source));
            row.storage_bytes = disk::size(&self.storage(&source));
            Some(row)
        };
        entries.into_iter().filter_map(installed).collect()
    }

    /// A module that does not compile is `Refused`: it would replace a working install with one that never opens.
    fn inspect(&self, pick: &Path) -> Result<Approval, Refusal> {
        let bundle = Bundle::read(pick)?;
        check(&bundle)?;
        crate::looks::inspect(&bundle, self.shaders.as_deref())?;
        let id = bundle.scope.source.clone();
        let old = self.state.lock().lock.plugins.get(id.as_str()).cloned();
        Ok(Approval {
            name: bundle.manifest.name.clone(),
            version: bundle.manifest.version.clone(),
            about: manifest::about_of(&bundle.manifest),
            needs: manifest::needs_of(&bundle.manifest),
            access: manifest::access_of(&bundle.manifest),
            parts: bundle.contributions.parts(&bundle.manifest),
            replaces: old.map(|old| self.replaced(&old, &bundle)),
            page: Arc::new(bundle.page()),
            size: bundle.size(),
            digest: bundle.digest(),
            notes: bundle.notes,
            id,
        })
    }

    /// A pick that changed since it was shown is `Refused`. The previous version's folder goes only after the lock is
    /// saved with the new one: a crash or a failed save leaves one of the two usable.
    fn install(&self, pick: &Path, approval: &Approval, origin: &PluginOrigin, over: Option<&Installed>) -> Result<bool, Failure> {
        let bundle = Bundle::read(pick)?;
        let source = bundle.scope.source.clone();
        let digest = bundle.digest();
        if digest != approval.digest || source != approval.id {
            return Err(fail(FailureKind::Refused, "the pick changed since it was shown"));
        }
        let key = source.as_str();
        let name = format!("{key}.{}", &digest[..12]);
        install::write(&self.dir, &name, &bundle).map_err(Failure::from)?;
        let mut state = self.state.lock();
        let old = state.lock.plugins.get(key).cloned();
        let undo = |failure| {
            // Only a folder the lock does not name is the new one's alone.
            if old.as_ref().is_none_or(|old| old.dir != name) {
                self.remove_folder(&name);
            }
            Err(failure)
        };
        if let Some(over) = over {
            let Some(old) = old.as_ref().filter(|old| old.origin == over.origin && bundle::digest(&old.files) == over.digest) else {
                return undo(fail(FailureKind::Refused, format!("{key}: changed since this update was chosen")));
            };
            if self.replaced(old, &bundle).widens() {
                return undo(fail(FailureKind::Refused, format!("{key}: a version that asks for more waits for the user")));
            }
        }
        let asked = over.is_none();
        if old.is_none() && !state.lock.kept.contains_key(key) {
            // What an earlier install of this id left, if it could not be deleted then, is not this one's to read.
            self.forget(&source).map_err(anyhow::Error::from)?;
        }
        let enabled = asked || old.as_ref().is_some_and(|old| old.enabled);
        let saved = state.lock.try_edit(|lock| {
            let kept = lock.kept.remove(key);
            let entry = Entry {
                dir: name.clone(),
                version: bundle.manifest.version.clone(),
                enabled,
                access: manifest::access_of(&bundle.manifest),
                origin: origin.clone(),
                installed: now(),
                approved: old.as_ref().filter(|_| !asked).map_or_else(now, |old| old.approved),
                files: bundle.hashes().clone(),
                values: old.as_ref().map(|old| old.values.clone()).or(kept).unwrap_or_default(),
            };
            lock.plugins.insert(key.to_owned(), entry);
        });
        if let Err(e) = saved {
            return undo(Failure::from(e));
        }
        state.invalidate(key);
        state.failed.remove(key);
        if let Some(old) = old.filter(|old| old.dir != name) {
            self.remove_folder(&old.dir);
        }
        Ok(enabled)
    }

    /// The enabled plugin, opened with the user's values. Files that differ from what was approved are `Refused`.
    fn open(&self, id: &SourceId) -> Result<Opened, Failure> {
        let key = id.as_str();
        let (entry, retired) = {
            let mut state = self.state.lock();
            let entry = state.lock.plugins.get(key).cloned();
            let entry = entry.ok_or_else(|| missing(key))?;
            if !entry.enabled {
                return Err(fail(FailureKind::Refused, format!("{key} is not enabled")));
            }
            state.invalidate(key);
            (entry, state.retired.entry(key.to_owned()).or_default().clone())
        };
        let opened = self.open_entry(id, &entry, retired.clone());
        let mut state = self.state.lock();
        if !retired.live() {
            return Err(fail(FailureKind::Refused, "superseded plugin"));
        }
        let (plugin, opened) = match opened {
            Ok(pair) => pair,
            Err(e) => {
                state.failed.insert(key.to_owned(), e.clone());
                return Err(e);
            }
        };
        if let Some(plugin) = plugin {
            state.running.insert(key.to_owned(), Arc::downgrade(&plugin));
        }
        state.failed.remove(key);
        Ok(opened)
    }

    fn set_enabled(&self, id: &SourceId, on: bool) -> Result<(), Failure> {
        let mut state = self.state.lock();
        state.edit(id.as_str(), |entry| entry.enabled = on)?;
        if !on {
            state.failed.remove(id.as_str());
        }
        Ok(())
    }

    fn clear_storage(&self, id: &SourceId) -> Result<(), Failure> {
        let state = self.state.lock();
        if plugin_id(id.as_str()).is_none() || state.lock.plugins.get(id.as_str()).is_none_or(|entry| entry.enabled) {
            return Err(Failure::new(FailureKind::Refused));
        }
        disk::found(fs::remove_dir_all(self.storage(id))).map_err(anyhow::Error::from)?;
        Ok(())
    }

    fn remove(&self, id: &SourceId, keep: bool) -> Result<(), Failure> {
        let key = id.as_str();
        let mut state = self.state.lock();
        if plugin_id(key).is_none() || !state.lock.plugins.contains_key(key) {
            return Err(missing(key));
        }
        // The lock goes first: a folder left behind is harmless, a lock entry without its folder is not.
        let entry = state.lock.try_edit(|lock| {
            let entry = lock.plugins.remove(key)?;
            if keep {
                lock.kept.insert(key.to_owned(), entry.values.clone());
            }
            Some(entry)
        })?;
        state.invalidate(key);
        state.failed.remove(key);
        if let Some(entry) = entry {
            self.remove_folder(&entry.dir);
        }
        if !keep && let Err(e) = self.forget(id) {
            log::warn!("{key}: saved data not removed: {e}");
        }
        Ok(())
    }

    fn set_value(&self, id: &SourceId, setting: &str, value: Value) -> Result<bool, Failure> {
        let key = id.as_str();
        let entry = self.entry(id)?;
        let manifest = self.manifest(&entry).map_err(Failure::from)?.manifest;
        let field = manifest.settings.iter().find(|field| field.id == setting);
        let field = field.ok_or_else(|| fail(FailureKind::Refused, format!("{key} has no setting {setting:?}")))?;
        let json = view::to_json(&value).filter(|json| settings::fits(field, json));
        let json = json.ok_or_else(|| fail(FailureKind::Refused, format!("{key}: a value outside setting {setting:?}")))?;
        self.state.lock().edit(key, |entry| {
            entry.values.insert(setting.to_owned(), json);
        })
    }

    fn file(&self, id: &SourceId, name: &str) -> Result<Vec<u8>, Failure> {
        let entry = self.entry(id)?;
        let folder = self.folder(&entry.dir)?;
        Ok(Assets::new(id, "", folder, &entry.files).read(name)?)
    }

    fn changed(&self, id: &SourceId) -> Vec<String> {
        let Ok(entry) = self.entry(id) else { return Vec::new() };
        let Ok(folder) = self.folder(&entry.dir) else { return Vec::new() };
        let same = |name: &str, approved: &String| {
            crate::read(&folder.join(name), assets::FILE).is_ok_and(|bytes| bundle::hash(&bytes) == *approved)
        };
        entry.files.iter().filter(|(name, approved)| !same(name, approved)).map(|(name, _)| name.clone()).collect()
    }

    fn index(&self, bytes: &[u8], at: &str) -> Result<Reading, Failure> {
        index::read(bytes, at)
    }

    fn alone(&self, manifest: &[u8], at: &str) -> Result<Listed, Failure> {
        index::alone(manifest, at)
    }
}

/// Whether the module of `bundle` can run.
fn check(bundle: &Bundle) -> Result<(), Refusal> {
    let Some(name) = bundle.manifest.module.as_deref() else { return Ok(()) };
    if !name.ends_with(".js") {
        return Ok(runtime::check(&bundle.module)?);
    }
    runtime::check_script(bundle.scope.source.clone(), &bundle.module).map_err(|e| {
        let text = String::from_utf8_lossy(&bundle.module);
        let mut mistakes: Vec<_> = bundle.notes.iter().filter(|note| matches!(note.what, Wrong::Field { .. })).cloned().collect();
        mistakes.push(mistakes::thrown(name, &text, &e.root_cause().to_string()));
        Refusal { failure: Box::new(e.into()), mistakes }
    })
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_millis() as u64)
}

impl Store {
    fn entry(&self, id: &SourceId) -> Result<Entry, Failure> {
        self.state.lock().lock.plugins.get(id.as_str()).cloned().ok_or_else(|| missing(id.as_str()))
    }

    /// What the plugin saved and the answers kept of it.
    fn forget(&self, id: &SourceId) -> std::io::Result<()> {
        for folder in [self.storage(id), cache::folder(&self.caches, id)] {
            disk::found(fs::remove_dir_all(folder))?;
        }
        Ok(())
    }

    /// The version in place beside `bundle`. One whose manifest no longer reads had no parts to compare.
    fn replaced(&self, old: &Entry, bundle: &Bundle) -> Replaced {
        let parts = self.manifest(old).map(|old| old.contributions.parts(&old.manifest)).unwrap_or_default();
        Replaced {
            version: old.version.clone(),
            access: manifest::access_of(&bundle.manifest).since(&old.access),
            parts: Part::since(&bundle.contributions.parts(&bundle.manifest), &parts),
        }
    }

    fn open_entry(&self, id: &SourceId, entry: &Entry, retired: Arc<Lifetime>) -> Result<(Option<Arc<Plugin>>, Opened), Failure> {
        let changed = |why: &str| fail(FailureKind::Refused, format!("files changed since install: install it again ({why})"));
        let folder = self.folder(&entry.dir).map_err(Failure::from)?;
        let bundle = Bundle::installed(&folder, &entry.files).map_err(|e| changed(&Failure::from(e).detail))?;
        if bundle.scope.source != *id {
            return Err(changed("a file differs"));
        }
        if manifest::access_of(&bundle.manifest) != entry.access {
            return Err(changed("permissions differ"));
        }
        let mut active = Active::new(id.clone(), retired.clone());
        active.name.clone_from(&bundle.manifest.name);
        active.icon.clone_from(&bundle.manifest.icon);
        active.texts = bundle.texts();
        active.permissions = entry.access.permissions.clone();
        active.digest = bundle.digest();
        let assets = Assets::new(id, &active.digest, folder, &entry.files);
        let (net, media) = net(Arc::new(bundle.scope.clone()), bundle.contributions.paces.clone(), retired.clone());
        let mut capabilities = Capabilities::default();
        if !(assets.is_empty() && entry.access.hosts.is_empty()) {
            capabilities.downloads = Some(Arc::new(Media {
                source: id.clone(),
                name: bundle.manifest.name.clone(),
                texts: bundle.texts(),
                assets: assets.clone(),
                net: media,
                life: retired.clone(),
            }));
        }
        let plugin = if bundle.manifest.module.is_some() {
            let plugin =
                Arc::new(Plugin::open(&bundle, &self.caches, self.storage(id), &entry.values, net, assets.clone(), retired.clone())?);
            if bundle.manifest.kind.is_some() {
                capabilities.maps = Some(plugin.clone());
                capabilities.titles = Some(plugin.clone());
                capabilities.caches = Some(plugin.clone());
            }
            for item in &bundle.contributions.items {
                match item.slot {
                    Slot::Autofind => active.rule = Some(plugin.clone()),
                    Slot::Tables => {}
                    _ => active.guest = Some(plugin.clone()),
                }
            }
            Some(plugin)
        } else {
            None
        };
        crate::looks::bind(&mut active, &bundle, &entry.values, assets.clone(), self.shaders.clone());
        if !bundle.contributions.sites.is_empty() || !bundle.manifest.tables.is_empty() {
            active.finder = Some(Arc::new(crate::discovery::Listings::new(&bundle, assets, plugin.clone(), retired)));
        }
        active.items = bundle.contributions.items;
        Ok((plugin, Opened { capabilities, active: Arc::new(active) }))
    }

    /// The installed manifest, read alone and checked against the hash the lock pins.
    fn manifest(&self, entry: &Entry) -> anyhow::Result<Parsed> {
        Ok(manifest::parse(&self.approved_manifest(entry)?).map_err(Failure::from)?)
    }

    fn approved_manifest(&self, entry: &Entry) -> anyhow::Result<Vec<u8>> {
        let bytes = crate::read(&self.folder(&entry.dir)?.join(bundle::MANIFEST), manifest::MANIFEST)?;
        if entry.files.get(bundle::MANIFEST) != Some(&bundle::hash(&bytes)) {
            return Err(refused(anyhow!("files changed since install: install it again (manifest.json differs)")));
        }
        Ok(bytes)
    }

    /// A folder of the plugins' folder; a name that is not one plain name is never joined to it.
    fn folder(&self, name: &str) -> anyhow::Result<PathBuf> {
        if name.is_empty() || name.starts_with('.') || name.contains(['/', '\\', ':']) {
            return Err(refused(anyhow!("the lock names a folder that is not a plain name")));
        }
        Ok(self.dir.join(name))
    }

    fn remove_folder(&self, name: &str) {
        let Ok(folder) = self.folder(name) else { return };
        if let Err(e) = fs::remove_dir_all(&folder) {
            log::warn!("{} not removed: {e}", folder.display());
        }
    }
}
