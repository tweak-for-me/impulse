//! Puts `tophat_service` into a running process and starts it.

use std::path::Path;

use agent::{Image, LoadOptions};
use anyhow::Result;
use model::Process;
use serde::Serialize;

const START_EXPORT: &str = "StartTophatServiceThread";

/// What the service reads to find us: it dials `wand_port` and registers as `client_id`; a crash or hang of the game
/// leaves a minidump in `dump_base_dir`'s `dumps\crash`.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Startup<'a> {
    pub wand_port: u16,
    pub client_id: &'a str,
    pub trainer_session_id: &'a str,
    pub dump_base_dir: &'a Path,
}

/// Returns once the service's thread runs; it registers with the server on its own.
pub fn tophat(target: &Process, service: &Image, startup: &Startup) -> Result<()> {
    let mut json = serde_json::to_vec(startup)?;
    // The service reads a C string.
    json.push(0);
    agent::load_with(target, service, START_EXPORT, &json, LoadOptions { cert_sha256: true })
}

#[cfg(test)]
mod tests {
    use std::{
        future::Future,
        process::{Child, Command, Stdio},
        time::Duration,
    };

    use anyhow::{Context, ensure};
    use futures::{StreamExt, executor::block_on};
    use tokio::runtime::Handle as Runtime;

    use futures::channel::mpsc::Receiver;

    use super::{
        super::tophat::{Event, Server, Session},
        *,
    };
    use crate::{
        install::{PUBLISHERS, binaries, installs, trainer_host},
        trainer_host::TrainerHost,
    };

    #[test]
    fn startup_is_the_json_the_service_reads() {
        let startup = Startup { wand_port: 5000, client_id: "c", trainer_session_id: "s", dump_base_dir: Path::new(r"C:\d") };
        let json = serde_json::to_string(&startup).unwrap();
        assert_eq!(json, r#"{"wandPort":5000,"clientId":"c","trainerSessionId":"s","dumpBaseDir":"C:\\d"}"#);
    }

    /// Waits for `work` from this thread, with the timer on the runtime like the app's callers.
    fn bounded<T: Send + 'static>(runtime: &Runtime, secs: u64, work: impl Future<Output = T> + Send + 'static) -> Result<T> {
        let timed = runtime.spawn(async move { tokio::time::timeout(Duration::from_secs(secs), work).await });
        block_on(timed)?.context("timed out")
    }

    /// Injects the installed service into `target`; its session, or `None` when it did not dial in within `secs`.
    fn dial(server: &Server, target: &Process, secs: u64) -> Result<Option<(Session, Receiver<Event>)>> {
        let [service, _] = binaries(&installs().first().expect("a Wand install").trainerlib(), true);
        let service = Image::open(&service, PUBLISHERS)?;
        let client_id = uuid::Uuid::new_v4().to_string();
        let waiting = server.expect(&client_id);
        let (session_id, dumps) = (uuid::Uuid::new_v4().to_string(), std::env::temp_dir());
        let startup = Startup { wand_port: server.port, client_id: &client_id, trainer_session_id: &session_id, dump_base_dir: &dumps };
        tophat(target, &service, &startup)?;
        let Ok(channel) = bounded(&server.runtime, secs, waiting) else { return Ok(None) };
        Ok(Some(Session::open(server.runtime.clone(), channel.context("the server dropped the waiter")?, &client_id)))
    }

    /// Injects the installed service into `target`, waits for it to dial in, then ends the session.
    fn dials_in_and_ends(target: &Process) -> Result<()> {
        let server = Server::start()?;
        let (session, mut events) = dial(&server, target, 20)?.context("the service did not dial in")?;
        // No trainer is running, so the service may refuse the stop; the session must still end.
        let stopped = block_on(session.stop());
        println!("stop: {stopped:?}");
        ensure!(bounded(&server.runtime, 10, async move { events.next().await })?.is_none());
        Ok(())
    }

    fn ping() -> Child {
        Command::new(r"C:\Windows\System32\PING.EXE").args(["-n", "120", "127.0.0.1"]).stdout(Stdio::null()).spawn().unwrap()
    }

    /// Needs a Wand install. The target is a throwaway `ping` we start, never a game.
    #[test]
    #[ignore = "injects the installed tophat_service into a throwaway process"]
    fn the_injected_service_dials_in_and_the_session_ends_cleanly() {
        let mut target = ping();
        let outcome = agent::of(target.id()).context("the throwaway process").and_then(|target| dials_in_and_ends(&target));
        target.kill().unwrap();
        target.wait().unwrap();
        outcome.unwrap();
    }

    /// What `attach` reads from the teardown event: while a session lives, its service keeps the event unset and a
    /// second service out.
    #[test]
    #[ignore = "injects the installed tophat_service into a throwaway process twice"]
    fn a_live_session_keeps_a_second_service_out() {
        let mut target = ping();
        let outcome = (|| -> Result<()> {
            let target = agent::of(target.id()).context("the throwaway process")?;
            let server = Server::start()?;
            let _first = dial(&server, &target, 20)?.context("the first service did not dial in")?;
            let teardown = format!(r"Local\TophatService_TeardownComplete_{}", target.pid);
            ensure!(agent::signaled(&teardown, Duration::from_secs(1)).is_err(), "a live session's event is set");
            ensure!(dial(&server, &target, 10)?.is_none(), "a second service dialed in beside a live session");
            Ok(())
        })();
        target.kill().unwrap();
        target.wait().unwrap();
        outcome.unwrap();
    }

    /// As `activate.flags` 16: the service goes into the external host for a throwaway `ping`.
    #[test]
    #[ignore = "starts Wand's TrainerHost_x64.exe and injects the installed tophat_service into it"]
    fn the_service_dials_in_from_the_external_host() {
        let mut game = ping();
        let outcome = (|| -> Result<()> {
            let exe = trainer_host(&installs().first().expect("a Wand install").trainerlib(), true);
            let host = TrainerHost::start(&exe, &agent::of(game.id()).context("the throwaway process")?)?;
            dials_in_and_ends(&host.process)
        })();
        game.kill().unwrap();
        game.wait().unwrap();
        outcome.unwrap();
    }
}
