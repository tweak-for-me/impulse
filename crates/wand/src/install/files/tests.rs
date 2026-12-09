use std::{env, io::Cursor};

use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

use super::*;

const APP: &str = "lib/net45/resources/app.asar.unpacked/static/unpacked/";

fn line(file: &str) -> String {
    format!("0123456789ABCDEF0123456789ABCDEF01234567 {file} 1000\r\n")
}

#[test]
fn the_newest_full_package_wins_by_number_and_deltas_and_bad_lines_are_skipped() {
    let feed = format!(
        "\u{feff}{}{}{}{}{}{}{}",
        line("Wand-12.76.0-full.nupkg"),
        line("Wand-12.100.0-full.nupkg"),
        line("Wand-12.101.0-delta.nupkg"),
        line("WeMod-13.0.0-full.nupkg"),
        "short line\r\nZZ Wand-99.0.0-full.nupkg 5\r\n",
        "0123456789ABCDEF0123456789ABCDEF01234567 Wand-98.0.0-full.nupkg many\r\n",
        line("Wand-12.9.0-full.nupkg"),
    );
    let found = pick_latest(&feed).unwrap();
    assert_eq!((found.label(), found.size, found.url().as_str()), ("12.100.0".into(), 1000, &*format!("{FEED}Wand-12.100.0-full.nupkg")));
    assert_eq!(pick_latest("nothing readable\n").map(|r| r.label()), None);
    assert_eq!(pick_latest(&line("Wand-1.0.0-beta-full.nupkg")), None, "a label that is not a number names no folder");
}

#[test]
fn only_the_trainer_files_are_wanted_by_their_path_in_the_install() {
    let path = |rest: &str| wanted(&format!("{APP}{rest}")).map(str::to_owned);
    let inside = |rest: &str| Some(format!("resources/app.asar.unpacked/static/unpacked/{rest}"));
    assert_eq!(path("trainerlib/tophat_service_x64.dll"), inside("trainerlib/tophat_service_x64.dll"));
    assert_eq!(path("trainerlib/stub/TrainerLib_x64.dll"), inside("trainerlib/stub/TrainerLib_x64.dll"));
    assert_eq!(path("auxiliary/GameLauncher.exe"), inside("auxiliary/GameLauncher.exe"));
    assert_eq!(path("overlay/overlay_game_x64.dll"), inside("overlay/overlay_game_x64.dll"));
    for other in [
        "trainerlib/",
        "trainerlib/stub/",
        "auxiliary/WandAuxiliaryService.exe",
        "overlay/overlay_addon.node",
        "icon.ico",
        "trainerlib/a.dll:x",
    ] {
        assert_eq!(path(other), None, "{other}");
    }
    assert_eq!(wanted("lib/net45/trainerlib/a.dll"), None);
    assert_eq!(wanted("other/resources/app.asar.unpacked/static/unpacked/trainerlib/a.dll"), None);
}

/// Bytes that deflate hardly at all (xorshift).
fn noise(len: usize) -> Vec<u8> {
    let mut state = 0x9E37_79B9_7F4A_7C15u64;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    (0..len).map(|_| (next() >> 24) as u8).collect()
}

fn package(entries: &[(String, Vec<u8>)]) -> Vec<u8> {
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    for (name, data) in entries {
        match name.ends_with('/') {
            true => zip.add_directory(name, options).unwrap(),
            false => {
                zip.start_file(name, options).unwrap();
                zip.write_all(data).unwrap();
            }
        }
    }
    zip.finish().unwrap().into_inner()
}

fn memory(bytes: &[u8]) -> impl Fn(u64, u64) -> Result<Vec<u8>> + '_ {
    move |from, len| Ok(bytes[from as usize..(from + len).min(bytes.len() as u64) as usize].to_vec())
}

