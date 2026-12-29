# standin.py <checkout>: the build script takes compiled shaders from OVERLAY_SHADERS, as a cross build has no fxc. For a copy that is never pushed.
import re, sys
at = sys.argv[1] + '/crates/dll/'
toml = open(at + 'Cargo.toml').read()
toml = toml.replace('windows = { workspace = true, features = ["Win32_Graphics_Direct3D", "Win32_Graphics_Direct3D_Fxc"] }\n', '')
open(at + 'Cargo.toml', 'w').write(toml)
build = open(at + 'build.rs').read()
build = re.sub(r'use windows::\{.*?\};\n', '', build, flags=re.S)
head, _ = build.split('fn direct3d(out: &Path) {')
head += '''fn direct3d(out: &Path) {
    let from = env::var("OVERLAY_SHADERS").expect("OVERLAY_SHADERS");
    println!("cargo:rerun-if-env-changed=OVERLAY_SHADERS");
    for entry in fs::read_dir(from).expect("shaders") {
        let entry = entry.expect("entry");
        fs::copy(entry.path(), out.join(entry.file_name())).expect("copy");
    }
}
'''
open(at + 'build.rs', 'w').write(head)
