use i18n::{Catalog, Key, Language};

fn main() {
    println!("cargo:rerun-if-changed=../../locales/en.ftl");
    let catalog = Catalog::new(Language::english(), false, [""], &[], std::iter::empty::<(&str, &[(String, String)])>());
    for Key(id) in [
        Key("panel-map-title"),
        Key("overlay-dock-mods"),
        Key("panel-sheet-search"),
        Key("panel-control-press"),
        Key("panel-control-apply"),
        Key("panel-link-open"),
        Key("panel-link-lost"),
        Key("import-replace"),
    ] {
        let text = catalog.text("", id, &[]);
        assert_ne!(text, id);
        println!("cargo:rustc-env={id}={text}");
    }
}
