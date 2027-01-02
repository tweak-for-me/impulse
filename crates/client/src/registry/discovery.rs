//! One query, independent sites. Dropping the reply stream cancels its outstanding work.

use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

use futures::{
    StreamExt,
    future::BoxFuture,
    stream::{self, BoxStream},
};
use model::{
    Failure, FailureKind, ImportStep, Imported, Locale, Ref, SourceId,
    discovery::{Entry, Finder, Page, Site, Status},
};

use super::Registry;

#[derive(Clone, Debug, PartialEq)]
pub enum State {
    Searching,
    Stopped,
    Found,
    Empty,
    Busy(u64),
    Closed(Arc<str>),
    Unavailable,
}

pub struct Listing {
    pub site: Site,
    pub state: State,
    pub count: usize,
    pub more: bool,
    finder: Arc<dyn Finder>,
    cursor: Cursor,
    going: bool,
    /// Answers since the user asked.
    asked: usize,
}

/// Where a list goes on from.
#[derive(Default)]
pub struct Cursor {
    pub next: Option<String>,
    seen: HashSet<String>,
}

impl Cursor {
    /// To `next`, never to a page that was asked for before. A site that asked to wait keeps its page.
    pub fn turn(&mut self, next: Option<String>, status: &Status) {
        if !matches!(status, Status::Busy { .. }) {
            self.next = next.filter(|cursor| self.seen.insert(cursor.clone()));
        }
    }
}

/// How many answers of a site that has not come to its end, or to a table, are asked for one after another.
const ONWARD: usize = 24;

pub struct Reply {
    generation: Arc<()>,
    index: usize,
    result: Result<Page, Failure>,
}

pub struct Search {
    generation: Arc<()>,
    locale: Locale,
    query: String,
    sites: Vec<Listing>,
    rows: Vec<Arc<Entry>>,
    positions: HashMap<Ref, usize>,
    versions: HashMap<Ref, Vec<(usize, String)>>,
}

fn version(value: Option<&str>) -> Vec<(usize, String)> {
    let mut digits: Vec<_> = value
        .unwrap_or_default()
        .split(|c: char| !c.is_ascii_digit())
        .filter(|s| !s.is_empty())
        .map(|s| {
            let part = s.trim_start_matches('0');
            (part.len(), part.to_owned())
        })
        .collect();
    while digits.len() > 1 && digits.last().is_some_and(|(len, _)| *len == 0) {
        digits.pop();
    }
    digits
}

impl Search {
    pub fn new(finders: impl IntoIterator<Item = Arc<dyn Finder>>, locale: Locale, query: &str) -> Self {
        let mut sites = Vec::new();
        for finder in finders.into_iter().filter(|f| f.current()) {
            for site in finder.sites() {
                sites.push(Listing {
                    site: site.clone(),
                    state: State::Empty,
                    count: 0,
                    more: true,
                    finder: finder.clone(),
                    cursor: Cursor::default(),
                    going: false,
                    asked: 0,
                });
            }
        }
        sites.sort_by_key(|listing| listing.site.host.is_none());
        Self {
            generation: Arc::new(()),
            locale,
            query: query.trim().into(),
            sites,
            rows: Vec::new(),
            positions: HashMap::new(),
            versions: HashMap::new(),
        }
    }

    pub fn sites(&self) -> &[Listing] {
        &self.sites
    }
    pub fn rows(&self) -> &[Arc<Entry>] {
        &self.rows
    }
    pub fn position(&self, id: &Ref) -> Option<usize> {
        self.positions.get(id).copied()
    }

    /// Drop the stream as well. Replies already queued in the UI cannot then land.
    pub fn stop(&mut self) {
        self.generation = Arc::new(());
        for listing in &mut self.sites {
            listing.more = false;
            if matches!(listing.state, State::Searching | State::Busy(_)) {
                listing.state = State::Stopped;
            }
        }
    }

    pub fn finder(&self, site: &Ref) -> Option<Arc<dyn Finder>> {
        self.sites.iter().find(|s| s.site.id == *site && s.finder.current()).map(|s| s.finder.clone())
    }

