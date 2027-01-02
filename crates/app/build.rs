fn main() {
    let version = [env!("CARGO_PKG_VERSION_MAJOR"), env!("CARGO_PKG_VERSION_MINOR"), env!("CARGO_PKG_VERSION_PATCH")];
    let macros = [format!("VERSION={},0", version.join(",")), format!("VERSION_TEXT=\"{}\"", env!("CARGO_PKG_VERSION"))];
    println!("cargo:rerun-if-changed=../plugins/quickjs/LICENSE");
    println!("cargo:rerun-if-changed=assets");
    embed_resource::compile("assets/impulse.rc", macros).manifest_required().unwrap();
}
