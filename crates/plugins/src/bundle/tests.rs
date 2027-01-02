use std::io::Write;

use serde_json::json;
use zip::write::SimpleFileOptions;

use super::*;

fn manifest() -> Vec<u8> {
    let json =
        json!({"id": "maps", "name": "Maps", "version": "1.0", "api": sdk::API, "kind": "maps", "module": "maps.wasm", "locales": ["en"]});
    serde_json::to_vec(&json).unwrap()
}

fn write_folder(dir: &Path, files: &[(&str, &[u8])]) {
    for (name, bytes) in files {
        let file = dir.join(name);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, bytes).unwrap();
    }
}

/// Files by name, as a zip with every entry under `top`.
fn write_zip(file: &Path, top: &str, files: &[(&str, &[u8])]) {
    let mut zip = zip::ZipWriter::new(File::create(file).unwrap());
    for (name, bytes) in files {
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        zip.start_file(format!("{top}{name}"), options).unwrap();
        zip.write_all(bytes).unwrap();
    }
    zip.finish().unwrap();
}

fn files(manifest: &[u8]) -> Vec<(&str, &[u8])> {
    vec![
        ("manifest.json", manifest),
        ("maps.wasm", b"\0asm"),
        ("locales/en.ftl", b"a = A"),
        ("locales/bad tag.ftl", b"a = B"),
        ("locales/binary.ftl", &[0xFF, 0xFE]),
    ]
}

#[test]
fn a_folder_and_a_zip_of_the_same_files_have_the_same_digest_and_a_bad_catalog_is_skipped() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let manifest = manifest();
    write_folder(&dir.join("plugin"), &files(&manifest));
    let mut inside = files(&manifest);
    inside.push(("notes.txt", b"ignored"));
    write_zip(&dir.join("top.zip"), "maps/", &inside);
    write_zip(&dir.join("root.ZIP"), "", &files(&manifest));
    let from_folder = Bundle::read(&dir.join("plugin")).unwrap();
    assert_eq!(from_folder.hashes().keys().collect::<Vec<_>>(), ["locales/en.ftl", "manifest.json", "maps.wasm"]);
    for zip in ["top.zip", "root.ZIP"] {
        assert_eq!(Bundle::read(&dir.join(zip)).unwrap().digest(), from_folder.digest(), "{zip}");
    }
}

#[test]
fn a_catalog_whose_name_differs_only_by_case_from_an_earlier_one_is_skipped() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let manifest = manifest();
    let all: [(&str, &[u8]); 4] =
        [("manifest.json", &manifest), ("maps.wasm", b"\0asm"), ("locales/en-US.ftl", b"a = A"), ("locales/en-us.ftl", b"a = B")];
    write_zip(&dir.join("case.zip"), "", &all);
    let bundle = Bundle::read(&dir.join("case.zip")).unwrap();
    assert_eq!(bundle.texts().iter().map(|(tag, _)| &**tag).collect::<Vec<_>>(), ["en-US"]);
    assert!(bundle.hashes().contains_key("locales/en-US.ftl") && !bundle.hashes().contains_key("locales/en-us.ftl"));
}

#[test]
fn a_module_past_its_bound_or_a_pick_of_another_kind_is_refused() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let manifest = manifest();
    let big = vec![0u8; MODULE as usize + 1];
    write_zip(&dir.join("big.zip"), "", &[("manifest.json", &manifest), ("maps.wasm", &big)]);
    write_folder(&dir.join("plain"), &[("manifest.json", &manifest), ("maps.wasm", &big)]);
    write_folder(dir, &[("notes.txt", b"x")]);
    for pick in ["big.zip", "plain", "notes.txt"] {
        assert_eq!(Bundle::read(&dir.join(pick)).err().map(|e| e.failure.kind), Some(FailureKind::Refused), "{pick}");
    }
}

#[test]
fn at_most_sixteen_catalogs_load_and_one_past_its_size_is_skipped() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let manifest = manifest();
    let mut all = vec![("manifest.json", manifest.as_slice()), ("maps.wasm", b"\0asm".as_slice())];
    let names: Vec<_> = (0..20).map(|n| format!("locales/l{n:02}.ftl")).collect();
    all.extend(names.iter().map(|name| (name.as_str(), b"a = A".as_slice())));
    write_folder(&dir.join("many"), &all);
    assert_eq!(Bundle::read(&dir.join("many")).unwrap().texts().len(), MOST_CATALOGS);
    let big = vec![b'a'; CATALOG as usize + 1];
    write_folder(&dir.join("big"), &[("manifest.json", &manifest), ("maps.wasm", b"\0asm"), ("locales/big.ftl", &big)]);
    assert!(Bundle::read(&dir.join("big")).unwrap().texts().is_empty());
}

