//! A plugin's texts and pictures, asked for when they are shown. Each is an address of a source of the app's own,
//! `market://`, so the media cache keeps it and asks once: only what this module made an address for is fetched.

use std::{collections::HashSet, sync::Arc};

use model::{Downloads, Failure, FailureKind, Installed, PluginHost, Source, SourceId, market::Listed};
use parking_lot::Mutex;
use url::Url;

use super::{
    Address, Changes, Market, Problem, changelog,
    read::Copy,
    web::{Got, Web},
};
use crate::{Registry, media};

const SCHEME: &str = "market";
const PICTURE: u64 = 4 << 20;
const README: u64 = 1 << 20;
const CHANGES: u64 = 256 << 10;

/// A `README.md` and what its relative addresses start from.
#[derive(Clone, Debug)]
pub struct Readme {
    pub text: String,
    base: Base,
}

/// What a plugin tells of itself. `failed`: its page could not be read, whether or not an installed one stands in.
pub struct Documents {
    pub readme: Option<Readme>,
    pub changes: Vec<Changes>,
    pub failed: Option<Failure>,
}

#[derive(Clone, Debug)]
enum Base {
    /// Its address, and the version its pictures are kept for.
    Web { at: Url, version: String },
    /// The files of an installed version.
    Files { id: SourceId, digest: String, names: Arc<[String]> },
}

/// The source behind `market://`.
pub(super) struct Shelf {
    pub web: Arc<dyn Web>,
    pub host: Arc<dyn PluginHost>,
    /// The addresses made here: nothing else is fetched.
    made: Mutex<HashSet<String>>,
}

impl Shelf {
    pub fn new(web: Arc<dyn Web>, host: Arc<dyn PluginHost>) -> Self {
        Self { web, host, made: Mutex::default() }
    }

    fn make(&self, rest: String) -> String {
        let address = format!("{SCHEME}://{rest}");
        self.made.lock().insert(address.clone());
        address
    }

    /// `url` as `version` has it: under one address what is kept never changes.
    pub fn web(&self, kind: &str, version: &str, url: &str) -> Option<String> {
        let rest = url.strip_prefix("https://")?;
        Some(self.make(format!("{kind}/{version}/{}", rest.split('#').next().unwrap_or(rest))))
    }

    fn file(&self, id: &SourceId, digest: &str, name: &str) -> String {
        self.make(format!("file/{}/{digest}/{name}", id.as_str()))
    }
}

impl Source for Shelf {
    fn id(&self) -> SourceId {
        SourceId::new(SCHEME).expect("a source's name")
    }

    fn bundled(&self) -> bool {
        true
    }
}

impl Downloads for Shelf {
    fn download(&self, url: &str) -> Result<Vec<u8>, Failure> {
        let refused = || Failure::new(FailureKind::Refused);
        if !self.made.lock().contains(url) {
            return Err(refused());
        }
        let mut parts = url.strip_prefix(SCHEME).and_then(|rest| rest.strip_prefix("://")).unwrap_or_default().splitn(3, '/');
        let (Some(kind), Some(of), Some(rest)) = (parts.next(), parts.next(), parts.next()) else { return Err(refused()) };
        if kind == "file" {
            let name = rest.split_once('/').map_or(rest, |(_, name)| name);
            return self.host.file(&SourceId::new(of).ok_or_else(refused)?, name);
        }
        let most = match kind {
            "text" => README,
            "changes" => CHANGES,
            _ => PICTURE,
        };
        match self.web.read(&format!("https://{rest}"), None, most)? {
            Got::Found { body, .. } => Ok(body),
            Got::Same { .. } | Got::Missing => Err(Failure::new(FailureKind::NotFound)),
        }
    }
}

impl From<Problem> for Failure {
    fn from(problem: Problem) -> Self {
        let kind = match problem {
            Problem::Other(failure) => return failure,
            Problem::Refused(refusal) => return refusal.into(),
            Problem::Offline { .. } | Problem::Broken { .. } => FailureKind::Offline,
            Problem::Server { .. } => FailureKind::Server,
            Problem::Missing { .. } => FailureKind::NotFound,
            Problem::NeedsNewer { .. } | Problem::NotHere { .. } => FailureKind::Unsupported,
            Problem::NoSpace { .. } => FailureKind::Full,
            Problem::Differs { .. } | Problem::Withdrawn(_) => FailureKind::Refused,
        };
        Self { detail: format!("{problem:?}"), ..Self::new(kind) }
    }
}