    /// Start the first page, or the next page on scroll. Each site may have one request in flight.
    pub fn more(&mut self) -> BoxStream<'static, Reply> {
        self.sites.iter_mut().for_each(|site| site.asked = 0);
        self.request(|site| site.more)
    }

    /// The rest of what the user asked for, with no press: of a site that is not through, or has found nothing yet.
    pub fn onward(&mut self) -> BoxStream<'static, Reply> {
        self.request(|site| site.more && (site.going || site.count == 0) && site.asked < ONWARD)
    }

    /// Only sites whose wait has ended, at the page that asked to wait.
    pub fn retry(&mut self, now: u64) -> BoxStream<'static, Reply> {
        self.request(|site| matches!(site.state, State::Busy(until) if until <= now))
    }

    fn request(&mut self, ready: impl Fn(&Listing) -> bool) -> BoxStream<'static, Reply> {
        let mut pending = Vec::new();
        for (index, listing) in self.sites.iter_mut().enumerate() {
            if !ready(listing) {
                continue;
            }
            listing.more = false;
            listing.state = State::Searching;
            let generation = self.generation.clone();
            let answer = listing.finder.search(&listing.site.id, self.locale.clone(), &self.query, None, listing.cursor.next.as_deref());
            pending.push(Box::pin(stream::once(async move { Reply { generation, index, result: answer.await } })));
        }
        stream::select_all(pending).boxed()
    }

    /// False for a reply from a retired plugin or a previous search.
    pub fn apply(&mut self, reply: Reply) -> bool {
        if !Arc::ptr_eq(&self.generation, &reply.generation) {
            return false;
        }
        let site = &mut self.sites[reply.index];
        if !site.finder.current() {
            site.state = State::Unavailable;
            return false;
        }
        let Ok(page) = reply.result else {
            site.state = State::Unavailable;
            return true;
        };
        let before = site.count;
        for row in page.rows {
            if row.site != site.site.id || self.versions.contains_key(&row.id) {
                continue;
            }
            self.versions.insert(row.id.clone(), version(row.version.as_deref()));
            self.rows.push(Arc::new(row));
            site.count += 1;
        }
        site.cursor.turn(page.next, &page.status);
        site.more = site.cursor.next.is_some() && page.status == Status::Ready;
        (site.going, site.asked) = (page.going, site.asked + 1);
        site.state = match page.status {
            Status::Busy { until } => State::Busy(until),
            Status::Closed { page } => State::Closed(page),
            Status::Unavailable => State::Unavailable,
            Status::Ready if site.more && site.count == 0 => State::Searching,
            Status::Ready if site.count != 0 => State::Found,
            Status::Ready if page.partial => State::Unavailable,
            Status::Ready => State::Empty,
        };
        if before != site.count {
            self.rows.sort_by(|a, b| {
                self.versions[&b.id]
                    .cmp(&self.versions[&a.id])
                    .then_with(|| b.date.cmp(&a.date))
                    .then_with(|| a.id.source().as_str().cmp(b.id.source().as_str()))
                    .then_with(|| a.id.id().cmp(b.id.id()))
            });
            self.positions.extend(self.rows.iter().enumerate().map(|(i, e)| (e.id.clone(), i)));
        }
        true
    }

    pub fn files(&self, id: &Ref, cursor: Option<&str>) -> Option<BoxFuture<'static, Result<Page, Failure>>> {
        let row = &self.rows[self.position(id)?];
        Some(self.finder(&row.site)?.search(&row.site, self.locale.clone(), &self.query, Some(row), cursor))
    }
}

impl Registry {
    /// Add goes straight into untrusted native intake. Choosing a game is a later, separate edit.
    pub fn add_table(&self, source: &SourceId, finder: Arc<dyn Finder>, file: &Entry) -> BoxStream<'static, ImportStep<Imported>> {
        self.intake(source, finder, file, false)
    }

    /// Prepare a plugin row from Choose, then pass the receipt alongside local picks to `change_tables`.
    pub fn plugin_table(&self, source: &SourceId, finder: Arc<dyn Finder>, id: &Ref) -> BoxStream<'static, ImportStep<Imported>> {
        let Some(file) = finder.tables().iter().find(|table| table.id == *id) else {
            return stream::iter([ImportStep::Done(Err(Failure::new(FailureKind::NotFound)))]).boxed();
        };
        self.intake(source, finder.clone(), file, true)
    }

    fn intake(&self, source: &SourceId, finder: Arc<dyn Finder>, file: &Entry, private: bool) -> BoxStream<'static, ImportStep<Imported>> {
        let failed = |e| stream::iter([ImportStep::Done(Err(e))]).boxed();
        let Some((intake, scope)) = self.route(source, |c| c.imports.as_ref()) else { return failed(super::unserved(source.as_str())) };
        let pick = file.confirm();
        let steps = stream::once(async move {
            let refused = || failed(Failure::new(FailureKind::Refused));
            let Some(pick) = pick.filter(|_| finder.current()) else { return refused() };
            let file = pick.entry().clone();
            match finder.download(pick).await {
                Ok(bytes) if finder.current() && private => intake.import_asset(&file, bytes),
                Ok(bytes) if finder.current() => intake.import_bytes(file.filename().to_owned(), bytes),
                Ok(_) => refused(),
                Err(e) => failed(e),
            }
        });
        scope.cut(steps.flatten().boxed())
    }
}

#[cfg(test)]
mod tests {
    use futures::{FutureExt, executor::block_on};
    use model::discovery::{Confirmed, Target};

    use super::*;

    struct Fake(Vec<Site>);

