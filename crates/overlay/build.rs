//! The bodies' shader, for every graphics API at once.

fn main() -> Result<(), String> {
    overlay_shader::build_with("src/models/body.wgsl", &["src/models/solid.wgsl", "src/models/builtin.wgsl"])
}
