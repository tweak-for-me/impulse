//! Cheat Engine, hidden, driven from here: started on a desktop of its own, it dials our listener on 127.0.0.1 with the
//! token it was given, then answers one JSON line per request (`rpc.lua`).

#[cfg(test)]
pub(crate) mod tests;

use std::{
    env, fs,
    net::Ipv4Addr,
    path::{Path, PathBuf},
    pin::pin,
    process,
    sync::atomic::{AtomicU32, Ordering},
    time::Duration,
};

use anyhow::{Context, Result, anyhow, bail};
use async_io::Timer;
use async_net::{TcpListener, TcpStream};
use futures::{
    AsyncBufReadExt, AsyncReadExt, AsyncWriteExt,
    future::{self, Either},
    io::BufReader,
    lock::Mutex,
};
use hidden::Hidden;
use serde::{
    Deserialize, Serialize,
    de::{DeserializeOwned, IgnoredAny},
};
use serde_json::json;

use crate::table;

const RPC: &str = include_str!("rpc.lua");
/// What `rpc.lua` answers: records kept from another are read again.
pub const ANSWERS: u32 = 3;
pub const EXE: &str = "cheatengine-x86_64.exe";
/// CE's start up to its call; a cold one from a slow disk takes seconds.
const DIAL: Duration = Duration::from_secs(30);
/// A hello's line, once a peer called: anyone on this PC may call.
const HELLO: Duration = Duration::from_secs(3);
const HELLO_BYTES: u64 = 256;
/// The longest request: a table's load, an Auto Assembler scan.
const PATIENCE: Duration = Duration::from_secs(60);

type Link = BufReader<TcpStream>;

pub struct Engine {
    /// One request at a time.
    link: Mutex<Slot>,
    ce: Hidden,
}

enum Slot {
    Open(Link, Phase),
    /// A send cut midway: CE holds part of a line.
    Broken,
    /// After the last request (`stop`), done.
    Ended,
}

#[derive(PartialEq)]
enum Phase {
    Ready,
    Sending,
    /// Its asker gave up (dropped, timed out): the answer is read before the next request goes.
    Owed,
}

/// A value to write: a float as a number, anything else as the text CE reads.
#[derive(Serialize)]
#[serde(untagged)]
pub(crate) enum Write<'a> {
    Number(f64),
    Text(&'a str),
}

#[derive(Deserialize)]
struct Written {
    #[serde(default)]
    unreached: bool,
}

/// A record of a loaded table, as CE reads it.
#[derive(Debug, Serialize, Deserialize)]
pub struct Record {
    pub id: i64,
    pub name: String,
    pub parent: Option<i64>,
    /// CE's `VarType`: `vtAutoAssembler`, `vtDword`, ...; a group header's is `vtByte`.
    pub kind: String,
    pub group: bool,
    /// A script, or a group CE switches with its records: what lies under it waits on its activation.
    pub hook: bool,
    /// CE switches its children on along with it (`moActivateChildrenAsWell`).
    pub switches: bool,
    /// Its children never show (`moAlwaysHideChildren`).
    pub hides: bool,
    /// An Auto Assembler script that runs Lua in CE: `{$lua}`, `{$luacode}`, `luacall`.
    pub lua: bool,
    pub hex: bool,
    pub signed: bool,
    #[serde(default)]
    pub choices: Vec<Choice>,
    #[serde(default)]
    pub hotkeys: Vec<Hotkey>,
}

/// A drop-down list's entry.
#[derive(Debug, Serialize, Deserialize)]
pub struct Choice {
    pub value: String,
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Hotkey {
    pub id: i64,
    /// `mrhToggleActivation`, `mrhSetValue`, `mrhIncreaseValue`, ...
    pub action: String,
    /// Virtual-key codes; none for an unbound one.
    #[serde(default)]
    pub keys: Vec<u32>,
    #[serde(default)]
    pub value: String,
    #[serde(default)]
    pub name: String,
}

#[derive(Deserialize)]
struct Loaded {
    #[serde(default)]
    records: Vec<Record>,
}

#[derive(Deserialize)]
struct Reply<T> {
    result: Option<T>,
    err: Option<String>,
}

impl Engine {
    /// Starts CE from `folder`, our copy of an install; its `autorun` gets our script first.
    pub async fn start(folder: &Path) -> Result<Self> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.context("listen for Cheat Engine")?;
        let port = listener.local_addr()?.port().to_string();
        let token = crate::random();
        let (folder, given) = (folder.to_owned(), token.clone());
        let ce = blocking::unblock(move || launch(&folder, &port, &given)).await?;
        let link = within(DIAL, called(&listener, &token)).await.context("Cheat Engine did not answer")?;
        Ok(Self { link: Mutex::new(Slot::Open(link, Phase::Ready)), ce })
    }

    pub fn pid(&self) -> u32 {
        self.ce.pid()
    }

    /// Loads a table without its own Lua (CE runs it as it loads it): its records, then CE's own hotkeys of it
    /// removed.
    pub async fn load(&self, table: &str) -> Result<Vec<Record>> {
        let table = table.to_owned();
        let staged = blocking::unblock(move || stage(&table)).await?;
        let loaded: Loaded = self.call(json!({ "op": "load", "path": staged.0 })).await?;
        Ok(loaded.records)
    }

