use std::{
    env,
    path::PathBuf,
    process,
    sync::atomic::{AtomicI32, AtomicU32},
    thread,
    time::Duration,
};

use model::Session as _;

use super::*;
use crate::engine::tests::own_table;

#[test]
fn an_integer_is_written_as_its_record_reads() {
    assert_eq!([integer(41.6, false), integer(-255., true), integer(255., true)], ["42", "-FF", "FF"]);
}

/// Where the run writes in this test's process; the engine's test has its own.
static NUMBER: AtomicI32 = AtomicI32::new(5);
static FLOAT: AtomicU32 = AtomicU32::new(0);

/// Needs our CE copy, as the engine's tests.
fn prepared() -> Prepared {
    let folder = PathBuf::from(env::var("IMPULSE_CE").expect("IMPULSE_CE: a CE folder of ours"));
    let bindings = [
        ("number", Binding::Value { record: 10, float: false, hex: false }),
        ("float", Binding::Value { record: 11, float: true, hex: false }),
        ("more", Binding::Hotkey { record: 10, hotkey: 1 }),
        ("freeze", Binding::Active(10)),
        ("hook", Binding::Active(20)),
        ("hooked", Binding::Value { record: 21, float: false, hex: false }),
        ("missing", Binding::Active(30)),
    ];
    let bindings = Arc::new(bindings.map(|(key, binding)| (key.to_owned(), binding)).into());
    Prepared { folder, table: own_table(&NUMBER, &FLOAT), bindings }
}

fn after_a_while(value: i32) -> i32 {
    NUMBER.store(value, Ordering::SeqCst);
    thread::sleep(Duration::from_millis(500));
    NUMBER.load(Ordering::SeqCst)
}

#[test]
#[ignore = "starts Cheat Engine"]
fn a_run_sets_this_process_and_its_stop_switches_everything_off() {
    let me = agent::of(process::id()).unwrap();
    async_io::block_on(async {
        let (session, mut events) = prepared().run(me).await.unwrap();
        for (key, value) in [("number", 42.), ("float", 1.5), ("more", 1.)] {
            session.set(key, value).await.unwrap();
        }
        assert_eq!((NUMBER.load(Ordering::SeqCst), f32::from_bits(FLOAT.load(Ordering::SeqCst))), (44, 1.5));
        let unreached = session.set("hooked", 3.).await.unwrap_err();
        assert_eq!((unreached.kind, unreached.detail.as_str()), (FailureKind::Refused, "no address yet"));
        session.set("hook", 1.).await.unwrap();
        session.set("hooked", 3.).await.unwrap();
        assert_eq!(session.set("missing", 1.).await.unwrap_err().kind, FailureKind::Refused);
        session.set("freeze", 1.).await.unwrap();
        assert_eq!(after_a_while(1), 44, "frozen");

        session.stop().await.unwrap();
        assert_eq!(after_a_while(1), 1, "unfrozen by the stop");
        drop(session);
        assert!(events.next().await.is_none(), "CE ending after a stop is no failure");
    });
}

#[test]
#[ignore = "starts Cheat Engine"]
fn cheat_engine_closing_fails_the_run() {
    let me = agent::of(process::id()).unwrap();
    async_io::block_on(async {
        let (session, mut events) = prepared().run(me).await.unwrap();
        agent::end(&[agent::of(session.engine.pid()).unwrap()]).unwrap();
        let Some(Event::Failed(failure)) = events.next().await else { panic!("the run did not fail") };
        assert_eq!(failure.kind, FailureKind::TrainerFailed);
    });
}
