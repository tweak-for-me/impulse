use std::{collections::HashSet, io::Cursor, sync::Arc};

use anyhow::{Context, Result, anyhow, ensure};
use image::{ImageFormat, ImageReader, Limits};
use model::{
    Refusal, Wrong,
    extensions::Active,
    looks::{At, Code, Look, LookSource, NUMBERS, Number, Shaders},
    styles::{Art, Style},
};
use sdk::manifest::{FieldKind, Manifest};

use crate::{
    Bundle,
    assets::{self, Assets},
    manifest::PICTURES,
    mistakes, refused,
    settings::Values,
};

pub fn picture(name: &str) -> Result<()> {
    assets::check(name)?;
    ensure!(name.rsplit_once('.').is_some_and(|(_, kind)| PICTURES.contains(&kind.to_ascii_lowercase().as_str())), "expected a picture");
    Ok(())
}

pub const LAYERS: usize = 8;

/// The listing has these too, but no package files or settings yet.
pub fn validate(look: &mut Look) -> Result<()> {
    ensure!(!look.patch.is_empty() || look.background.is_some() || !look.layers.is_empty(), "empty theme");
    let patch = serde_json::to_string(&look.patch)?;
    ensure!(look.patch.len() <= 64 && patch.len() <= 16 << 10, "oversized theme");
    ensure!(!patch.contains(model::unseen), "the patch has a character that cannot be seen");
    ensure!(look.layers.len() <= LAYERS, "a look takes at most {LAYERS} layers");
    // `media` is a path on this PC, which a plugin never names; the version is the app's to write.
    ensure!(["media", "version"].iter().all(|key| !look.patch.contains_key(*key)), "a theme key that is not a plugin's to set");
    if let Some(name) = &look.background {
        picture(name)?;
        ensure!(!name.to_ascii_lowercase().ends_with(".svg"), "a background takes PNG, WebP or JPEG");
        let stage = look.patch.entry("stage").or_insert_with(|| "image".into());
        ensure!(stage == "image", "background needs the image stage");
    }
    for layer in &look.layers {
        shader(&layer.shader, &layer.numbers)?;
        let max = if matches!(layer.at, At::Behind | At::Over) { 1024 } else { 64 };
        ensure!((1..=max).contains(&layer.count), "{} count must be 1 to {max}", layer.at.name());
    }
    Ok(())
}

fn shader(name: &str, numbers: &[Number]) -> Result<()> {
    assets::check(name)?;
    ensure!(name.ends_with(".wgsl"), "{name} must be a .wgsl text");
    ensure!(numbers.len() <= NUMBERS, "a shader takes at most {NUMBERS} numbers");
    for number in numbers {
        match number {
            Number::Constant(n) => ensure!(n.is_finite(), "a shader number is too large"),
            Number::Setting(id) => ensure!(crate::manifest::plain(id, 64), "invalid shader setting id"),
        }
    }
    Ok(())
}

pub fn style(style: &Style, manifest: &Manifest) -> Result<()> {
    style.validate()?;
    if let Some(body) = &style.body {
        shader(&body.shader, &body.numbers)?;
        settings(&body.numbers, manifest)?;
    }
    for file in style.marks.files().into_iter().flatten() {
        assets::check(file)?;
        ensure!(file.ends_with(".svg"), "{file} must be a .svg mark");
    }
    Ok(())
}

pub fn settings<'a>(numbers: impl IntoIterator<Item = &'a Number>, manifest: &Manifest) -> Result<()> {
    for number in numbers {
        if let Number::Setting(id) = number {
            let field = manifest.settings.iter().find(|f| f.id == *id);
            let valid = field.is_some_and(|field| match field.kind {
                FieldKind::Number { min, max, .. } => (min as f32).is_finite() && (max as f32).is_finite(),
                FieldKind::Switch => true,
                _ => false,
            });
            ensure!(valid, "{id} must name a number or switch setting of this plugin");
        }
    }
    Ok(())
}

fn background(bytes: &[u8]) -> Result<()> {
    let reader = ImageReader::new(Cursor::new(bytes)).with_guessed_format()?;
    ensure!(matches!(reader.format(), Some(ImageFormat::WebP | ImageFormat::Png | ImageFormat::Jpeg)), "expected PNG, WebP or JPEG");
    let mut limits = Limits::default();
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    limits.max_alloc = Some(128 << 20);
    let mut reader = reader;
    reader.limits(limits);
    reader.decode()?;
    Ok(())
}

