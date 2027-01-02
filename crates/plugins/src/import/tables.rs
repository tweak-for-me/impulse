use std::{
    collections::HashSet,
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};

use anyhow::{Context, Result, bail, ensure};
use model::{
    ImportKind, Ref,
    discovery::{Entry, PAGE_SIZE, Page, Site, Status, Target},
};
use serde_json::Value;
use url::Url;

use crate::{
    assets::{self, Assets},
    scope::Scope,
};

pub(crate) fn label(value: &str, max: usize) -> bool {
    (1..=max).contains(&value.len()) && value.trim() == value && !value.chars().any(model::unseen)
}

pub(crate) fn token(value: &str) -> bool {
    (1..=256).contains(&value.len()) && value.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_:".contains(&b))
}

pub(crate) fn date(value: &str) -> bool {
    if value.len() != 10 || !value.bytes().enumerate().all(|(i, c)| if i == 4 || i == 7 { c == b'-' } else { c.is_ascii_digit() }) {
        return false;
    }
    let (Ok(year), Ok(month), Ok(day)) = (value[..4].parse::<u32>(), value[5..7].parse::<u32>(), value[8..].parse::<u32>()) else {
        return false;
    };
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = match month {
        2 => 28 + u32::from(leap),
        4 | 6 | 9 | 11 => 30,
        1..=12 => 31,
        _ => 0,
    };
    year >= 1000 && (1..=days).contains(&day)
}

fn address(raw: &str) -> Option<Url> {
    if raw.len() > 2048 || !raw.starts_with("https://") {
        return None;
    }
    let url = Url::parse(raw).ok()?;
    (url.as_str() == raw && url.username().is_empty() && url.password().is_none() && url.port().is_none() && url.fragment().is_none())
        .then_some(url)
}

pub(crate) fn web(scope: &Scope, url: &str) -> bool {
    address(url).is_some() && scope.opens(url)
}

fn host(scope: &Scope, url: &str) -> Option<Arc<str>> {
    let url = address(url)?;
    let host = url.host_str()?;
    scope.hosts.allows(host).then(|| host.into())
}

pub(crate) fn table(name: &str) -> bool {
    label(name, 255)
        && !name.contains(['/', '\\', ':', '<', '>', '"', '|', '?', '*'])
        && name.rsplit_once('.').is_some_and(|(stem, ext)| !stem.trim_matches([' ', '.']).is_empty() && ext.eq_ignore_ascii_case("ct"))
}

fn member(path: &str, name: &str) -> bool {
    label(path, 1024)
        && !path.contains(['\\', ':'])
        && path.split('/').all(|part| !matches!(part, "" | "." | ".."))
        && path.rsplit('/').next() == Some(name)
}

fn id(site: &Site, target: &Target) -> Ref {
    let value = match target {
        Target::Page(url) => format!("{}:page:{url}", site.id.id()),
        Target::Url { url, member } => format!("{}:file:{url}#{}", site.id.id(), member.as_deref().unwrap_or_default()),
        Target::Asset(path) if site.host.is_some() => format!("{}:asset:{path}", site.id.id()),
        Target::Asset(path) => path.to_string(),
    };
    Ref::new(site.id.source(), &value)
}

pub(crate) fn allowed(scope: &Scope, site: &Site, file: &Entry) -> bool {
    if !file.table || file.site != site.id || file.id != id(site, &file.target) || !table(file.filename()) {
        return false;
    }
    match &file.target {
        Target::Url { url, member: path } => {
            site.host.is_some() && host(scope, url).as_ref() == Some(&file.host) && path.as_ref().is_none_or(|p| member(p, &file.name))
        }
        Target::Asset(path) => file.host == site.plugin && assets::check(path).is_ok(),
        Target::Page(_) => false,
    }
}

fn entry(scope: &Scope, site: &Site, row: &Value, files: bool, assets: &Assets) -> Option<Entry> {
    let field = |name: &str, max| row[name].as_str().filter(|s| label(s, max)).map(Arc::<str>::from);
    let name = field(if files { "name" } else { "title" }, 240)?;
    let mut size = row["size"].as_u64();
    let (target, host) = if !files {
        let url = row["page"].as_str()?;
        if !web(scope, url) || !row["url"].is_null() || !row["file"].is_null() || !row["member"].is_null() {
            return None;
        }
        (Target::Page(url.into()), address(url)?.host_str()?.into())
    } else if !row["file"].is_null() {
        let path = row["file"].as_str()?;
        assets::check(path).ok()?;
        if !row["url"].is_null() || !row["member"].is_null() || !member(path, &name) {
            return None;
        }
        size = Some(assets.size(path)?);
        (Target::Asset(path.into()), site.plugin.clone())
    } else {
        let url = row["url"].as_str()?;
        let path = match &row["member"] {
            Value::Null => None,
            Value::String(path) if member(path, &name) => Some(path.as_str().into()),
            _ => return None,
        };
        (Target::Url { url: url.into(), member: path }, host(scope, url)?)
    };
    Some(Entry {
        id: id(site, &target),
        site: site.id.clone(),
        host,
        target,
        table: files && table(&name) && size.is_none_or(|n| n <= ImportKind::MAX_BYTES as u64),
        name,
        version: field("version", 64),
        author: field("author", 96),
        date: field("date", 10).filter(|s| date(s)),
        games: row["games"].as_u64().and_then(|n| u32::try_from(n).ok()).filter(|n| *n > 0),
        game: None,
        size,
    })
}

pub(crate) fn page(scope: &Scope, site: &Site, reply: &Value, files: bool, assets: &Assets) -> Result<Page> {
    let mut page = Page::default();
    page.status = match &reply["status"] {
        Value::Null => Status::Ready,
        Value::String(s) if s == "ready" => Status::Ready,
        Value::String(s) if s == "busy" => {
            let seconds = reply["retry_after"].as_u64().context("missing retry time")?;
            let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
            Status::Busy { until: now.saturating_add(seconds) }
        }
        Value::String(s) if s == "closed" => {
            let url = reply["page"].as_str().filter(|s| web(scope, s)).context("invalid site page")?;
            Status::Closed { page: url.into() }
        }
        Value::String(s) if s == "unavailable" => Status::Unavailable,
        _ => bail!("invalid site status"),
    };
    if page.status != Status::Ready {
        return Ok(page);
    }
    let rows = reply["rows"].as_array().context("missing table rows")?;
    ensure!(rows.len() <= PAGE_SIZE, "too many table rows");
    match &reply["next"] {
        Value::Null => (),
        Value::String(s) if token(s) => page.next = Some(s.clone()),
        _ => bail!("invalid cursor"),
    }
    page.partial = reply["partial"].as_bool().unwrap_or(false);
    page.going = reply["going"].as_bool().unwrap_or(false);
    let mut seen = HashSet::new();
    for row in rows {
        match entry(scope, site, row, files, assets) {
            Some(entry) if seen.insert(entry.id.clone()) => page.rows.push(entry),
            Some(_) => (),
            None => page.partial = true,
        }
    }
    Ok(page)
}