impl Market {
    /// `url` of an index (an icon, a screenshot, a look's picture) as an address for `img`, kept for the plugin's `listed`
    /// version.
    pub(super) fn picture(&self, listed: &Listed, url: &str) -> Option<String> {
        self.shelf.web("picture", &listed.releases[0].version.to_string(), url)
    }

    pub(super) fn file_picture(&self, id: &SourceId, digest: &str, name: &str) -> String {
        self.shelf.file(id, digest, name)
    }

    fn text(&self, copy: &Copy, listed: &Listed, kind: &str, url: Option<&str>, registry: &Registry) -> Result<Option<String>, Failure> {
        let stamp = format!("{}-{}", listed.releases[0].version, copy.stamp);
        let Some(address) = url.and_then(|url| self.shelf.web(kind, &stamp, url)) else { return Ok(None) };
        let bytes = media::picture(&self.pictures, &address, registry)?;
        Ok(bytes.map(|bytes| model::clean(&String::from_utf8_lossy(&bytes))))
    }

    /// Of the plugin `id` (its manifest's) as `address` lists it (blocking).
    pub(super) fn documents(&self, address: &Address, id: &str, own: Option<&Installed>, registry: &Registry) -> Documents {
        let (readme, changes) = match self.copy(address).and_then(|copy| copy.listed(id).cloned().map(|listed| (copy, listed))) {
            Some((copy, listed)) => (
                self.text(&copy, &listed, "text", listed.readme.as_deref(), registry).map(|text| {
                    let at = listed.readme.as_deref().and_then(|url| Url::parse(url).ok());
                    at.zip(text).map(|(at, text)| Readme { text, base: Base::Web { at, version: listed.releases[0].version.to_string() } })
                }),
                self.text(&copy, &listed, "changes", listed.changelog.as_deref(), registry),
            ),
            None => (Err(Failure::new(FailureKind::NotFound)), Err(Failure::new(FailureKind::NotFound))),
        };
        let (readme, failed) = match readme {
            Ok(readme) => (readme, None),
            Err(failure) => (None, Some(failure)),
        };
        let own_text = |name| own.and_then(|own| self.own_text(&own.id, &own.files, name));
        let brought = || {
            let (own, text) = (own?, own_text("README.md")?);
            Some(Readme { text, base: Base::Files { id: own.id.clone(), digest: own.digest.clone(), names: own.files.clone().into() } })
        };
        let changes = changes.unwrap_or_else(|_| own_text("CHANGELOG.md"));
        Documents { readme: readme.or_else(brought), changes: changes.as_deref().map(changelog::split).unwrap_or_default(), failed }
    }

    fn own_text(&self, id: &SourceId, files: &[String], name: &str) -> Option<String> {
        files.iter().find(|file| *file == name)?;
        let bytes = self.shelf.host.file(id, name).inspect_err(|e| log::warn!("{}: {name}: {e}", id.as_str())).ok()?;
        Some(model::clean(&String::from_utf8_lossy(&bytes)))
    }

    /// The address for `img` of a picture `readme` names: a file beside it, or one on a host of GitHub's. `None`: its text
    /// stands for it.
    pub(super) fn readme_picture(&self, readme: &Readme, named: &str) -> Option<String> {
        match &readme.base {
            Base::Web { at, version } => {
                let url = at.join(named).ok().filter(|url| url.scheme() == "https" && url.username().is_empty())?;
                self.shelf.web("picture", version, &raw(at, url)?)
            }
            Base::Files { id, digest, names } => {
                let name = named.trim_start_matches("./");
                names.iter().any(|known| known == name).then(|| self.shelf.file(id, digest, name))
            }
        }
    }
}

impl Readme {
    /// The https page a link of it leads to; `None` for an anchor or another scheme.
    pub fn link(&self, named: &str) -> Option<String> {
        let url = match &self.base {
            Base::Web { at, .. } if !named.starts_with('#') => at.join(named),
            _ => Url::parse(named),
        };
        url.ok().filter(|url| url.scheme() == "https" && url.username().is_empty()).map(String::from)
    }
}

/// `url` when a README at `base` may show it, a page of a picture on GitHub as the picture itself.
fn raw(base: &Url, url: Url) -> Option<String> {
    let host = url.host_str()?;
    if host == "github.com" {
        let path = url.path();
        let pictures = ["/raw/", "/assets/"].iter().any(|part| path.contains(part));
        let page = path.contains("/blob/").then(|| path.replacen("/blob/", "/raw/", 1));
        return pictures.then(|| url.to_string()).or_else(|| Some(format!("https://github.com{}", page?)));
    }
    (Some(host) == base.host_str() || host.ends_with(".githubusercontent.com")).then(|| url.into())
}
