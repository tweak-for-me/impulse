//! A repository's `index.json` as the app takes it. A stranger's text: an entry that breaks a rule is left out with the
//! reason, the rest stays. The format is `model::market`'s types and `plugins/INDEX.md`.

#[cfg(test)]
mod tests;

use std::{collections::HashSet, ops::Range};

use anyhow::{Context, Result, anyhow, ensure};
use model::{
    Failure, FailureKind, SourceId,
    extensions::Slot,
    looks::Look,
    market::{About, Access, Archive, Index, Listed, Needs, Part, Place, Reading, Release, Skipped, Withdrawn, version},
};
use semver::Version;
use serde::{
    Deserialize,
    de::{DeserializeOwned, IgnoredAny},
};
use serde_json::{Map, Value};
use url::Url;

use crate::{
    contributions, manifest,
    manifest::{Parsed, plain},
    mistakes::{At, Lines, Located, elements, locate},
    refused,
    scope::Hosts,
    words,
};

const FORMAT: u32 = 1;
const PLUGINS: usize = 10_000;
const RELEASES: usize = 100;
const SHOTS: usize = 12;
const PARTS: usize = 64;
const GRANTS: usize = 64;
/// More than a plugin's bounds let a .zip be.
const PACKAGE: u64 = 128 << 20;
/// What a list of reasons is worth reading; the rest is counted in the last one.
const TOLD: usize = 100;

/// Read first: a later format may have any other shape.
#[derive(Deserialize)]
struct Format {
    index: u32,
}

#[derive(Deserialize)]
struct Head {
    name: String,
    icon: Option<String>,
    moved: Option<String>,
    /// Read one by one: only that there is a list.
    #[serde(rename = "plugins")]
    _plugins: Vec<IgnoredAny>,
}

/// A parser's words may quote all it read.
fn brief(mut failure: Failure) -> Failure {
    if let Some((end, _)) = failure.detail.char_indices().nth(400) {
        failure.detail.truncate(end);
    }
    failure
}

/// The index in `bytes`, its relative URLs resolved against `at`.
pub fn read(bytes: &[u8], at: &str) -> Result<Reading, Failure> {
    let read = || -> Result<Reading> {
        let base = Url::parse(at).context("the address of the index")?;
        let text = std::str::from_utf8(bytes).context("not UTF-8 text")?;
        let Format { index } = serde_json::from_str(text)?;
        if index > FORMAT {
            let later = anyhow!("its format {index} is for a later Impulse");
            return Err(later.context(Failure::new(FailureKind::Unsupported)));
        }
        let head: Head = serde_json::from_str(text)?;
        words::line(&head.name, words::NAME).at("name")?;
        let url = |text: Option<String>, field| text.map(|text| words::address(&text, Some(&base)).at(field)).transpose();
        let (icon, moved) = (url(head.icon, "icon")?.map(String::from), url(head.moved, "moved")?.map(String::from));
        let mut entries = Entries { text, lines: Lines::of(text), base: &base, skipped: Vec::new(), more: 0 };
        let plugins = entries.plugins();
        let mut skipped = entries.skipped;
        if entries.more > 0 {
            skipped.push(Skipped { entry: format!("{} more", entries.more), line: 0, why: String::new() });
        }
        Ok(Reading { index: Index { name: head.name, icon, moved, plugins }, skipped })
    };
    read().map_err(|e| brief(Failure::from(if e.is::<Failure>() { e } else { refused(e) }.context("index.json"))))
}

/// The plugin whose manifest is at `at`, as an index would list it. Its package is the caller's to find.
pub fn alone(bytes: &[u8], at: &str) -> Result<Listed, Failure> {
    let Parsed { manifest, mut contributions, .. } = manifest::parse(bytes).map_err(|refusal| brief(refusal.into()))?;
    let mut read = || -> Result<Listed> {
        let base = Url::parse(at).context("the address of the manifest")?;
        let beside = |name: &str| words::address(name, Some(&base)).map(String::from);
        let about = manifest::about_of(&manifest);
        let parts = contributions.parts(&manifest);
        for look in &mut contributions.looks {
            look.id = look.id.rsplit_once('/').map_or_else(|| look.id.clone(), |(_, id)| id.to_owned());
            look.picture = look.picture.as_deref().map(beside).transpose()?;
        }
        let release = Release {
            version: version(&manifest.version).with_context(|| format!("{:?} is not a version", manifest.version)).at("version")?,
            date: None,
            package: None,
            needs: manifest::needs_of(&manifest),
            adds: parts,
            access: manifest::access_of(&manifest),
            withdrawn: None,
        };
        Ok(Listed {
            id: manifest.id.clone(),
            name: manifest.name.clone(),
            about: About { icon: about.icon.as_deref().map(beside).transpose()?, ..about },
            readme: Some(beside("README.md")?),
            changelog: Some(beside("CHANGELOG.md")?),
            screenshots: Vec::new(),
            looks: std::mem::take(&mut contributions.looks),
            releases: vec![release],
        })
    };
    read().map_err(|e| Failure::from(refused(e)))
}

