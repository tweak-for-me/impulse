//! The files `logo` makes: the executable's icon and its vector copy, the panel's favicon and its pulse's beat.

use crate::made_from;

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
    made_from("crates/logo", "brand_files", made.into_iter().map(|(path, bytes)| (path.into(), Some(bytes))).collect());
}
