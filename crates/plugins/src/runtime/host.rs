//! The host's side of one call: its limits, and the imports a guest reaches the app through.

use std::time::{Duration, Instant};

use model::{
    SourceId,
    extensions::{Level, Told},
};
use sdk::wire::{self, ErrorKind, Reply};
use wasmi::{
    Caller, Engine, Linker, Memory, StoreLimits, StoreLimitsBuilder,
    ValType::{self, I32, I64},
    errors::LinkerError,
};

use super::{
    Deadline, Service, Stop,
    budget::{Limits, Reach},
    line,
};

const MEMORY: usize = 64 << 20;
// Far past a Rust guest's indirect calls; each element is host memory.
const TABLE: usize = 1 << 16;
const REQUESTS: usize = 64;
const REQUEST: usize = 1 << 20;
const LOG_LINES: usize = 32;

/// A function's name, parameters and results.
pub type Signature = (&'static str, &'static [ValType], &'static [ValType]);

pub const MODULE: &str = "impulse";
/// All a guest may import, as `linker` defines it.
pub const IMPORTS: [Signature; 3] = [("host", &[I32, I32], &[I64]), ("take", &[I32], &[]), ("log", &[I32, I32], &[])];

pub fn linker(engine: &Engine) -> Result<Linker<Host>, LinkerError> {
    let mut linker = Linker::new(engine);
    linker.func_wrap(MODULE, "host", host)?;
    linker.func_wrap(MODULE, "take", take)?;
    linker.func_wrap(MODULE, "log", log)?;
    Ok(linker)
}

pub struct Host {
    pub growth: StoreLimits,
    pub limits: Limits,
    /// The call's fuel that is not in the store yet.
    pub reserve: u64,
    /// Set once the guest has said which wire it speaks: imports work only then.
    pub memory: Option<Memory>,
    source: SourceId,
    service: Service,
    deadline: Deadline,
    started: Instant,
    /// Spent in the service, not by the guest.
    waited: Duration,
    pending: Option<Vec<u8>>,
    requests: usize,
    logged: usize,
}

impl Host {
    pub fn new(source: SourceId, limits: Limits, deadline: impl Into<Deadline>, service: Service) -> Self {
        let growth = StoreLimitsBuilder::new()
            .memory_size(MEMORY)
            .memories(1)
            .table_elements(TABLE)
            .tables(1)
            .instances(1)
            .trap_on_grow_failure(true)
            .build();
        Self {
            growth,
            reserve: limits.fuel,
            limits,
            memory: None,
            source,
            service,
            deadline: deadline.into(),
            started: Instant::now(),
            waited: Duration::ZERO,
            pending: None,
            requests: 0,
            logged: 0,
        }
    }

    /// The time left. Past the deadline the call stops, by the guest's fault once it had its share of time.
    pub fn left(&self) -> Result<Duration, Stop> {
        if self.deadline.cancelled() {
            return Err(Stop::Late);
        }
        let left = self.deadline.at.saturating_duration_since(Instant::now());
        if !left.is_zero() {
            return Ok(left);
        }
        let own = self.started.elapsed().saturating_sub(self.waited);
        Err(if own < self.limits.share { Stop::Late } else { Stop::Spent(format!("still running after {} ms", own.as_millis())) })
    }

    /// Leaves the answer pending; its length, negative for an error.
    fn ask(&mut self, request: &[u8]) -> Result<i64, Stop> {
        let left = self.left()?;
        if self.requests == REQUESTS {
            return Err(Stop::Fault(format!("more than {REQUESTS} requests in a call")));
        }
        self.requests += 1;
        let (pending, length) = match self.serve(request, left) {
            Ok(body) => {
                let length = body.len() as i64;
                (body, length)
            }
            Err(error) => {
                let reply = serde_json::to_vec(&Reply::<()>::Error(error)).map_err(|e| Stop::Fault(e.to_string()))?;
                let length = -(reply.len() as i64);
                (reply, length)
            }
        };
        self.pending = Some(pending);
        Ok(length)
    }

    fn serve(&mut self, request: &[u8], left: Duration) -> Result<Vec<u8>, wire::Error> {
        if self.limits.reach == Reach::Nothing {
            return Err(wire::Error::new(ErrorKind::Unsupported, "this call only computes"));
        }
        if request.len() > REQUEST {
            return Err(wire::Error::new(ErrorKind::Refused, format!("a request of {} bytes, past {REQUEST}", request.len())));
        }
        let asked = Instant::now();
        let answer = (self.service)(request, left);
        self.waited += asked.elapsed();
        let most = self.limits.answer;
        match answer {
            Ok(body) if body.len() > most => Err(wire::Error::new(ErrorKind::Refused, format!("a body past {most} bytes"))),
            answer => answer,
        }
    }
}

fn fault(what: &str) -> wasmi::Error {
    wasmi::Error::host(Stop::Fault(what.into()))
}

/// The guest's memory and the host's state; a trap before the guest stated its wire.
fn parts<'a>(caller: &'a mut Caller<'_, Host>) -> Result<(&'a mut [u8], &'a mut Host), wasmi::Error> {
    let memory = caller.data().memory.ok_or_else(|| fault("an import called before impulse_api"))?;
    Ok(memory.data_and_store_mut(caller))
}

fn slice(memory: &mut [u8], at: u32, len: usize) -> Result<&mut [u8], wasmi::Error> {
    let at = at as usize;
    memory.get_mut(at..at + len).ok_or_else(|| fault("a pointer out of the guest's memory"))
}

fn host(mut caller: Caller<'_, Host>, at: u32, len: u32) -> Result<i64, wasmi::Error> {
    let (memory, host) = parts(&mut caller)?;
    host.ask(slice(memory, at, len as usize)?).map_err(wasmi::Error::host)
}

fn take(mut caller: Caller<'_, Host>, at: u32) -> Result<(), wasmi::Error> {
    let (memory, host) = parts(&mut caller)?;
    let pending = host.pending.take().ok_or_else(|| fault("take with nothing pending"))?;
    slice(memory, at, pending.len())?.copy_from_slice(&pending);
    Ok(())
}

/// The level an author gives a line: `warn: ` or `error: ` before its words.
fn level(line: &str) -> (Level, &str) {
    let marked = [("warn: ", Level::Warn), ("error: ", Level::Error)].into_iter();
    marked.filter_map(|(mark, level)| Some((level, line.strip_prefix(mark)?))).next().unwrap_or((Level::Info, line))
}

fn log(mut caller: Caller<'_, Host>, at: u32, len: u32) -> Result<(), wasmi::Error> {
    let (memory, host) = parts(&mut caller)?;
    let text = slice(memory, at, len as usize)?;
    if host.logged < LOG_LINES {
        host.logged += 1;
        let text = line(text);
        log::debug!("{}: {text}", host.source.as_str());
        let (level, text) = level(&text);
        host.deadline.tell(Told::Said(level, text.to_owned()));
    }
    Ok(())
}
