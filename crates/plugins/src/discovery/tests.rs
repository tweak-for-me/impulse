use futures::executor::block_on;
use model::discovery::Status;

use super::*;
use crate::{Store, scope::Hosts};

fn listing(value: Value, files: bool) -> Result<Page> {
    let source = SourceId::plugin("search").unwrap();
    let hosts = Hosts::parse(&["files.example.org".into()]).unwrap();
    let scope = Scope { source: source.clone(), hosts: hosts.clone(), links: hosts };
    let site =
        Site { id: Ref::new(&source, "files"), host: Some("files.example.org".into()), title: "Site".into(), plugin: "Example".into() };
    rows::page(&scope, &site, &value, files, &Assets::none())
}

#[test]
fn unsafe_links_and_ambiguous_targets_never_become_downloads() {
    for url in [
        "https://other.org/t",
        "http://files.example.org/t",
        "https://a@files.example.org/t",
        "https://files.example.org/t#x",
        "https://files.example.org:123/t",
    ] {
        assert!(listing(json!({"rows":[{"name":"a.ct","url":url}]}), true).unwrap().rows.is_empty());
        assert!(listing(json!({"status":"closed","page":url}), false).is_err());
    }
    let url = "https://files.example.org/files.zip";
    let page = listing(
        json!({"rows":[
            {"name":"a.ct","url":url,"member":"dir/a.ct","size":12,"date":"2024-02-29"},
            {"name":"a.ct","url":url,"member":"other/a.ct"},
            {"name":"a.ct","url":url,"member":"dir/a.ct"},
            {"name":"a.ct","url":url,"member":"../a.ct"},
            {"name":"a.ct","url":url,"member":"dir/b.ct"},
            {"name":"a.ct","url":url,"file":"assets/a.ct"},
            {"name":"readme.txt","url":url,"member":"readme.txt","date":"2023-02-29"}
        ]}),
        true,
    )
    .unwrap();
    assert_eq!(page.rows.len(), 3);
    assert!(page.partial);
    assert_ne!(page.rows[0].id, page.rows[1].id);
    assert_eq!(page.rows[0].date.as_deref(), Some("2024-02-29"));
    assert!(page.rows[0].confirm().is_some());
    assert!(page.rows[2].confirm().is_none() && page.rows[2].date.is_none());
}

#[test]
fn a_result_is_a_page_not_a_file_even_if_its_title_ends_in_ct() {
    let page =
        listing(json!({"rows":[{"title":"a.ct","page":"https://files.example.org/one","version":"2.10","games":4,"author":"A"}]}), false)
            .unwrap();
    let row = &page.rows[0];
    assert!(row.confirm().is_none());
    assert_eq!((row.author.as_deref(), row.version.as_deref(), row.games), (Some("A"), Some("2.10"), Some(4)));
    assert!(listing(json!({"rows": vec![Value::Null; PAGE_SIZE+1]}), false).is_err());
    assert!(listing(json!({"rows":[],"next":"bad cursor"}), false).is_err());
    assert!(listing(json!({"rows":[],"going":true}), false).unwrap().going);
    let turned = json!({"rows":[{"title":"a\u{200e}b","page":"https://files.example.org/one"}]});
    assert!(listing(turned, false).unwrap().rows.is_empty(), "a mark no one sees");
    assert!(matches!(listing(json!({"status":"busy","retry_after":35}), false).unwrap().status, Status::Busy { .. }));
}

