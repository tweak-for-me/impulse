//! One instance of a module: made for a call, fed its fuel in slices, gone after the reply.

use wasmi::{Instance, Store, TypedResumableCall, WasmParams, WasmResults};

use super::{Stop, host::Host, module::Code};

/// The deadline is checked between two slices of the fuel, for a guest that never asks the host: a few milliseconds.
const SLICES: u64 = 1_000;

/// The guest's reply to `input`, whose two parts it reads as one.
pub fn run(code: &Code, host: Host, input: [&[u8]; 2]) -> Result<Vec<u8>, Stop> {
    let mut store = Store::new(code.module.engine(), host);
    store.limiter(|host| &mut host.growth);
    refuel(&mut store, 0)?;
    let instance = code.linker.instantiate_and_start(&mut store, &code.module)?;
    let api: u32 = call(&mut store, &instance, "impulse_api", ())?;
    if api != sdk::API {
        return Err(Stop::Fault(format!("speaks wire v{api}, this app v{}", sdk::API)));
    }
    if input.iter().all(|part| part.is_empty()) {
        return Ok(Vec::new());
    }
    let memory = instance.get_memory(&store, "memory").ok_or_else(|| Stop::Fault("no memory".into()))?;
    store.data_mut().memory = Some(memory);
    let len = (input[0].len() + input[1].len()) as u32;
    let at: u32 = call(&mut store, &instance, "impulse_alloc", len)?;
    let mut to = at as usize;
    for part in input {
        memory.write(&mut store, to, part).map_err(|_| Stop::Fault("request out of the guest's memory".into()))?;
        to += part.len();
    }
    let packed: u64 = call(&mut store, &instance, "impulse_call", (at, len))?;
    store.data().left()?;
    let (at, len) = ((packed >> 32) as usize, (packed & 0xFFFF_FFFF) as usize);
    let most = store.data().limits.answer;
    if len > most {
        return Err(Stop::Fault(format!("a reply of {len} bytes, past {most}")));
    }
    let mut reply = vec![0; len];
    memory.read(&store, at, &mut reply).map_err(|_| Stop::Fault("reply out of the guest's memory".into()))?;
    Ok(reply)
}

fn call<P: WasmParams, R: WasmResults>(store: &mut Store<Host>, instance: &Instance, name: &str, params: P) -> Result<R, Stop> {
    let mut running = instance.get_typed_func::<P, R>(&*store, name)?.call_resumable(&mut *store, params)?;
    loop {
        running = match running {
            TypedResumableCall::Finished(result) => return Ok(result),
            TypedResumableCall::HostTrap(stopped) => return Err(stopped.host_error().into()),
            TypedResumableCall::OutOfFuel(paused) => {
                refuel(store, paused.required_fuel())?;
                paused.resume(&mut *store)?
            }
        };
    }
}

/// Moves the next slice from the reserve into the store, at least the `needed` fuel the guest stopped for.
fn refuel(store: &mut Store<Host>, needed: u64) -> Result<(), Stop> {
    store.data().left()?;
    let left = store.get_fuel()? + store.data().reserve;
    if needed > left {
        return Err(Stop::Spent(format!("it does not end: cut off after {} steps", store.data().limits.fuel)));
    }
    let slice = (store.data().limits.fuel / SLICES).max(needed).min(left);
    store.data_mut().reserve = left - slice;
    store.set_fuel(slice)?;
    Ok(())
}
