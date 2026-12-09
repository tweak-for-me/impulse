//! Where the service in the game writes a minidump when the game crashes or hangs: `<base>\dumps\crash`.

use std::{cmp::Reverse, fs, path::Path, time::SystemTime};

/// A dump can be hundreds of MB: only the newest few stay.
const KEEP: usize = 3;

/// Makes the folder for `base` and drops all but the newest dumps (blocking).
pub fn prepare(base: &Path) {
    let crash = base.join("dumps").join("crash");
    if let Err(e) = fs::create_dir_all(&crash) {
        log::warn!("crash dumps: cannot make {}: {e}", crash.display());
    }
    prune(&crash, KEEP);
}

fn prune(dir: &Path, keep: usize) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    let mut files: Vec<(SystemTime, _)> = entries
        .flatten()
        .filter_map(|entry| {
            let meta = entry.metadata().ok().filter(|meta| meta.is_file())?;
            Some((meta.modified().unwrap_or(SystemTime::UNIX_EPOCH), entry.path()))
        })
        .collect();
    files.sort_unstable_by_key(|(modified, _)| Reverse(*modified));
    for (_, path) in files.into_iter().skip(keep) {
        let _ = fs::remove_file(path);
    }
}

#[cfg(test)]
mod tests {
    use std::{
        fs::File,
        time::{Duration, SystemTime},
    };

    use super::*;

    #[test]
    fn only_the_newest_dumps_stay() {
        let base = std::env::temp_dir().join(format!("impulse-dumps-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        prepare(&base);
        let crash = base.join("dumps").join("crash");
        for age in 0..5 {
            let file = File::create(crash.join(format!("{age}.dmp"))).unwrap();
            file.set_modified(SystemTime::now() - Duration::from_secs(60 * age)).unwrap();
        }
        prepare(&base);
        let mut left: Vec<_> = fs::read_dir(&crash).unwrap().map(|entry| entry.unwrap().file_name()).collect();
        left.sort();
        assert_eq!(left, ["0.dmp", "1.dmp", "2.dmp"]);
        fs::remove_dir_all(base).unwrap();
    }
}