#[test]
fn an_installed_pack_finds_and_serves_only_its_approved_tables_without_a_module() {
    use model::{PluginHost, PluginOrigin};
    let dir = tempfile::tempdir().unwrap();
    let pick = dir.path().join("pick");
    std::fs::create_dir_all(pick.join("assets")).unwrap();
    let store = Store::new(dir.path().join("installed"), dir.path().join("lock"), dir.path().join("cache"));
    let manifest = json!({"id":"pack","name":"Offline","locales":["en"],"version":"1","api":sdk::API,
        "tables":[{"title":"Three","game":"Test Game","version":"1.2","author":"A","date":"2026-02-02","file":"assets/x.ct"}]});
    std::fs::write(pick.join("manifest.json"), manifest.to_string()).unwrap();
    assert!(store.inspect(&pick).is_err());
    let content = b"<CheatTable/>";
    std::fs::write(pick.join("assets/x.ct"), content).unwrap();
    let approval = store.inspect(&pick).unwrap();
    let tables = &approval.parts[0];
    assert_eq!(tables.place.slot(), Some(model::extensions::Slot::Tables));
    assert!(!tables.listens());
    store.install(&pick, &approval, &PluginOrigin::default(), None).unwrap();
    let id = SourceId::plugin("pack").unwrap();
    let active = store.open(&id).unwrap().active;
    let finder = active.finder.as_ref().unwrap();
    assert!(active.guest.is_none());
    let search =
        |query: &str, group: Option<&Entry>| block_on(finder.search(&finder.sites()[0].id, Locale::new("en"), query, group, None)).unwrap();
    assert!(search("missing", None).rows.is_empty());
    let found = search("TeSt-Game", None);
    let opened = search("TeSt-Game", Some(&found.rows[0]));
    let row = &opened.rows[0];
    assert_eq!((row.name.as_ref(), row.size), ("x.ct", Some(content.len() as u64)));
    assert_eq!(block_on(finder.download(row.confirm().unwrap())).unwrap(), content);
    store.remove(&id, false).unwrap();
    assert!(block_on(finder.download(finder.tables()[0].confirm().unwrap())).is_err());
}

fn finder(path: &std::path::Path, dir: &std::path::Path, net: crate::runtime::Net) -> Listings {
    let bundle = Bundle::read(path).unwrap();
    let life = Arc::default();
    let plugin = Plugin::open(&bundle, dir, dir.join("data"), &Default::default(), net, Assets::none(), Arc::clone(&life)).unwrap();
    Listings::new(&bundle, Assets::none(), Some(Arc::new(plugin)), life)
}

