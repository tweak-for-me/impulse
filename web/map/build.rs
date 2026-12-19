use i18n::{Catalog, Key, Language};

fn main() {
    println!("cargo:rerun-if-changed=../../locales/en.ftl");
    let catalog = Catalog::new(Language::english(), false, [""], &[], std::iter::empty::<(&str, &[(String, String)])>());
    for Key(id) in [Key("close"), Key("map-found"), Key("map-mark-found"), Key("map-route-track"), Key("map-route-stop-tracking")] {
        let text = catalog.text("", id, &[]);
        assert_ne!(text, id);
        println!("cargo:rustc-env={id}={text}");
    }
}
