//! A store in memory. A pick's text, or a folder's name, is a key of `picks`; an index's text one of `indexes`.

use std::{
    collections::HashMap,
    fs,
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
};

use model::{
    Approval, Capabilities, Failure, FailureKind, Installed, Maps, PluginHost, PluginOrigin, Refusal, Replaced, Source, SourceId, Value,
    extensions::{Active, Lifetime, Opened, Slot},
    market::{Access, Listed, Part, Place, Reading},
};
use parking_lot::Mutex;

pub struct Mapped(SourceId);

impl Source for Mapped {
    fn id(&self) -> SourceId {
        self.0.clone()
    }
}

impl Maps for Mapped {
    fn map(&self, _: &model::MapOffer, _: &model::Locale) -> futures::stream::BoxStream<'static, model::Snapshot<model::Map>> {
        Box::pin(futures::stream::empty())
    }
}

#[derive(Default)]
pub struct Fake {
    pub installed: Mutex<Vec<Installed>>,
    /// They do not open.
    pub broken: Mutex<Vec<SourceId>>,
    /// The lock cannot be saved.
    pub stuck: bool,
    pub picks: Mutex<HashMap<String, Approval>>,
    pub indexes: Mutex<HashMap<String, Reading>>,
    /// How many times all were listed.
    pub lists: AtomicUsize,
    /// The digest of every install, the latest last.
    pub commits: Mutex<Vec<String>>,
    pub running: Mutex<HashMap<SourceId, Arc<Lifetime>>>,
    /// Runs once, when the next pick was read.
    pub during_inspect: Mutex<Option<Box<dyn FnOnce() + Send>>>,
    /// The version that runs is stopped while the next is installed.
    pub fault_at_commit: AtomicBool,
}

pub fn id(name: &str) -> SourceId {
    SourceId::new(name).unwrap()
}

pub fn part(slot: Slot, id: &str) -> Part {
    Part { id: id.into(), place: Place::Slot(slot), title: id.into(), description: None }
}

pub fn plugin(name: &str) -> Installed {
    Installed {
        id: id(name),
        name: name.into(),
        version: "1.0.0".into(),
        about: Default::default(),
        needs: Default::default(),
        access: Access::default(),
        parts: Vec::new(),
        looks: Vec::new(),
        enabled: true,
        settings: Vec::new(),
        values: Vec::new(),
        origin: PluginOrigin::Unknown,
        digest: "digest".into(),
        installed: 0,
        approved: 0,
        folder: Default::default(),
        files: Vec::new(),
        file_bytes: 0,
        bytes: 0,
        storage_bytes: 0,
        failure: None,
    }
}

pub fn approval(name: &str, version: &str) -> Approval {
    Approval {
        id: id(name),
        name: name.into(),
        version: version.into(),
        about: Default::default(),
        needs: Default::default(),
        access: Access::default(),
        parts: Vec::new(),
        replaces: None,
        page: Arc::default(),
        notes: Vec::new(),
        size: 10,
        digest: format!("{name} {version}"),
    }
}

impl Fake {
    pub fn with(names: &[&str]) -> Arc<Self> {
        Arc::new(Self { installed: Mutex::new(names.iter().map(|name| plugin(name)).collect()), ..Self::default() })
    }

    fn save(&self) -> Result<(), Failure> {
        if self.stuck { Err(Failure::new(FailureKind::Internal)) } else { Ok(()) }
    }

    fn change(&self, id: &SourceId, change: impl FnOnce(&mut Installed)) -> Result<(), Failure> {
        self.save()?;
        self.installed.lock().iter_mut().find(|plugin| plugin.id == *id).map(change).ok_or_else(|| Failure::new(FailureKind::NotFound))
    }
}

fn named<T: Clone>(of: &Mutex<HashMap<String, T>>, text: &[u8]) -> Result<T, Failure> {
    of.lock().get(&*String::from_utf8_lossy(text)).cloned().ok_or_else(|| Failure::new(FailureKind::Refused))
}

impl PluginHost for Fake {
    fn enabled(&self) -> Vec<SourceId> {
        self.installed.lock().iter().filter(|plugin| plugin.enabled).map(|plugin| plugin.id.clone()).collect()
    }