    pub(crate) async fn open(&self, pid: u32) -> Result<()> {
        self.call::<IgnoredAny>(json!({ "op": "open", "pid": pid })).await.map(drop)
    }

    /// Waited for; a script's failure says why.
    pub(crate) async fn switch(&self, record: i64, on: bool) -> Result<()> {
        self.call::<IgnoredAny>(json!({ "op": "active", "id": record, "on": on })).await.map(drop)
    }

    /// `false`: CE cannot reach the value yet, as a hook's before the game ran the hooked code.
    pub(crate) async fn write(&self, record: i64, value: Write<'_>) -> Result<bool> {
        let written: Written = self.call(json!({ "op": "value", "id": record, "value": value })).await?;
        Ok(!written.unreached)
    }

    /// As `write`: one of the record's hotkeys, run as its key would.
    pub(crate) async fn hotkey(&self, record: i64, hotkey: i64) -> Result<bool> {
        let written: Written = self.call(json!({ "op": "hotkey", "id": record, "hotkey": hotkey })).await?;
        Ok(!written.unreached)
    }

    /// The last request: every record off, children first. Once done, `Ok` at once; refused, it may be asked again.
    pub(crate) async fn stop(&self) -> Result<()> {
        self.ask::<IgnoredAny>(&json!({ "op": "stop" }), true).await.map(drop)
    }

    async fn call<T: DeserializeOwned>(&self, request: serde_json::Value) -> Result<T> {
        self.ask(&request, false).await?.context("Cheat Engine was let go")
    }

    /// `None` once ended; `last` ends it once done.
    async fn ask<T: DeserializeOwned>(&self, request: &serde_json::Value, last: bool) -> Result<Option<T>> {
        let mut line = serde_json::to_vec(request)?;
        line.push(b'\n');
        let mut slot = self.link.lock().await;
        let Slot::Open(link, phase) = &mut *slot else {
            return match *slot {
                Slot::Ended => Ok(None),
                _ => bail!("the link to Cheat Engine broke"),
            };
        };
        if *phase == Phase::Sending {
            *slot = Slot::Broken;
            bail!("the link to Cheat Engine broke");
        }
        if *phase == Phase::Owed {
            within(PATIENCE, hear(link)).await.context("Cheat Engine is still on the last request")?;
        }
        *phase = Phase::Sending;
        link.get_mut().write_all(&line).await.context("ask Cheat Engine")?;
        *phase = Phase::Owed;
        let answer = within(PATIENCE, hear(link)).await?;
        *phase = Phase::Ready;
        let read = read(&answer);
        if last && read.is_ok() {
            *slot = Slot::Ended;
        }
        read.map(Some)
    }
}

fn read<T: DeserializeOwned>(answer: &str) -> Result<T> {
    let reply: Reply<T> = serde_json::from_str(answer).context("read Cheat Engine's answer")?;
    match (reply.result, reply.err) {
        (_, Some(err)) => Err(anyhow!("Cheat Engine: {err}")),
        (Some(result), None) => Ok(result),
        (None, None) => bail!("Cheat Engine answered nothing"),
    }
}

/// The table stripped, in a closed file of its own: CE will not open one another handle may still write.
fn stage(table: &str) -> Result<Temporary> {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let name = format!("impulse-table-{}-{}.CT", process::id(), NEXT.fetch_add(1, Ordering::Relaxed));
    let path = env::temp_dir().join(name);
    disk::replace(&path, table::for_ce(table)?.as_bytes())?;
    Ok(Temporary(path))
}

/// Removed once dropped: the load done or abandoned.
struct Temporary(PathBuf);

impl Drop for Temporary {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

fn launch(folder: &Path, port: &str, token: &str) -> Result<Hidden> {
    // Rewritten only when changed: a CE starting beside reads it.
    let script = folder.join("autorun").join("impulse.lua");
    if fs::read(&script).ok().as_deref() != Some(RPC.as_bytes()) {
        disk::replace(&script, RPC.as_bytes())?;
    }
    Hidden::start(&folder.join(EXE), &[("IMPULSE_CE_PORT", port), ("IMPULSE_CE_TOKEN", token)])
}

/// The first caller that says `token`; others are dropped.
async fn called(listener: &TcpListener, token: &str) -> Result<Link> {
    loop {
        let (stream, _) = listener.accept().await?;
        let mut link = BufReader::new(stream);
        let mut hello = String::new();
        let heard = within(HELLO, async { Ok((&mut link).take(HELLO_BYTES).read_line(&mut hello).await?) }).await;
        if heard.is_ok() && serde_json::from_str::<serde_json::Value>(&hello).is_ok_and(|hello| hello["hello"] == token) {
            return Ok(link);
        }
    }
}

/// A line, the rest of one when an earlier read gave up midway.
async fn hear(link: &mut Link) -> Result<String> {
    let mut answer = String::new();
    if link.read_line(&mut answer).await.context("hear Cheat Engine")? == 0 {
        bail!("Cheat Engine closed the link");
    }
    Ok(answer)
}

async fn within<T>(limit: Duration, work: impl Future<Output = Result<T>>) -> Result<T> {
    match future::select(pin!(work), Timer::after(limit)).await {
        Either::Left((done, _)) => done,
        Either::Right(_) => bail!("no answer within {} s", limit.as_secs()),
    }
}
