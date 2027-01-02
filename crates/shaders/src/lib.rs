mod worker;

use std::{path::PathBuf, time::Instant};

use model::looks::{BodyCode, Code, Shaders};
use overlay_shader::safe;
use parking_lot::Mutex;
use sha2::{Digest, Sha256};

pub use worker::serve;

const PRELUDE: &str = include_str!("layer.wgsl");
const VERSION: &[u8] = b"layer-2/naga-31.0.1/fxc47-sm5-strict-flow";
const MAX_CODE: usize = 1 << 20;

/// One compiler process at a time, including during concurrent package inspections.
pub struct Compiler {
    directory: PathBuf,
    busy: Mutex<()>,
    body: &'static str,
}

impl Compiler {
    pub fn new(cache: PathBuf, body: &'static str) -> Self {
        Self { directory: cache.join("shaders"), busy: Mutex::new(()), body }
    }

    fn cached<T>(
        &self,
        text: &str,
        mode: u8,
        build: impl FnOnce() -> Result<Vec<u8>, String>,
        unpack: impl Fn([u8; 32], &[u8]) -> Option<T>,
    ) -> Result<T, String> {
        safe::check_size(text)?;
        let mut hash = Sha256::new().chain_update(VERSION);
        if mode == BODY {
            hash.update(b"marks-1");
            hash.update(overlay_shader::OUTPUT);
            hash.update(overlay_shader::MARKS);
            hash.update(self.body);
        } else {
            hash.update(PRELUDE);
        }
        let key = hash.chain_update([mode]).chain_update(text).finalize();
        let file = self.directory.join(format!("{key:x}"));
        let _guard = self.busy.lock();
        if let Ok(bytes) = disk::bounded_file(&file, (MAX_CODE + 4096) as u64)
            && let Some(clear) = disk::unprotect(&bytes)
            && let Some(code) = clear.strip_prefix(key.as_slice()).and_then(|v| unpack(key.into(), v))
        {
            return Ok(code);
        }
        let start = Instant::now();
        let bytes = build()?;
        let code = unpack(key.into(), &bytes).ok_or("line 1: the compiler returned no usable shader")?;
        log::debug!("compiled a shader: {} bytes in {:?}", bytes.len(), start.elapsed());
        if let Some(sealed) = disk::protect(&[key.as_slice(), &bytes].concat())
            && let Err(e) = disk::replace(&file, &sealed)
        {
            log::warn!("shader not cached: {e}");
        }
        Ok(code)
    }
}

impl Shaders for Compiler {
    fn compile(&self, text: &str, placed: bool) -> Result<Code, String> {
        self.layer(text, placed, || worker::run(text, u8::from(placed)).map_err(|error| error.to_string()))
    }

    fn body(&self, text: &str) -> Result<BodyCode, String> {
        self.cached(
            text,
            BODY,
            || worker::run(text, BODY).map_err(|error| error.to_string()),
            |key, bytes| {
                (bytes.len() <= MAX_CODE && bytes.len() > 20 && bytes[20..].starts_with(b"DXBC"))
                    .then(|| BodyCode { key, bytes: bytes.into() })
            },
        )
    }
}

const BODY: u8 = 2;

impl Compiler {
    fn layer(&self, text: &str, placed: bool, build: impl FnOnce() -> Result<Vec<u8>, String>) -> Result<Code, String> {
        self.cached(text, u8::from(placed), build, |_, bytes| unpack(bytes))
    }
}

fn unpack(bytes: &[u8]) -> Option<Code> {
    let (length, rest) = bytes.split_first_chunk::<4>()?;
    let (vertex, pixel) = rest.split_at_checked(u32::from_le_bytes(*length) as usize)?;
    (bytes.len() <= MAX_CODE && vertex.starts_with(b"DXBC") && pixel.starts_with(b"DXBC"))
        .then(|| Code { vertex: vertex.into(), pixel: pixel.into() })
}