struct Entries<'a> {
    text: &'a str,
    lines: Lines<'a>,
    base: &'a Url,
    skipped: Vec<Skipped>,
    /// Left out past `TOLD`.
    more: usize,
}

impl Entries<'_> {
    fn plugins(&mut self) -> Vec<Listed> {
        let mut ids = HashSet::new();
        let mut plugins = Vec::new();
        for (n, span) in elements(self.text, "plugins").into_iter().enumerate() {
            let entry: Value = serde_json::from_str(&self.text[span.clone()]).unwrap_or_default();
            let id = entry.get("id").and_then(Value::as_str).filter(|id| plain(id, manifest::ID));
            let name = id.map_or_else(|| format!("entry {}", n + 1), str::to_owned);
            let listed = self.plugin(&entry, &span, &name).and_then(|listed| {
                ensure!(plugins.len() < PLUGINS, "past {PLUGINS} plugins");
                ensure!(ids.insert(listed.id.clone()), "the id is listed twice");
                Ok(listed)
            });
            match listed {
                Ok(listed) => plugins.push(listed),
                Err(error) => self.skip(name, &span, &error),
            }
        }
        plugins
    }

    fn skip(&mut self, entry: String, span: &Range<usize>, error: &anyhow::Error) {
        if self.skipped.len() == TOLD {
            self.more += 1;
            return;
        }
        let inside = error.downcast_ref::<At>().map_or(0, |at| locate(&self.text[span.clone()], &at.0));
        let why = format!("{error:#}").chars().take(240).map(|c| if model::unseen(c) { ' ' } else { c }).collect();
        self.skipped.push(Skipped { entry, line: self.lines.at(span.start + inside).0 as u32, why });
    }

    fn plugin(&mut self, entry: &Value, span: &Range<usize>, name: &str) -> Result<Listed> {
        let row = Row::new(entry, self.base, "")?;
        let id: String = row.get("id")?;
        ensure!(plain(&id, manifest::ID) && SourceId::plugin(&id).is_some(), "id {id:?}: [a-z0-9-], at most {} bytes", manifest::ID);
        let support: Vec<String> = row.list("support", 4)?;
        let about = About {
            author: row.line("author", words::NAME)?,
            author_url: row.url("author_url")?,
            description: row.line("description", words::LINE)?,
            icon: row.url("icon")?,
            license: row.line("license", words::NAME)?,
            source: row.url("source")?,
            support: support.iter().map(|url| row.resolve(url)).collect::<Result<_>>().at("support")?,
        };
        let shots: Vec<String> = row.list("screenshots", SHOTS)?;
        let listed = Listed {
            name: row.line("name", words::NAME)?.context("is missing").at("name")?,
            readme: row.url("readme")?,
            changelog: row.url("changelog")?,
            screenshots: shots.iter().map(|url| row.resolve(url)).collect::<Result<_>>().at("screenshots")?,
            about,
            id,
            looks: Vec::new(),
            releases: Vec::new(),
        };
        let looks = self.each(entry, "looks", span, name, |row| look(&row));
        let mut releases = self.each(entry, "releases", span, name, |row| release(&row, &listed.name));
        releases.sort_by(|a, b| b.version.cmp(&a.version));
        releases.dedup_by(|a, b| a.version == b.version);
        releases.truncate(RELEASES);
        ensure!(!releases.is_empty(), "no release that can be read");
        Ok(Listed { looks, releases, ..listed })
    }

    /// The rows of the list `field` that `read` takes; one it does not is skipped alone.
    fn each<T>(&mut self, entry: &Value, field: &str, span: &Range<usize>, name: &str, read: impl Fn(Row) -> Result<T>) -> Vec<T> {
        let mut taken = Vec::new();
        for (n, value) in entry.get(field).and_then(Value::as_array).into_iter().flatten().enumerate() {
            match Row::new(value, self.base, &format!("{field}.{n}.")).and_then(&read) {
                Ok(row) => taken.push(row),
                Err(error) => {
                    let which = ["version", "id"].iter().find_map(|key| value.get(key)?.as_str());
                    let which = which.map_or_else(|| format!("{field} {}", n + 1), |which| format!("{which:.48}"));
                    self.skip(format!("{name} {}", which.replace(model::unseen, " ")), span, &error);
                }
            }
        }
        taken
    }
}

