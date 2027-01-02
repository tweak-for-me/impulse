use std::{collections::HashMap, sync::Arc};

use anyhow::{Context, Result, ensure};
use model::{
    extensions::{Active, Lifetime},
    looks::{At, Code, Look, LookSource, packed},
};

/// Only the assets of the selected look, pinned to the active installation that supplied it.
#[derive(Clone)]
pub struct Selected {
    digest: String,
    life: Arc<Lifetime>,
    source: Arc<dyn LookSource>,
    look: Look,
}

pub struct Layer {
    pub at: At,
    pub count: u32,
    pub numbers: [f32; 16],
    pub code: Code,
}

impl Selected {
    pub fn find(active: &[Arc<Active>], id: &str) -> Option<Self> {
        active.iter().filter(|plugin| plugin.life.live()).find_map(|plugin| {
            let look = plugin.looks.iter().find(|look| look.id == id && (look.background.is_some() || !look.layers.is_empty()))?;
            Some(Self { digest: plugin.digest.clone(), life: plugin.life.clone(), source: plugin.look_source.clone()?, look: look.clone() })
        })
    }

    /// A value edit starts a new generation of the same files, so it can reuse the programs immediately.
    pub fn same_files(&self, other: &Self) -> bool {
        self.digest == other.digest && self.look.id == other.look.id
    }

    pub fn live(&self) -> bool {
        self.life.live()
    }

    pub fn current(&self, other: &Self) -> bool {
        self.live() && self.life.generation == other.life.generation && self.look.id == other.look.id
    }

    pub fn has_background(&self) -> bool {
        self.look.background.is_some()
    }

    pub fn background(&self) -> Result<Vec<u8>> {
        self.source.image(self.look.background.as_deref().context("no background")?)
    }

    /// Blocking. Return the complete stack or nothing. Repeated faces can share a program.
    pub fn prepare(&self) -> Result<Vec<Code>> {
        let mut loaded = HashMap::<_, Code>::new();
        self.look
            .layers
            .iter()
            .map(|layer| {
                ensure!(self.life.live(), "the look is no longer active");
                let key = layer.program();
                if let Some(code) = loaded.get(&key) {
                    return Ok(code.clone());
                }
                let code = self.source.code(key.0, key.1).with_context(|| layer.shader.clone())?;
                loaded.insert(key, code.clone());
                Ok(code)
            })
            .collect()
    }

    pub fn layers(&self, programs: &[Code]) -> impl Iterator<Item = Layer> {
        let drawn = self.look.layers.iter().zip(programs);
        drawn.map(|(layer, code)| Layer { at: layer.at, count: layer.count, numbers: packed(&layer.numbers), code: code.clone() })
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU32, Ordering};

    use model::SourceId;
    use serde_json::json;

    use super::*;

    #[derive(Default)]
    struct Source(AtomicU32);

    impl LookSource for Source {
        fn image(&self, _: &str) -> Result<Vec<u8>> {
            panic!("no background")
        }

        fn code(&self, _: &str, _: bool) -> Result<Code> {
            self.0.fetch_add(1, Ordering::Relaxed);
            Ok(Code { vertex: Arc::from([0]), pixel: Arc::from([1]) })
        }
    }

    #[test]
    fn settings_reuse_a_shared_program_but_not_the_old_generations_reply() {
        let source = Arc::new(Source::default());
        let version = |speed| {
            let mut active = Active::new(SourceId::plugin("night").unwrap(), Arc::default());
            active.look_source = Some(source.clone());
            active.looks.push(
                serde_json::from_value(json!({
                    "id":"night", "title":"Night", "layers":[
                        {"at":"panel","shader":"a.wgsl","numbers":[speed]},
                        {"at":"dialog","shader":"a.wgsl"}
                    ]
                }))
                .unwrap(),
            );
            Arc::new(active)
        };
        let old = Selected::find(&[version(1)], "night").unwrap();
        let code = old.prepare().unwrap();
        assert_eq!(source.0.load(Ordering::Relaxed), 1);
        let active = [version(2)];
        let new = Selected::find(&active, "night").unwrap();
        assert!(old.same_files(&new) && !new.current(&old));
        assert_eq!(new.layers(&code).next().unwrap().numbers[0], 2.);
        active[0].life.stop();
        assert!(Selected::find(&active, "night").is_none());
        assert!(!new.current(&new) && new.prepare().is_err());
    }
}