    impl Finder for Fake {
        fn current(&self) -> bool {
            true
        }
        fn sites(&self) -> &[Site] {
            &self.0
        }
        fn search(
            &self,
            site: &Ref,
            _: Locale,
            query: &str,
            _: Option<&Entry>,
            cursor: Option<&str>,
        ) -> BoxFuture<'static, Result<Page, Failure>> {
            assert_eq!(query, "A");
            let row = |name: &str, version: Option<&str>, date: &str| Entry {
                id: Ref::new(site.source(), name),
                site: site.clone(),
                name: name.into(),
                host: "example.org".into(),
                target: Target::Page("https://example.org/".into()),
                table: false,
                date: Some(date.into()),
                version: version.map(Arc::from),
                author: None,
                game: None,
                games: None,
                size: None,
            };
            let page = match site.id() {
                "a" => Page {
                    rows: vec![row("focused", Some("v1.9"), "2026-02-02"), row("unknown", None, "2026-12-01")],
                    next: Some("1".into()),
                    ..Page::default()
                },
                "b" => Page {
                    rows: vec![row("newer", Some("1.10"), "2020-03-01"), row("later", Some("1.09.0"), "2026-02-03")],
                    ..Page::default()
                },
                "e" => Page { next: Some(cursor.map_or(0, |at| at.parse::<usize>().unwrap() + 1).to_string()), ..Page::default() },
                "c" => Page { status: Status::Busy { until: 57 }, ..Page::default() },
                _ => Page::default(),
            };
            futures::future::ready(Ok(page)).boxed()
        }
        fn download(&self, _: Confirmed) -> BoxFuture<'static, Result<Vec<u8>, Failure>> {
            panic!()
        }
    }

    fn search() -> Search {
        let finder = |source: &str, ids: &[&str]| -> Arc<dyn Finder> {
            let source = SourceId::new(source).unwrap();
            Arc::new(Fake(
                ids.iter()
                    .map(|id| Site {
                        id: Ref::new(&source, id),
                        title: (*id).into(),
                        plugin: "Plugin".into(),
                        host: (*id != "d").then(|| "example.org".into()),
                    })
                    .collect(),
            ))
        };
        Search::new([finder("one", &["a", "c"]), finder("two", &["d", "b"])], Locale::new("en"), " A ")
    }

    #[test]
    fn local_packs_follow_the_sites_that_receive_the_query() {
        let search = search();
        assert_eq!(search.sites().iter().map(|s| s.site.id.id()).collect::<Vec<_>>(), ["a", "c", "b", "d"]);
        assert!(search.sites()[3].site.host.is_none());
    }

    #[test]
    fn late_sites_sort_numerically_and_keep_focus_across_pages_and_plugins() {
        let mut search = search();
        let mut pages = block_on(search.more().collect::<Vec<_>>());
        assert!(search.sites().iter().all(|s| s.state == State::Searching));
        pages.sort_by_key(|reply| reply.index);
        assert!(search.apply(pages.remove(0)));
        let focus = search.rows()[0].clone();
        for page in pages {
            assert!(search.apply(page));
        }
        assert_eq!(search.rows().iter().map(|r| &*r.name).collect::<Vec<_>>(), ["newer", "later", "focused", "unknown"]);
        assert!(Arc::ptr_eq(&focus, &search.rows()[search.position(&focus.id).unwrap()]));
        assert_eq!(search.sites()[1].state, State::Busy(57));
        assert_eq!(search.sites()[3].state, State::Empty);
        let mut more = search.more();
        assert!(search.apply(block_on(more.next()).unwrap()));
        assert!(!search.sites()[0].more && search.sites()[0].count == 2);
        assert!(block_on(more.next()).is_none());
    }

    #[test]
    fn a_site_that_finds_nothing_is_read_on_a_few_pages_at_a_time() {
        let source = SourceId::new("one").unwrap();
        let site = Site { id: Ref::new(&source, "e"), title: "e".into(), plugin: "Plugin".into(), host: Some("example.org".into()) };
        let mut search = Search::new([Arc::new(Fake(vec![site])) as Arc<dyn Finder>], Locale::new("en"), "A");
        for _ in 0..2 {
            let mut replies = block_on(search.more().collect::<Vec<_>>());
            let mut pages = 0;
            while let Some(reply) = replies.pop() {
                search.apply(reply);
                pages += 1;
                replies = block_on(search.onward().collect());
            }
            assert_eq!(pages, ONWARD);
            assert!(search.sites()[0].more);
        }
    }

    #[test]
    fn a_busy_site_retries_its_own_page_once_without_paging_its_neighbors() {
        let mut search = search();
        for page in block_on(search.more().collect::<Vec<_>>()) {
            search.apply(page);
        }
        assert!(block_on(search.retry(56).next()).is_none());
        let replies = block_on(search.retry(57).collect::<Vec<_>>());
        assert_eq!(replies.len(), 1);
        assert_eq!(replies[0].index, 1);
        assert!(search.sites()[0].more);
        assert!(block_on(search.retry(58).next()).is_none());
        search.apply(replies.into_iter().next().unwrap());
        search.stop();
        assert!(block_on(search.retry(59).next()).is_none());
    }

    #[test]
    fn queued_replies_are_ignored_after_stop_and_by_a_different_search() {
        let mut first = search();
        let mut pending = first.more();
        first.stop();
        assert!(!first.apply(block_on(pending.next()).unwrap()));
        assert!(!search().apply(block_on(pending.next()).unwrap()));
        assert!(first.rows().is_empty());
    }
}