fn compile(text: &str, placed: bool) -> Result<Vec<u8>, String> {
    let host = PRELUDE.replace("BOX", if placed { "place(i)" } else { "vec4f(0., 0., layer.size)" });
    let source = safe::translate(text, &host)?;
    let compile = |name, stage, function: &str| {
        safe::dxbc(&source, name, stage).map_err(|e| {
            let line = 1 + text.lines().position(|row| row.contains(function)).unwrap_or_default();
            let why = e.lines().find(|line| line.contains("error")).unwrap_or(&e);
            let why = why.split_once(": error ").map_or(why, |(_, why)| why);
            format!("line {line}: {why:.400}")
        })
    };
    let vertex = compile(c"vertex", c"vs_5_0", "fn place")?;
    let pixel = compile(c"pixel", c"ps_5_0", "fn paint")?;
    Ok([&(vertex.len() as u32).to_le_bytes()[..], &vertex, &pixel].concat())
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAINT: &str = "fn paint(at: vec2f, i: u32) -> vec4f { return vec4f(layer.accent.rgb, noise(at) * number(i)); }";

    #[test]
    fn the_driver_compiles_rolled_loops_and_nonfinite_outputs_with_a_bounded_cost() {
        let text = "fn place(i: u32) -> vec4f { return vec4f(0., 0., layer.size / number(i)); }
            fn paint(at: vec2f, i: u32) -> vec4f {
                var x = at.x;
                loop { for (var j = 0; j < 1000000; j++) { x += sin(x); } }
                return vec4f(x, x / number(0), sqrt(-at.y), 1.);
            }";
        for (source, placed) in [(PAINT, false), (text, true)] {
            let start = Instant::now();
            let bytes = compile(source, placed).unwrap();
            assert!(unpack(&bytes).is_some());
            log::info!("{} bytes in {:?}", bytes.len(), start.elapsed());
            assert!(start.elapsed() < worker::TIME);
        }
        assert!(compile(PAINT, true).is_err_and(|e| e.contains("place")));
    }

    #[test]
    fn the_guides_example_compiles() {
        let guide = include_str!("../../../plugins/SHADERS.md");
        let text = guide.split_once("```wgsl\n").unwrap().1.split_once("```").unwrap().0;
        assert!(compile(text, true).is_ok());
    }

    /// Every layer of the plugins in the folder `IMPULSE_PLUGINS`.
    #[test]
    #[ignore]
    fn the_layers_of_a_folder_compile() {
        let folder = PathBuf::from(std::env::var("IMPULSE_PLUGINS").expect("IMPULSE_PLUGINS names the folder"));
        let mut layers = 0;
        for plugin in folder.read_dir().unwrap().map(|entry| entry.unwrap().path()).filter(|path| path.join("manifest.json").exists()) {
            let manifest: serde_json::Value = serde_json::from_slice(&std::fs::read(plugin.join("manifest.json")).unwrap()).unwrap();
            for layer in manifest["looks"].as_array().into_iter().flatten().flat_map(|look| look["layers"].as_array().into_iter().flatten())
            {
                let name = layer["shader"].as_str().unwrap();
                let text = std::fs::read_to_string(plugin.join(name)).unwrap();
                compile(&text, layer["count"].as_u64().is_some_and(|count| count > 1)).unwrap_or_else(|e| panic!("{name}: {e}"));
                layers += 1;
            }
        }
        assert!(layers > 0);
    }

    #[test]
    fn the_sealed_cache_matches_source_and_placement_and_recovers_from_damage() {
        let temp = tempfile::tempdir().unwrap();
        let compiler = Compiler::new(temp.path().into(), "");
        let build = || compile(PAINT, false);
        let first = compiler.layer(PAINT, false, build).unwrap();
        let hit = compiler.layer(PAINT, false, || panic!("cache miss")).unwrap();
        assert_eq!(first.vertex, hit.vertex);
        for (source, placed) in [("other", false), (PAINT, true)] {
            assert!(compiler.layer(source, placed, || Err("miss".into())).is_err());
        }
        let file = compiler.directory.read_dir().unwrap().next().unwrap().unwrap().path();
        disk::replace(&file, b"not a shader").unwrap();
        assert_eq!(compiler.layer(PAINT, false, build).unwrap().pixel, first.pixel);
    }
}
