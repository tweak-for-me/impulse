#[cfg(test)]
mod tests;

use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
    time::{Duration, Instant},
};

use anyhow::{Result, ensure};
use blocking::unblock;
use futures::{FutureExt, future::BoxFuture};
use model::{
    Failure, FailureKind, Locale, Ref, SourceId,
    discovery::{Confirmed, Entry, Finder, PAGE_SIZE, Page, QUERY_BYTES, Site, Target, compact},
    extensions::Lifetime,
};
use sdk::manifest::{self, Manifest};
use serde_json::{Value, json};

use crate::{
    Bundle, Plugin,
    assets::{self, Assets},
    import::tables as rows,
    manifest::plain,
    scope::{Hosts, Scope},
};

/// Of each host that asks for a pace of its own.
pub type Paces = HashMap<String, manifest::Pace>;

pub fn sites(manifest: &Manifest, source: &SourceId, value: Value) -> Result<(Vec<Site>, Paces)> {
    let sites: Vec<manifest::Site> = serde_json::from_value(value)?;
    ensure!((2..=3).contains(&sites.len()), "a finder needs two or three sites");
    let mut ids = HashSet::new();
    let hosts = Hosts::parse(&manifest.hosts)?;
    let mut paces = Paces::new();
    let sites = sites
        .into_iter()
        .map(|site| {
            ensure!(plain(&site.id, 48) && ids.insert(site.id.clone()), "duplicate or invalid site id");
            ensure!(rows::label(&site.title, 96), "invalid site title");
            ensure!(!site.host.contains('*') && hosts.allows(&site.host), "site is not a granted host");
            Hosts::parse(std::slice::from_ref(&site.host))?;
            if let Some(pace) = site.pace {
                ensure!(
                    (1..=60).contains(&pace.requests) && (1..=30).contains(&pace.seconds),
                    "a pace is 1 to 60 requests in 1 to 30 seconds"
                );
                paces.insert(site.host.clone(), pace);
            }
            Ok(Site {
                id: Ref::new(source, &site.id),
                title: site.title.into(),
                host: Some(site.host.into()),
                plugin: manifest.name.as_str().into(),
            })
        })
        .collect::<Result<_>>()?;
    Ok((sites, paces))
}

pub fn validate_tables(tables: &[manifest::Table]) -> Result<()> {
    ensure!(tables.len() <= assets::MOST, "too many tables");
    let mut files = HashSet::new();
    for t in tables {
        assets::check(&t.file)?;
        ensure!(files.insert(&t.file) && rows::table(t.file.rsplit('/').next().unwrap_or_default()), "duplicate or invalid table file");
        ensure!(rows::label(&t.title, 240) && rows::label(&t.game, QUERY_BYTES), "invalid table title or game");
        ensure!(
            t.author.as_deref().is_none_or(|s| rows::label(s, 96)) && t.version.as_deref().is_none_or(|s| rows::label(s, 64)),
            "invalid table author or version"
        );
        ensure!(t.date.as_deref().is_none_or(rows::date), "invalid table date");
    }
    Ok(())
}

pub struct Listings {
    sites: Vec<Site>,
    tables: Vec<Entry>,
    assets: Assets,
    scope: Scope,
    plugin: Option<Arc<Plugin>>,
    life: Arc<Lifetime>,
}

impl Listings {
    pub fn new(bundle: &Bundle, assets: Assets, plugin: Option<Arc<Plugin>>, life: Arc<Lifetime>) -> Self {
        let scope = bundle.scope.clone();
        let mut sites = bundle.contributions.sites.clone();
        let mut tables = Vec::new();
        if !bundle.manifest.tables.is_empty() {
            let name: Arc<str> = bundle.manifest.name.as_str().into();
            let id = Ref::new(&scope.source, "@assets");
            sites.push(Site { id: id.clone(), title: name.clone(), plugin: name.clone(), host: None });
            for t in &bundle.manifest.tables {
                tables.push(Entry {
                    id: Ref::new(&scope.source, &t.file),
                    site: id.clone(),
                    name: t.title.as_str().into(),
                    host: name.clone(),
                    target: Target::Asset(t.file.as_str().into()),
                    table: true,
                    game: Some(t.game.as_str().into()),
                    version: t.version.as_deref().map(Arc::from),
                    date: t.date.as_deref().map(Arc::from),
                    author: t.author.as_deref().map(Arc::from),
                    size: assets.size(&t.file),
                    games: Some(1),
                });
            }
        }
        Self { sites, tables, assets, scope, plugin, life }
    }

