//! The files `logo` makes: the executable's icon and its vector copy, the panel's favicon and its pulse's beat.

use std::{env, fs};

use crate::root;

#[test]
fn the_brand_files_follow_logo() {
    let points: String = logo::BEAT.iter().map(|(x, y)| format!("    [{x}, {y}],\n")).collect();
    let beat = format!(
        "// Made by crates/checks from crates/logo: the brand's beat in its mark's 16 px box.\nexport const BEAT = [\n{points}] as const;\n"
    );
    let made = [
        ("crates/app/assets/logo.ico", logo::ico()),
        ("crates/app/assets/logo.svg", logo::svg().into_bytes()),
        ("web/panel/public/favicon.ico", logo::ico()),
        ("web/panel/src/app/ui/beat.ts", beat.into_bytes()),
    ];
    let stale: Vec<_> = made.iter().filter(|(path, bytes)| fs::read(root().join(path)).ok().as_ref() != Some(bytes)).collect();
    if env::var("IMPULSE_BLESS").is_ok_and(|bless| bless == "1") {
        for (path, bytes) in stale {
            let path = root().join(path);
            fs::create_dir_all(path.parent().unwrap()).and_then(|()| fs::write(&path, bytes)).unwrap();
        }
        return;
    }
    let paths: Vec<_> = stale.iter().map(|(path, _)| *path).collect();
    assert!(paths.is_empty(), "{paths:?} do not follow crates/logo: IMPULSE_BLESS=1 cargo test -p checks brand_files");
}