/// The exact bytes of this inspection, even for a draft being edited during compilation.
pub fn inspect(bundle: &Bundle, compiler: Option<&dyn Shaders>) -> Result<(), Refusal> {
    let mut checked = HashSet::new();
    let mut images = HashSet::new();
    for look in &bundle.contributions.looks {
        if let Some(name) = &look.picture {
            bundle.asset(name)?;
        }
        if let Some(name) = &look.background
            && images.insert(name)
        {
            background(bundle.asset(name)?).map_err(|why| refused(anyhow!("{name}: {why}")))?;
        }
    }
    let layers = bundle.contributions.looks.iter().flat_map(|l| &l.layers).map(|l| l.program()).map(|(name, placed)| (name, Some(placed)));
    let bodies = bundle.contributions.styles.iter().filter_map(|s| s.body.as_ref()).map(|b| (b.shader.as_str(), None));
    for (name, layer) in layers.chain(bodies) {
        if !checked.insert((name, layer)) {
            continue;
        }
        if checked.len() > 24 {
            return Err(refused(anyhow!("more than 24 different shader programs in one package")).into());
        }
        inspect_text(bundle, name, |text| {
            let compiler = compiler.ok_or("line 1: no shader compiler")?;
            match layer {
                Some(placed) => compiler.compile(text, placed).map(drop),
                None => compiler.body(text).map(drop),
            }
        })?;
    }
    let mut marks = HashSet::new();
    for name in bundle.contributions.styles.iter().flat_map(|s| s.marks.files()).flatten() {
        if marks.insert(name) {
            inspect_text(bundle, name, |text| crate::marks::read(text).map(drop))?;
        }
    }
    Ok(())
}

fn inspect_text(bundle: &Bundle, name: &str, check: impl FnOnce(&str) -> Result<(), String>) -> Result<(), Refusal> {
    let bytes = bundle.asset(name);
    let (text, result) = match &bytes {
        Err(_) => ("", Err("missing file".into())),
        Ok(bytes) => match std::str::from_utf8(bytes) {
            Ok(text) => (text, check(text)),
            Err(error) => {
                let sound = std::str::from_utf8(&bytes[..error.valid_up_to()]).unwrap_or_default();
                (sound, Err(format!("line {}: expected UTF-8 text", 1 + sound.matches('\n').count())))
            }
        },
    };
    result.map_err(|why| {
        let (line, message) = why.strip_prefix("line ").and_then(|s| s.split_once(": ")).unwrap_or(("1", &why));
        let line = line.parse::<u32>().unwrap_or(1).max(1);
        let what = Wrong::Said(model::clean(message));
        let mistake = mistakes::placed(name, text, what, line as usize, 1);
        let error = refused(anyhow!("{name}: line {line}: {message}"));
        Refusal { failure: Box::new(error.into()), mistakes: vec![mistake] }
    })
}

struct Source {
    assets: Assets,
    compiler: Option<Arc<dyn Shaders>>,
}

impl LookSource for Source {
    fn image(&self, name: &str) -> Result<Vec<u8>> {
        self.assets.read(name)
    }

    fn art(&self, style: &Style) -> Result<Art> {
        let mut art = Art::default();
        for (mark, file) in art.marks.iter_mut().zip(style.marks.files()) {
            if let Some(file) = file {
                *mark = Some(crate::marks::read(std::str::from_utf8(&self.assets.read(file)?)?).map_err(anyhow::Error::msg)?);
            }
        }
        if let Some(body) = &style.body {
            let compiler = self.compiler.as_ref().context("no body compiler")?;
            let bytes = self.assets.read(&body.shader)?;
            let code = compiler.body(std::str::from_utf8(&bytes)?).map_err(anyhow::Error::msg)?;
            art.body = Some((code, body.uniforms()));
        }
        Ok(art)
    }

    fn code(&self, name: &str, placed: bool) -> Result<Code> {
        let bytes = self.assets.read(name)?;
        let compiler = self.compiler.as_ref().context("no layer compiler")?;
        compiler.compile(std::str::from_utf8(&bytes)?, placed).map_err(anyhow::Error::msg)
    }
}

/// Settings and files are of the same generation. This does not read an asset or open the compiler.
pub fn bind(active: &mut Active, bundle: &Bundle, stored: &Values, assets: Assets, compiler: Option<Arc<dyn Shaders>>) {
    active.looks.clone_from(&bundle.contributions.looks);
    active.styles.clone_from(&bundle.contributions.styles);
    if !active.styles.iter().any(Style::has_art) && !active.looks.iter().any(|look| look.background.is_some() || !look.layers.is_empty()) {
        return;
    }
    let values = crate::settings::resolve(&bundle.manifest.settings, stored);
    let layers = active.looks.iter_mut().flat_map(|look| &mut look.layers).flat_map(|layer| &mut layer.numbers);
    let bodies = active.styles.iter_mut().filter_map(|s| s.body.as_mut()).flat_map(|b| &mut b.numbers);
    for number in layers.chain(bodies) {
        if let Number::Setting(id) = number {
            let value = &values[id.as_str()];
            *number = Number::Constant(value.as_f64().map_or_else(|| f32::from(value == true), |n| n as f32));
        }
    }
    active.look_source = Some(Arc::new(Source { assets, compiler }));
}
