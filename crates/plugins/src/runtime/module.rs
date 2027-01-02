//! A guest's module, compiled and held to the ABI before anything of it runs.

use std::sync::{Arc, Weak};

use anyhow::{Context, Result, ensure};
use parking_lot::Mutex;
use wasmi::{
    CompilationMode, Config, Engine, ExternType, Linker, Module,
    ValType::{I32, I64},
};

use super::{
    host::{self, Host, IMPORTS, MODULE, Signature},
    line,
};

const EXPORTS: [Signature; 3] = [("impulse_api", &[], &[I32]), ("impulse_alloc", &[I32], &[I32]), ("impulse_call", &[I32, I32], &[I64])];

/// Runs the scripts of the plugins that bring no module.
pub static QUICKJS: Shared = Shared::new(include_bytes!("../../quickjs/engine.wasm"));

pub struct Code {
    pub module: Module,
    pub linker: Linker<Host>,
}

impl Code {
    pub fn new(wasm: &[u8]) -> Result<Self> {
        let mut config = Config::default();
        // Eager: compiled on first use, a function would cost its first caller fuel and could stop it halfway.
        config.compilation_mode(CompilationMode::Eager).consume_fuel(true).allow_start_fn(false);
        let module = Module::new(&Engine::new(&config), wasm).context("not a module")?;
        for import in module.imports() {
            let given = import.module() == MODULE && IMPORTS.iter().any(|wanted| wanted.0 == import.name() && fits(import.ty(), wanted));
            ensure!(given, "imports {}.{}, not one of the host's", line(import.module().as_bytes()), line(import.name().as_bytes()));
        }
        for wanted in &EXPORTS {
            let found = module.get_export(wanted.0).is_some_and(|ty| fits(&ty, wanted));
            ensure!(found, "the module does not export the function {} the host calls", wanted.0);
        }
        ensure!(matches!(module.get_export("memory"), Some(ExternType::Memory(_))), "the module does not export its memory");
        let linker = host::linker(module.engine())?;
        Ok(Self { module, linker })
    }
}

fn fits(ty: &ExternType, (_, params, results): &Signature) -> bool {
    matches!(ty, ExternType::Func(ty) if ty.params() == *params && ty.results() == *results)
}

/// A module of the app's own: compiled when first needed, shared by those who hold it, freed with the last of them.
pub struct Shared {
    wasm: &'static [u8],
    code: Mutex<Weak<Code>>,
}

impl Shared {
    pub const fn new(wasm: &'static [u8]) -> Self {
        Self { wasm, code: Mutex::new(Weak::new()) }
    }

    pub fn get(&self) -> Result<Arc<Code>> {
        let mut kept = self.code.lock();
        if let Some(code) = kept.upgrade() {
            return Ok(code);
        }
        let code = Arc::new(Code::new(self.wasm).context("the script engine")?);
        *kept = Arc::downgrade(&code);
        Ok(code)
    }
}