fn release(row: &Row, name: &str) -> Result<Release> {
    let text: String = row.get("version")?;
    let package = Archive {
        url: row.url("package")?.context("is missing").at(&row.under("package"))?,
        size: row.get("size")?,
        sha256: row.get::<String>("sha256")?.to_ascii_lowercase(),
    };
    let mut release = Release {
        version: Version::parse(&text).with_context(|| format!("{text:?} is not a version as 1.2.3")).at(&row.under("version"))?,
        date: row.get("date")?,
        package: None,
        needs: Needs {
            impulse: match row.get::<Option<String>>("impulse")? {
                Some(text) => Some(version(&text).with_context(|| format!("{text:?} is not a version")).at(&row.under("impulse"))?),
                None => None,
            },
            systems: row.list("systems", 8)?,
        },
        adds: row.list("adds", PARTS)?,
        access: row.get::<Option<Access>>("access")?.unwrap_or_default(),
        withdrawn: row.get("withdrawn")?,
    };
    let hash = || {
        ensure!(package.sha256.len() == 64 && package.sha256.bytes().all(|b| b.is_ascii_hexdigit()), "is not 64 hex digits");
        Ok(())
    };
    hash().at(&row.under("sha256"))?;
    let size = || {
        ensure!((1..=PACKAGE).contains(&package.size), "is not from 1 to {PACKAGE} bytes");
        Ok(())
    };
    size().at(&row.under("size"))?;
    release.package = Some(package);
    // A finder needs granted sites. An omitted list says nothing; an empty one names the built-in search.
    let hostless = row.fields.get("access").and_then(|v| v.get("hosts")).is_some() && release.access.hosts.is_empty();
    for (n, part) in release.adds.iter_mut().enumerate() {
        adds(part).at(&row.under(&format!("adds.{n}")))?;
        if hostless && part.place == Place::Slot(Slot::Tables) {
            part.place = Place::TablePack;
            name.clone_into(&mut part.title);
        }
    }
    grants(&release.access).at(&row.under("access"))?;
    if let Some(Withdrawn { reason, .. }) = &release.withdrawn {
        words::line(reason, words::LINE).at(&row.under("withdrawn.reason"))?;
    }
    Ok(release)
}

fn adds(part: &Part) -> Result<()> {
    ensure!(plain(&part.id, 48), "the id {:?}: [a-z0-9-], at most 48 bytes", part.id);
    words::line(&part.title, words::TITLE).map_err(|e| anyhow!("the title {e}"))?;
    words::maybe_line(&part.description, words::LINE).map_err(|e| anyhow!("the description {e}"))
}

fn grants(access: &Access) -> Result<()> {
    ensure!(access.hosts.len() + access.links.len() + access.permissions.len() <= GRANTS, "more than {GRANTS} lines");
    Hosts::parse(&access.hosts)?;
    Hosts::parse(&access.links)?;
    // One this app does not know yet is shown by its name.
    let named =
        |grant: &String| (1..=64).contains(&grant.len()) && grant.bytes().all(|b| b.is_ascii_lowercase() || matches!(b, b'.' | b'-'));
    ensure!(access.permissions.iter().all(named), "a permission that is not a name");
    Ok(())
}

fn look(row: &Row) -> Result<Look> {
    let mut look: Look = Look {
        id: row.get("id")?,
        title: row.line("title", words::TITLE)?.context("is missing").at(&row.under("title"))?,
        description: row.line("description", words::LINE)?,
        picture: row.url("picture")?,
        background: row.get("background")?,
        layers: row.list("layers", crate::looks::LAYERS)?,
        patch: row.get::<Option<_>>("patch")?.unwrap_or_default(),
        ..Look::default()
    };
    ensure!(plain(&look.id, 48), "the id {:?}: [a-z0-9-], at most 48 bytes", look.id);
    contributions::complete(&mut look).at(&row.under("patch"))?;
    Ok(look)
}

/// An object of the index; an error names its field.
struct Row<'a> {
    fields: &'a Map<String, Value>,
    base: &'a Url,
    under: &'a str,
}

impl<'a> Row<'a> {
    fn new(value: &'a Value, base: &'a Url, under: &'a str) -> Result<Self> {
        Ok(Self { fields: value.as_object().context("is not an object")?, base, under })
    }

    fn under(&self, field: &str) -> String {
        format!("{}{field}", self.under)
    }

    fn get<T: DeserializeOwned>(&self, field: &str) -> Result<T> {
        let value = self.fields.get(field).unwrap_or(&Value::Null);
        T::deserialize(value).map_err(|e| if value.is_null() { anyhow!("is missing") } else { e.into() }).at(&self.under(field))
    }

    fn list<T: DeserializeOwned>(&self, field: &str, most: usize) -> Result<Vec<T>> {
        let list: Vec<T> = self.get::<Option<_>>(field)?.unwrap_or_default();
        ensure!(list.len() <= most, "{}: more than {most}", self.under(field));
        Ok(list)
    }

    fn line(&self, field: &str, most: usize) -> Result<Option<String>> {
        let text = self.get(field)?;
        words::maybe_line(&text, most).at(&self.under(field))?;
        Ok(text)
    }

    fn url(&self, field: &str) -> Result<Option<String>> {
        self.get::<Option<String>>(field)?.map(|url| self.resolve(&url)).transpose().at(&self.under(field))
    }

    fn resolve(&self, url: &str) -> Result<String> {
        words::address(url, Some(self.base)).map(String::from)
    }
}