fn fixture(name: &str) -> PathBuf {
    let dir = env::temp_dir().join(format!("impulse-wand-files-{name}-{}", process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// The wanted entries come first in the package and an unwanted big one last, as the real package lays them out.
fn sample() -> (Vec<u8>, Vec<(String, Vec<u8>)>) {
    let wanted: Vec<_> = [
        ("trainerlib/tophat_service_x64.dll", noise(3 << 20)),
        ("trainerlib/stub/TrainerLib_x64.dll", b"stub".repeat(100)),
        ("auxiliary/GameLauncher.exe", b"launcher".repeat(500)),
        ("overlay/overlay_game_x64.dll", noise(100_000)),
    ]
    .map(|(name, data)| (format!("{APP}{name}"), data))
    .into();
    let mut entries = vec![(format!("{APP}trainerlib/"), Vec::new())];
    entries.extend(wanted.iter().cloned());
    entries.extend([
        (format!("{APP}overlay/overlay_addon.node"), noise(50_000)),
        ("lib/net45/Wand.exe".to_owned(), b"app".to_vec()),
        // Normalizes to a name that is not wanted; the second leaves the package and is not an entry at all.
        (format!("{APP}trainerlib/../../../../evil.dll"), b"evil".to_vec()),
        (format!("{APP}trainerlib/../../../../../../../../evil.dll"), b"evil".to_vec()),
        (format!("{APP}capture/big.bin"), noise(8 << 20)),
    ]);
    (package(&entries), wanted)
}

#[test]
fn the_wanted_entries_are_extracted_from_a_package_read_by_ranges() {
    let (zip, wanted) = sample();
    let dest = fixture("extract");
    let fetched = Cell::new(0);
    let get = |from, len| {
        fetched.set(fetched.get() + len);
        memory(&zip)(from, len)
    };
    let mut seen = Vec::new();
    let files = extract(get, zip.len() as u64, &dest, |done, total| {
        seen.push((done, total));
        true
    })
    .unwrap();
    assert_eq!(files.len(), 4);
    for (name, data) in &wanted {
        let inside = name.strip_prefix(ROOT).unwrap();
        assert_eq!(&fs::read(dest.join(inside)).unwrap(), data, "{inside}");
    }
    assert!(!dest.join("evil.dll").exists() && !dest.parent().unwrap().join("evil.dll").exists());
    let written: usize = walk(&dest).len();
    assert_eq!(written, 4, "nothing else is written");
    assert!(fetched.get() < zip.len() as u64 / 2, "the big entry past the wanted ones is not fetched: {} of {}", fetched.get(), zip.len());
    assert!(seen.windows(2).all(|pair| pair[0].0 <= pair[1].0) && seen.iter().all(|(done, total)| done <= total), "{seen:?}");
    assert!(seen.len() >= 2);
    fs::remove_dir_all(&dest).unwrap();
}

fn walk(dir: &Path) -> Vec<PathBuf> {
    let mut all = Vec::new();
    for entry in fs::read_dir(dir).unwrap().flatten() {
        match entry.path().is_dir() {
            true => all.extend(walk(&entry.path())),
            false => all.push(entry.path()),
        }
    }
    all
}

#[test]
fn a_package_whose_etag_changes_midway_is_refused() {
    let (zip, _) = sample();
    let dest = fixture("etag");
    let calls = Cell::new(0);
    let range = |from, len| {
        calls.set(calls.get() + 1);
        let etag = if calls.get() <= 1 { "a" } else { "b" };
        Ok(fetch::Response { status: 206, etag: Some(etag.into()), body: memory(&zip)(from, len)?, edge: String::new() })
    };
    let error = extract(pinned(range), zip.len() as u64, &dest, |_, _| true).unwrap_err();
    assert!(format!("{error:#}").contains("changed while it was read"), "{error:#}");

    let same = |from, len| Ok(fetch::Response { status: 206, etag: Some("a".into()), body: memory(&zip)(from, len)?, edge: String::new() });
    assert_eq!(extract(pinned(same), zip.len() as u64, &dest, |_, _| true).unwrap().len(), 4);
    let other = |_, _| Ok(fetch::Response { status: 200, etag: None, body: Vec::new(), edge: String::new() });
    assert!(pinned(other)(0, 1).is_err(), "a range answered by anything but a 206");
    fs::remove_dir_all(&dest).unwrap();
}

#[test]
fn a_receiver_that_is_gone_stops_the_read() {
    let (zip, _) = sample();
    let dest = fixture("stop");
    let error = extract(memory(&zip), zip.len() as u64, &dest, |_, _| false).unwrap_err();
    assert!(format!("{error:#}").contains("nobody is waiting"), "{error:#}");
    fs::remove_dir_all(&dest).unwrap();
}

#[test]
fn a_file_that_is_not_signed_by_wemod_fails_the_copy_with_its_text() {
    let dir = fixture("unsigned");
    let file = dir.join("tophat_service_x64.dll");
    fs::write(&file, b"MZ not signed").unwrap();
    let failure = Failure::from(verify(&[file]).unwrap_err());
    assert_eq!((failure.kind, failure.message), (FailureKind::Refused, Some(text(FILES_UNSIGNED))));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_newest_copy_stays_and_older_ones_and_stale_staging_go() {
    let data = fixture("prune");
    let ours = root(&data);
    install::test_install(&ours, "app-12.9.0", true);
    let newest_dir = install::test_install(&ours, "app-12.100.0", true);
    install::test_install(&ours, "app-13.0.0", false);
    let stale = ours.join(format!("{STAGING}1-0"));
    let live = ours.join(format!("{STAGING}{}-7", process::id()));
    fs::create_dir_all(stale.join("x")).unwrap();
    fs::create_dir_all(&live).unwrap();

    prune(&data);
    let mut left: Vec<_> = fs::read_dir(&ours).unwrap().map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned()).collect();
    left.sort();
    let mut kept = vec![live.file_name().unwrap().to_string_lossy().into_owned(), "app-12.100.0".to_owned()];
    kept.sort();
    assert_eq!(left, kept);
    assert_eq!(newest(&data).unwrap().root(), newest_dir);
    prune(&fixture("nothing"));
    fs::remove_dir_all(&data).unwrap();
}

#[test]
fn a_newer_feed_version_is_news_only_for_our_copy() {
    let data = fixture("newer");
    let real = fixture("newer-real");
    let ours = newest_copy_of(&data, "app-12.76.0");
    let elsewhere = install::resolve(&install::test_install(&real, "app-12.76.0", true)).unwrap();
    let release = |label: &str| release(&line(&format!("Wand-{label}-full.nupkg"))).unwrap();
    assert!(newer(&data, &ours, &release("12.76.1")) && newer(&data, &ours, &release("12.100.0")));
    assert!(!newer(&data, &ours, &release("12.76.0")) && !newer(&data, &ours, &release("12.9.0")));
    assert!(!newer(&data, &elsewhere, &release("13.0.0")), "a real install updates itself");
    assert!(is_ours(&data, &ours) && !is_ours(&data, &elsewhere));
    fs::remove_dir_all(&data).unwrap();
    fs::remove_dir_all(&real).unwrap();
}

pub(crate) fn newest_copy_of(data: &Path, folder: &str) -> Install {
    install::resolve(&install::test_install(&root(data), folder, true)).unwrap()
}

/// Reaches WeMod's CDN and downloads the package's trainer files (about 66 MB of its 265 MB) into a temp folder,
/// checking each one's signature as the app does. Run by hand: `cargo test -p wand the_real_files -- --ignored --nocapture`.
#[test]
#[ignore = "downloads about 66 MB from WeMod's CDN"]
fn the_real_files_download_and_every_one_is_signed() {
    let data = fixture("real");
    let started = std::time::Instant::now();
    let latest = latest().unwrap();
    let mut last = (0, 0);
    let install = get(
        &data,
        &latest,
        |done, total| {
            last = (done, total);
            true
        },
        || true,
    )
    .unwrap();
    let files = walk(install.root());
    println!(
        "{} {}: {} files, {} bytes fetched of {}, {:.1?}",
        install.label(),
        install.root().display(),
        files.len(),
        last.0,
        last.1,
        started.elapsed()
    );
    assert_eq!(files.len(), 25);
    assert!(install.trainerlib().is_dir() && install.game_launcher().is_file());
    assert!(install.overlay(true).is_file() && install.overlay(false).is_file());
    assert!(is_ours(&data, &install) && newest(&data).is_some_and(|found| found == install));
    fs::remove_dir_all(&data).unwrap();
}