    fn list(&self) -> Vec<Installed> {
        self.lists.fetch_add(1, Ordering::Relaxed);
        self.installed.lock().clone()
    }

    fn inspect(&self, pick: &Path) -> Result<Approval, Refusal> {
        let key = if pick.is_dir() { pick.file_name().unwrap().as_encoded_bytes().to_vec() } else { fs::read(pick).unwrap() };
        let approval = named(&self.picks, &key)?;
        let action = self.during_inspect.lock().take();
        if let Some(action) = action {
            action();
        }
        let replaces = self.installed.lock().iter().find(|plugin| plugin.id == approval.id).map(|plugin| Replaced {
            version: plugin.version.clone(),
            access: approval.access.since(&plugin.access),
            parts: Part::since(&approval.parts, &plugin.parts),
        });
        Ok(Approval { replaces, ..approval })
    }

    fn install(&self, pick: &Path, approval: &Approval, origin: &PluginOrigin, over: Option<&Installed>) -> Result<bool, Failure> {
        let now = self.inspect(pick)?;
        let in_place = |over: &Installed| {
            self.installed.lock().iter().any(|p| (&p.id, &p.origin, &p.digest) == (&over.id, &over.origin, &over.digest))
                && !now.replaces.as_ref().is_none_or(Replaced::widens)
        };
        if now.digest != approval.digest || !over.is_none_or(in_place) {
            return Err(Failure::new(FailureKind::Refused));
        }
        if let Some(old) = self.running.lock().remove(&now.id) {
            if self.fault_at_commit.load(Ordering::Relaxed) {
                old.stop();
            }
            old.retire();
        }
        self.commits.lock().push(now.digest.clone());
        let mut installed = self.installed.lock();
        let at = installed.iter().position(|plugin| plugin.id == now.id);
        let enabled = over.is_none() || at.is_some_and(|at| installed[at].enabled);
        let next = Installed {
            version: now.version,
            access: now.access,
            parts: now.parts,
            digest: now.digest,
            origin: origin.clone(),
            enabled,
            ..at.map_or_else(|| plugin(now.id.as_str()), |at| installed.remove(at))
        };
        installed.push(next);
        Ok(enabled)
    }

    fn open(&self, id: &SourceId) -> Result<Opened, Failure> {
        if self.broken.lock().contains(id) {
            return Err(Failure::new(FailureKind::Refused));
        }
        let life = Arc::<Lifetime>::default();
        self.running.lock().insert(id.clone(), life.clone());
        let mut active = Active::new(id.clone(), life);
        let mut capabilities = Capabilities::default();
        if id.as_str() == "plugin-ui" {
            active.texts = Arc::new([("en".into(), "foo = Bar".into())]);
        } else {
            capabilities.maps = Some(Arc::new(Mapped(id.clone())));
        }
        Ok(Opened { capabilities, active: Arc::new(active) })
    }

    fn set_enabled(&self, id: &SourceId, on: bool) -> Result<(), Failure> {
        self.change(id, |plugin| plugin.enabled = on)
    }

    fn remove(&self, id: &SourceId, _: bool) -> Result<(), Failure> {
        self.save()?;
        self.installed.lock().retain(|plugin| plugin.id != *id);
        Ok(())
    }

    fn clear_storage(&self, _: &SourceId) -> Result<(), Failure> {
        self.save()
    }

    fn set_value(&self, id: &SourceId, _: &str, _: Value) -> Result<bool, Failure> {
        self.save()?;
        Ok(self.enabled().contains(id))
    }

    fn file(&self, _: &SourceId, name: &str) -> Result<Vec<u8>, Failure> {
        Ok(name.as_bytes().to_vec())
    }

    fn changed(&self, _: &SourceId) -> Vec<String> {
        Vec::new()
    }

    fn index(&self, bytes: &[u8], _: &str) -> Result<Reading, Failure> {
        named(&self.indexes, bytes)
    }

    fn alone(&self, manifest: &[u8], _: &str) -> Result<Listed, Failure> {
        Ok(named(&self.indexes, manifest)?.index.plugins.remove(0))
    }
}