#[test]
fn a_plugins_files_are_read_bounded_and_one_that_cannot_be_used_is_told() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let manifest = manifest();
    let base = [("manifest.json", manifest.as_slice()), ("maps.wasm", b"\0asm".as_slice())];
    let mut all = base.to_vec();
    all.extend([("assets/a.png", b"a".as_slice()), ("assets/icons/b.svg", b"b"), ("assets/my cover.png", b"c"), ("assets/run.exe", b"d")]);
    write_folder(&dir.join("plugin"), &all);
    write_zip(&dir.join("plugin.zip"), "maps/", &all);
    let bundle = Bundle::read(&dir.join("plugin")).unwrap();
    assert_eq!(bundle.hashes().keys().collect::<Vec<_>>(), ["assets/a.png", "assets/icons/b.svg", "manifest.json", "maps.wasm"]);
    assert_eq!(bundle.notes.len(), 2, "{:?}", bundle.notes);
    assert_eq!(bundle.notes.iter().map(|note| note.file.as_str()).collect::<Vec<_>>(), ["assets/my cover.png", "assets/run.exe"]);
    let zipped = Bundle::read(&dir.join("plugin.zip")).unwrap();
    assert_eq!((zipped.digest(), &zipped.notes), (bundle.digest(), &bundle.notes));
    let mut twins = base.to_vec();
    twins.extend([("assets/A.png", b"a".as_slice()), ("assets/a.png", b"b")]);
    write_zip(&dir.join("twins.zip"), "", &twins);
    assert_eq!(Bundle::read(&dir.join("twins.zip")).unwrap().hashes().len(), 3);
    let names: Vec<_> = (0..=assets::MOST).map(|n| format!("assets/{n}.txt")).collect();
    let mut many = base.to_vec();
    many.extend(names.iter().map(|name| (name.as_str(), b"x".as_slice())));
    write_zip(&dir.join("many.zip"), "", &many);
    assert_eq!(Bundle::read(&dir.join("many.zip")).err().map(|e| e.failure.kind), Some(FailureKind::Refused));
    let big = vec![0u8; assets::FILE as usize + 1];
    let mut large = base.to_vec();
    large.push(("assets/big.png", &big));
    write_zip(&dir.join("large.zip"), "", &large);
    assert_eq!(Bundle::read(&dir.join("large.zip")).err().map(|e| e.failure.kind), Some(FailureKind::Refused));
}

#[test]
fn a_page_comes_with_the_plugin_and_an_unusable_part_of_it_is_only_told() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let mut json: serde_json::Value = serde_json::from_slice(&manifest()).unwrap();
    json["icon"] = json!("icon.png");
    let manifest = serde_json::to_vec(&json).unwrap();
    let base = [("manifest.json", manifest.as_slice()), ("maps.wasm", b"\0asm".as_slice())];
    let mut all = base.to_vec();
    all.extend([("README.md", "# Maps\u{202E}".as_bytes()), ("CHANGELOG.md", b"## 1.0"), ("icon.png", b"png")]);
    write_zip(&dir.join("page.zip"), "", &all);
    let bundle = Bundle::read(&dir.join("page.zip")).unwrap();
    let page = bundle.page();
    assert_eq!((page.readme.as_deref(), page.changelog.as_deref()), (Some("# Maps"), Some("## 1.0")));
    assert_eq!(page.icon.as_deref(), Some(b"png".as_slice()));
    assert_eq!(bundle.hashes().len(), 5, "every one of them is part of what is approved");
    let big = vec![b'a'; TEXT as usize + 1];
    let mut bad = base.to_vec();
    bad.extend([("README.md", b"\xFF".as_slice()), ("CHANGELOG.md", &big)]);
    write_zip(&dir.join("bad.zip"), "", &bad);
    let bundle = Bundle::read(&dir.join("bad.zip")).unwrap();
    assert_eq!(bundle.page(), PluginPage::default());
    assert_eq!(bundle.notes.iter().map(|note| note.file.as_str()).collect::<Vec<_>>(), ["README.md", "CHANGELOG.md", "icon.png"]);
}

#[test]
fn a_module_named_like_an_icon_is_still_checked_when_it_opens() {
    let temp = tempfile::tempdir().unwrap();
    let mut json: serde_json::Value = serde_json::from_slice(&manifest()).unwrap();
    json["module"] = json!("icon.wasm");
    let manifest = serde_json::to_vec(&json).unwrap();
    let dir = temp.path().join("plugin");
    write_folder(&dir, &[("manifest.json", &manifest), ("icon.wasm", b"\0asm"), ("README.md", b"a")]);
    let approved = Bundle::read(&dir).unwrap().hashes().clone();
    fs::write(dir.join("README.md"), b"b").unwrap();
    assert!(Bundle::installed(&dir, &approved).is_ok(), "what only the page shows is checked when it is read");
    fs::write(dir.join("icon.wasm"), b"\0bad").unwrap();
    assert!(Bundle::installed(&dir, &approved).is_err());
}
