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
fn a_start_clears_stale_staging_alone_and_a_version_goes_as_the_user_deletes_it() {
    let temp = tempfile::tempdir().unwrap();
    let data = temp.path();
    let ours = root(data);
    let older = install::test_install(&ours, "app-12.9.0", true);
    let newest = install::test_install(&ours, "app-12.100.0", true);
    let stale = ours.join(format!("{STAGING}1-0"));
    let live = ours.join(format!("{STAGING}{}-7", process::id()));
    fs::create_dir_all(stale.join("x")).unwrap();
    fs::create_dir_all(&live).unwrap();

    prune(data);
    assert!(!stale.exists() && live.exists());
    let roots = |data| kept(data).iter().map(|install| install.root().to_owned()).collect::<Vec<_>>();
    assert_eq!(roots(data), [newest.clone(), older.clone()]);

    let held = fs::File::open(&install::binaries(&kept(data)[1].trainerlib(), true)[0]).unwrap();
    assert_eq!(Failure::from(remove(data, "12.9.0").unwrap_err()).message, Some(text(FILES_IN_USE)));
    assert_eq!(kept(data).len(), 2, "nothing of it is gone");
    drop(held);
    remove(data, "12.9.0").unwrap();
    assert!(!older.exists() && roots(data) == [newest]);
    assert_eq!(Failure::from(remove(data, "12.9.0").unwrap_err()).kind, FailureKind::NotFound);
    assert_eq!(fs::read_dir(&ours).unwrap().count(), 2, "nothing is left beside it but the live staging");
    prune(&data.join("nothing"));
}

#[test]
fn what_lies_in_our_folder_is_ours_whether_it_is_there_or_not() {
    let temp = tempfile::tempdir().unwrap();
    let data = temp.path().join("data");
    assert!(holds(&data, &root(&data)) && holds(&data, &root(&data).join("app-1.0.0")));
    let real = install::test_install(&temp.path().join("Wand"), "app-12.76.0", true);
    install::test_install(&root(&data), "app-12.76.0", true);
    assert!(holds(&data, &root(&data)) && !holds(&data, &real));
}

/// Reaches WeMod's CDN and downloads the package's trainer files (about 66 MB of its 265 MB) into a temp folder,
/// checking each one's signature as the app does. Run by hand: `cargo test -p wand the_real_files -- --ignored --nocapture`.
#[test]
#[ignore = "downloads about 66 MB from WeMod's CDN"]
fn the_real_files_download_and_every_one_is_signed() {
    let temp = tempfile::tempdir().unwrap();
    let data = temp.path();
    let started = std::time::Instant::now();
    let latest = available().unwrap().remove(0);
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
    assert_eq!(files.len(), 23);
    assert!(install.trainerlib().is_dir() && install.game_launcher().is_file());
    assert_eq!(kept(data), [install]);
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