    fn local(&self, query: &str, group: Option<&Entry>, cursor: Option<&str>) -> Result<Page, Failure> {
        if let Some(entry) = group {
            let mut file = self.tables.iter().find(|row| row.id == entry.id).ok_or_else(invalid)?.clone();
            file.name = file.filename().into();
            return Ok(Page { rows: vec![file], ..Page::default() });
        }
        let start = cursor.unwrap_or("0").parse::<usize>().map_err(|_| invalid())?;
        let query = compact(query);
        let mut page = Page::default();
        for (at, entry) in self.tables.iter().enumerate().skip(start) {
            if query.is_empty() || !entry.game.as_ref().is_some_and(|game| compact(game).contains(&query)) {
                continue;
            }
            if page.rows.len() == PAGE_SIZE {
                page.next = Some(at.to_string());
                break;
            }
            page.rows.push(Entry { table: false, ..entry.clone() });
        }
        Ok(page)
    }
}

impl Finder for Listings {
    fn current(&self) -> bool {
        self.life.live()
    }
    fn sites(&self) -> &[Site] {
        &self.sites
    }
    fn tables(&self) -> &[Entry] {
        &self.tables
    }

    fn search(
        &self,
        site: &Ref,
        locale: Locale,
        query: &str,
        group: Option<&Entry>,
        cursor: Option<&str>,
    ) -> BoxFuture<'static, Result<Page, Failure>> {
        let query = query.trim();
        let Some(site) = self.sites.iter().find(|s| s.id == *site) else { return async { Err(invalid()) }.boxed() };
        if !self.current()
            || !rows::label(query, QUERY_BYTES)
            || cursor.is_some_and(|v| !rows::token(v))
            || group.is_some_and(|row| row.site != site.id || row.table)
        {
            return async { Err(invalid()) }.boxed();
        }
        if site.host.is_none() {
            return futures::future::ready(self.local(query, group, cursor)).boxed();
        }
        let group = match group.map(|row| &row.target) {
            Some(Target::Page(url)) if rows::web(&self.scope, url) => Some(url),
            Some(_) => return async { Err(invalid()) }.boxed(),
            None => None,
        };
        let files = group.is_some();
        let input = json!({"site":site.id.id(), "query":query, "group":group.map(AsRef::as_ref), "cursor":cursor, "limit":PAGE_SIZE});
        let site = site.clone();
        let plugin = self.plugin.as_ref().unwrap();
        let deadline = Instant::now() + Duration::from_secs(60);
        plugin.0.task(crate::runtime::Budget::Source, deadline, move |inner, job| {
            inner.invoke(input, &locale, job, |reply: Value| {
                rows::page(&inner.scope, &site, &reply, files, &inner.assets).map_err(crate::work::invalid)
            })
        })
    }

    fn download(&self, confirmed: Confirmed) -> BoxFuture<'static, Result<Vec<u8>, Failure>> {
        let site = self.sites.iter().find(|s| s.id == confirmed.entry().site);
        let plugin = self.plugin.clone();
        let life = self.life.clone();
        let assets = self.assets.clone();
        let valid = site.is_some_and(|site| rows::allowed(&self.scope, site, confirmed.entry()));
        async move {
            if !valid || !life.live() {
                return Err(invalid());
            }
            let bytes = match confirmed.entry().target.clone() {
                Target::Url { url, member } => {
                    let bytes = plugin.ok_or_else(invalid)?.0.fetch_table(&url).await?;
                    if let Some(path) = member {
                        unblock(move || crate::services::named(bytes, &path)).await.map_err(|_| invalid())?
                    } else {
                        bytes
                    }
                }
                Target::Asset(path) => unblock(move || assets.read(&path)).await?,
                Target::Page(_) => return Err(invalid()),
            };
            if !life.live() || bytes.len() > model::ImportKind::MAX_BYTES {
                return Err(invalid());
            }
            Ok(bytes)
        }
        .boxed()
    }
}

fn invalid() -> Failure {
    Failure::new(FailureKind::Refused)
}
