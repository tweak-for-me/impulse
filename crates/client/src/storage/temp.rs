//! The app's files of one test.

use std::ops::Deref;

use tempfile::TempDir;

use super::Paths;

/// `Paths` over a temp folder, which goes when this does.
pub struct TempPaths {
    paths: Paths,
    _dir: TempDir,
}

pub fn temp_paths() -> TempPaths {
    let dir = tempfile::tempdir().unwrap();
    TempPaths { paths: Paths::new(dir.path()), _dir: dir }
}

impl Deref for TempPaths {
    type Target = Paths;

    fn deref(&self) -> &Paths {
        &self.paths
    }
}