#[test]
fn a_script_finds_over_large_answers_passes_a_wait_on_and_leaves_the_file_to_add() {
    let dir = tempfile::tempdir().unwrap();
    let net = Arc::new(move |url: &str, _: u64, _: Duration| match url {
        "https://forum.example.org/list?start=0" => {
            let noise = "<li>".repeat(2000);
            let rows = (1..=50).map(|i| format!(r#"{noise}<a class="topic" href="/topic/{i}">Demo +{i}</a>"#));
            Ok(rows.collect::<String>().into_bytes())
        }
        "https://code.example.org/tree" => {
            let other = r#"{"path":"example/0123456789abcdef/data.json","type":"blob","mode":"100644","size":42},"#.repeat(40000);
            Ok(format!(r#"{{"truncated":false,"tree":[{other}{{"path":"Demo.ct","type":"blob","mode":"100644","size":13}}]}}"#)
                .into_bytes())
        }
        "https://code.example.org/demo/Demo.ct" => Ok(b"<CheatTable/>".to_vec()),
        _ => Err(sdk::wire::Error::new(sdk::wire::ErrorKind::Offline, "HTTP 429 Retry-After: 125")),
    });
    let finder = finder(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/finder"), dir.path(), net);
    let search = |site: usize, group: Option<&Entry>, cursor: Option<&str>| {
        block_on(finder.search(&finder.sites()[site].id, Locale::new("en"), "Demo", group, cursor)).unwrap()
    };
    let page = search(0, None, None);
    assert_eq!((page.rows.len(), page.next.as_deref()), (50, Some("50")), "{page:?}");
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
    assert!(matches!(search(0, None, Some("50")).status, Status::Busy { until } if until >= now + 125));
    let files = search(1, Some(&search(1, None, None).rows[0]), None);
    assert_eq!((files.rows.len(), files.rows[0].size), (1, Some(13)), "{files:?}");
    assert_eq!(block_on(finder.download(files.rows[0].confirm().unwrap())).unwrap(), b"<CheatTable/>");
}

fn bundled(dir: &std::path::Path, net: crate::runtime::Net) -> Listings {
    let folder = std::env::var("IMPULSE_PLUGINS").expect("IMPULSE_PLUGINS names the folder of the plugins' repository");
    finder(&std::path::Path::new(&folder).join("table-finder"), dir, net)
}

#[test]
#[ignore]
fn a_multi_megabyte_tree_fits_the_guest_budget_and_only_add_fetches_the_pinned_blob() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let dir = tempfile::tempdir().unwrap();
    let downloads = Arc::new(AtomicUsize::new(0));
    let count = downloads.clone();
    let net = Arc::new(move |url: &str, _: u64, _: Duration| {
        let commit = "a".repeat(40);
        let tree = "b".repeat(40);
        if url.ends_with("/robots.txt") {
            return Ok(Vec::new());
        }
        if url.contains("/search/repositories?") {
            return Ok(br#"{"items":[{"full_name":"example/Demo-Table"}],"total_count":1}"#.to_vec());
        }
        if url.contains("/releases?") {
            return Ok(b"[]".to_vec());
        }
        if url.ends_with("/commits?per_page=1") {
            return Ok(serde_json::to_vec(&json!([{"sha":commit, "commit":{"tree":{"sha":tree}}}])).unwrap());
        }
        if url.contains("/git/trees/") {
            let other = r#"{"mode":"100644","type":"blob","path":"example/0123456789abcdef/data.json","size":42},"#.repeat(40000);
            let body = format!(r#"{{"truncated":false,"tree":[{other}{{"mode":"100644","type":"blob","path":"Demo.ct","size":13}}]}}"#);
            assert!(body.len() > 3_200_000);
            return Ok(body.into_bytes());
        }
        assert_eq!(url, format!("https://raw.githubusercontent.com/example/Demo-Table/{commit}/Demo.ct"));
        count.fetch_add(1, Ordering::Relaxed);
        Ok(b"<CheatTable/>".to_vec())
    });
    let finder = bundled(dir.path(), net);
    let site = &finder.sites()[1].id;
    let search = |group: Option<&Entry>| block_on(finder.search(site, Locale::new("en"), "Demo", group, None)).unwrap();
    let page = search(None);
    assert_eq!(page.rows.len(), 1, "{page:?}");
    let files = search(Some(&page.rows[0]));
    assert_eq!(downloads.load(Ordering::Relaxed), 0);
    let file = &files.rows[0];
    assert_eq!(file.size, Some(13));
    let mut swapped = file.clone();
    swapped.target = Target::Url { url: "https://raw.githubusercontent.com/other.ct".into(), member: None };
    assert!(block_on(finder.download(swapped.confirm().unwrap())).is_err());
    assert_eq!(block_on(finder.download(file.confirm().unwrap())).unwrap(), b"<CheatTable/>");
    assert_eq!(downloads.load(Ordering::Relaxed), 1);
}

#[test]
#[ignore]
fn a_forum_listing_fits_the_guest_budget_and_a_cooldown_is_not_a_guest_fault() {
    let dir = tempfile::tempdir().unwrap();
    let listed = std::sync::atomic::AtomicBool::new(false);
    let net = Arc::new(move |url: &str, _: u64, _: Duration| {
        if url.ends_with("/robots.txt") {
            return Ok(Vec::new());
        }
        if url.contains("viewtopic.php?") {
            return Ok(br#"<div id="p300"><a class="username-coloured">user</a><time datetime="2026-02-01T12:05:00Z"></time><dl class="file"><a class="postlink" href="./download/file.php?id=32">One.CT</a><dd>123 KiB</dd></dl></div>"#.to_vec());
        }
        if !listed.swap(true, std::sync::atomic::Ordering::Relaxed) {
            let space = "x".repeat(1800);
            let controls =
                r#"<li class="button"><a href="./viewtopic.php?f=4&amp;t=34210&amp;start=1800" title="Go to page 121">121</a></li>"#
                    .repeat(12);
            let mut html = String::new();
            for i in 1..=50 {
                html.push_str(&format!(r#"<li class="row"><a class="topictitle" href="./viewtopic.php?t={i}">Demo +{i}</a><time datetime="2026-04-12T12:00:00Z"></time><div class="topic-poster left-box"><a class="username">Author</a></div>{space}{controls}</li>"#));
            }
            html.push_str(r#"<a href="./viewforum.php?f=4&amp;sk=s&amp;sd=a&amp;start=50">2</a>"#);
            return Ok(html.into_bytes());
        }
        Err(sdk::wire::Error::new(sdk::wire::ErrorKind::Offline, "HTTP 429 Retry-After: 125"))
    });
    let finder = bundled(dir.path(), net);
    let search = |cursor: Option<&str>| block_on(finder.search(&finder.sites()[0].id, Locale::new("en"), "Demo", None, cursor)).unwrap();
    let page = search(None);
    assert_eq!(page.rows.len(), 50, "{page:?}");
    assert!(page.going);
    assert_eq!(page.rows[0].author.as_deref(), Some("Author"));
    let opened = block_on(finder.search(&finder.sites()[0].id, Locale::new("en"), "Demo", Some(&page.rows[0]), None)).unwrap();
    assert_eq!(opened.rows.len(), 1, "{opened:?}");
    assert_eq!(opened.rows[0].size, Some(123 * 1024));
    assert_eq!(opened.rows[0].date.as_deref(), Some("2026-02-01"));
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
    assert!(matches!(search(page.next.as_deref()).status, Status::Busy { until } if until >= now + 125));
}

/// A forum of 17 576 topics, listed by name.
#[test]
#[ignore]
fn a_game_is_looked_up_in_a_whole_forum_within_the_budget() {
    const PAGES: usize = 352;
    let letter = |i: usize| char::from(b'a' + (i % 26) as u8);
    let net = Arc::new(move |url: &str, _: u64, _: Duration| {
        let Some((_, start)) = url.split_once("&start=") else { return Ok(Vec::new()) };
        let start = start.parse::<usize>().unwrap().min((PAGES - 1) * 50);
        let mut page = String::from("<title>Tables</title>");
        for i in start..(start + 50).min(26 * 26 * 26) {
            let by = r#"<a href="./memberlist.php?mode=viewprofile" class="username">Somebody Long</a>"#;
            let time = r#"<time datetime="2026-06-01T10:00:00+00:00">"#;
            let noise = "<span>\t\t\t\t</span>".repeat(120);
            page += &format!(
                r#"<li class="row bg1"><a href="./viewtopic.php?t={}" class="topictitle">{}{}{} Kingdom +{i} [Version 1.{i}]</a>
                {noise}{by}{time}<div class="topic-poster left-box">{by}{time}</div>{by}{time}</li>"#,
                i + 1,
                letter(i / 676),
                letter(i / 26),
                letter(i),
            );
        }
        for other in [0, PAGES - 1].into_iter().filter(|at| at * 50 != start) {
            page += &format!(r#"<a href="./viewforum.php?f=4&amp;sk=s&amp;sd=a&amp;start={}">{}</a>"#, other * 50, other + 1);
        }
        Ok(page.into_bytes())
    });
    let dir = tempfile::tempdir().unwrap();
    let finder = bundled(dir.path(), net);
    let site = finder.sites()[0].id.clone();
    for query in ["Aaa Kingdom", "Mqs Kingdom", "Zzz Kingdom"] {
        let (mut next, mut calls, mut longest, mut found) = (None::<String>, 0, Duration::ZERO, Vec::new());
        loop {
            let begun = Instant::now();
            let page = block_on(finder.search(&site, Locale::new("en"), query, None, next.as_deref())).unwrap();
            assert_eq!(page.status, Status::Ready);
            found.extend(page.rows.into_iter().map(|row| row.name));
            (next, calls, longest) = (page.next, calls + 1, longest.max(begun.elapsed()));
            if next.is_none() || !page.going && !found.is_empty() {
                break;
            }
        }
        assert!(found.iter().any(|name| name.to_lowercase().starts_with(&query.to_lowercase())), "{query}: {found:?}");
        assert!(calls <= 24, "{query}: {calls} calls");
        eprintln!("{query}: {calls} calls, the longest {longest:?}");
    }
}
