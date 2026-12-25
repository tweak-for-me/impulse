use super::*;

#[test]
fn a_file_that_is_not_signed_by_wemod_fails_the_copy_with_its_text() {
    let temp = tempfile::tempdir().unwrap();
    let file = temp.path().join("tophat_service_x64.dll");
    fs::write(&file, b"MZ not signed").unwrap();
    let failure = Failure::from(verify(&[file]).unwrap_err());
    assert_eq!((failure.kind, failure.message), (FailureKind::Refused, Some(text(FILES_UNSIGNED))));
}

#[test]
fn the_newest_copy_stays_and_older_ones_and_stale_staging_go() {
    let temp = tempfile::tempdir().unwrap();
    let data = temp.path();
    let ours = root(data);
    install::test_install(&ours, "app-12.9.0", true);
    let newest_dir = install::test_install(&ours, "app-12.100.0", true);
    install::test_install(&ours, "app-13.0.0", false);
    let stale = ours.join(format!("{STAGING}1-0"));
    let live = ours.join(format!("{STAGING}{}-7", process::id()));
    fs::create_dir_all(stale.join("x")).unwrap();
    fs::create_dir_all(&live).unwrap();

    prune(data);
    let mut left: Vec<_> = fs::read_dir(&ours).unwrap().map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned()).collect();
    left.sort();
    let mut kept = vec![live.file_name().unwrap().to_string_lossy().into_owned(), "app-12.100.0".to_owned()];
    kept.sort();
    assert_eq!(left, kept);
    assert_eq!(newest(data).unwrap().root(), newest_dir);
    prune(&data.join("nothing"));
}

#[test]
fn a_newer_feed_version_is_news_only_for_our_copy() {
    let temp = tempfile::tempdir().unwrap();
    let (data, real) = (temp.path().join("data"), temp.path().join("real"));
    let ours = install::resolve(&install::test_install(&root(&data), "app-12.76.0", true)).unwrap();
    let elsewhere = install::resolve(&install::test_install(&real, "app-12.76.0", true)).unwrap();
    let release = |label: &str| Release {
        label: label.to_owned(),
        url: String::new(),
        version: label.split('.').map(|part| part.parse().unwrap()).collect(),
        size: 1,
    };
    assert!(newer(&data, &ours, &release("12.76.1")) && newer(&data, &ours, &release("12.100.0")));
    assert!(!newer(&data, &ours, &release("12.76.0")) && !newer(&data, &ours, &release("12.9.0")));
    assert!(!newer(&data, &elsewhere, &release("13.0.0")), "a real install updates itself");
    assert!(is_ours(&data, &ours) && !is_ours(&data, &elsewhere));
}

/// Reaches WeMod's CDN and downloads the package's trainer files (about 66 MB of its 265 MB) into a temp folder,
/// checking each one's signature as the app does. Run by hand: `cargo test -p wand the_real_files -- --ignored --nocapture`.
#[test]
#[ignore = "downloads about 66 MB from WeMod's CDN"]
fn the_real_files_download_and_every_one_is_signed() {
    let temp = tempfile::tempdir().unwrap();
    let data = temp.path();
    let started = std::time::Instant::now();
    let latest = latest().unwrap();
    let mut last = (0, 0);
    let install = get(
        data,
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
    assert!(is_ours(data, &install) && newest(data).is_some_and(|found| found == install));
}

pub(super) fn walk(dir: &Path) -> Vec<PathBuf> {
    let mut all = Vec::new();
    for entry in fs::read_dir(dir).unwrap().flatten() {
        match entry.path().is_dir() {
            true => all.extend(walk(&entry.path())),
            false => all.push(entry.path()),
        }
    }
    all
}
