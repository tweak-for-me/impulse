use std::{
    sync::Arc,
    thread,
    time::{Duration, Instant},
};

use model::{Failure, FailureKind, SourceId};
use sdk::wire;
use serde_json::{Value, json};

use super::{
    Budget, Net, Plugin, Service, Stop,
    budget::Limits,
    fault,
    host::Host,
    module::{Code, QUICKJS, Shared},
};

const ASKED: &str = r#"{"kind":"http","url":"https://a.tiles.io/x"}"#;
const API: &str = "i32.const 2";
const LOOP: &str = "(loop $again (br $again)) i64.const 8";
const LONG: Duration = Duration::from_secs(60);

/// A guest in WAT: its reply `{"ok":7}` sits at 0, the request `ASKED` at 100; `api` and `call` are the bodies of
/// `impulse_api` and `impulse_call`.
fn guest(api: &str, call: &str, extra: &str) -> Vec<u8> {
    let wat = format!(
        r#"(module
            (import "impulse" "host" (func $host (param i32 i32) (result i64)))
            (import "impulse" "take" (func $take (param i32)))
            (import "impulse" "log" (func $log (param i32 i32)))
            (memory (export "memory") 1)
            (data (i32.const 0) "{{\"ok\":7}}")
            (data (i32.const 100) "{asked}")
            (func (export "impulse_api") (result i32) {api})
            (func (export "impulse_alloc") (param i32) (result i32) i32.const 4096)
            (func (export "impulse_call") (param i32 i32) (result i64) (local $n i64) {call})
            {extra})"#,
        asked = ASKED.replace('"', "\\\""),
    );
    wat::parse_str(wat).unwrap()
}

/// Asks the host for `ASKED` and replies with what it gave, an answer or an error.
fn asking() -> Vec<u8> {
    let call = format!(
        "(local.set $n (call $host (i32.const 100) (i32.const {}))) (call $take (i32.const 2048)) \
         (i64.or (i64.shl (i64.const 2048) (i64.const 32)) \
          (select (local.get $n) (i64.sub (i64.const 0) (local.get $n)) (i64.ge_s (local.get $n) (i64.const 0))))",
        ASKED.len()
    );
    guest(API, &call, "")
}

/// Does `each` until `$n` counts to `n`; replies only if it counted right.
fn repeating(n: usize, each: &str) -> Vec<u8> {
    let call = format!(
        "(loop $again {each} (local.set $n (i64.add (local.get $n) (i64.const 1))) (br_if $again (i64.lt_u (local.get $n) (i64.const {n})))) \
         (select (i64.const 8) (i64.const 0) (i64.eq (local.get $n) (i64.const {n})))"
    );
    guest(API, &call, "")
}

fn requesting(n: usize) -> Vec<u8> {
    repeating(n, &format!("(drop (call $host (i32.const 100) (i32.const {})))", ASKED.len()))
}

fn source() -> SourceId {
    SourceId::new("plugin-t").unwrap()
}

fn request(call: wire::Call) -> wire::Request {
    wire::Request { call, locale: "en".into(), settings: Default::default() }
}

fn net() -> Net {
    Arc::new(|url, _, _| match url {
        "https://a.tiles.io/x" => Ok(br#"{"ok":7}"#.to_vec()),
        _ => Err(wire::Error::new(wire::ErrorKind::Refused, "outside")),
    })
}

fn unreached() -> Service {
    Arc::new(|_, _| panic!("a service reached from a call that only computes"))
}

fn ask(wasm: &[u8]) -> anyhow::Result<u32> {
    Plugin::new(source(), wasm)?.call(&request(wire::Call::Titles), net())
}

fn invoke(wasm: &[u8], budget: Budget, time: Duration, service: Service) -> anyhow::Result<u32> {
    let plugin = Plugin::new(source(), wasm)?;
    plugin.invoke(&request(wire::Call::Titles), budget, Instant::now() + time, service)
}

/// How a call failed: whether by the guest's fault, the kind and the detail.
fn failed<T: std::fmt::Debug>(asked: anyhow::Result<T>) -> (bool, FailureKind, String) {
    let error = asked.unwrap_err();
    let ours = fault(&error);
    let failure = Failure::from(error);
    (ours, failure.kind, failure.detail)
}

#[test]
fn a_reply_comes_back_and_a_request_goes_through_the_host() {
    assert_eq!(ask(&guest(API, "i64.const 8", "")).unwrap(), 7);
    assert_eq!(ask(&asking()).unwrap(), 7);
}

#[test]
fn a_service_gets_the_request_as_the_guest_wrote_it() {
    let service: Service = Arc::new(|request, left| {
        assert_eq!((request, left <= LONG), (ASKED.as_bytes(), true));
        Ok(br#"{"ok":3}"#.to_vec())
    });
    assert_eq!(invoke(&asking(), Budget::Background, LONG, service).unwrap(), 3);
}

#[test]
fn check_validates_every_body_and_wants_the_abi_and_nothing_else() {
    super::check(&guest(API, "i64.const 8", "")).unwrap();
    let with = |import: &str| {
        let wat = format!(
            r#"(module {import} (memory (export "memory") 1)
                (func (export "impulse_api") (result i32) i32.const 2)
                (func (export "impulse_alloc") (param i32) (result i32) i32.const 0)
                (func (export "impulse_call") (param i32 i32) (result i64) i64.const 0))"#
        );
        wat::parse_str(wat).unwrap()
    };
    super::check(&with("")).unwrap();
    let wrong_type = wat::parse_str(r#"(module (memory (export "memory") 1) (func (export "impulse_api")))"#).unwrap();
    let refused = [
        ("not a module", b"not wasm".to_vec()),
        ("not a module", guest(API, "i64.const 8", "(func $bad (result i32) i64.const 1)")),
        ("start function", guest(API, "i64.const 8", "(func $early) (start $early)")),
        ("impulse_api", wat::parse_str("(module)").unwrap()),
        ("impulse_api", wrong_type),
        ("imports impulse.http_get", with(r#"(import "impulse" "http_get" (func (param i32 i32) (result i64)))"#)),
        ("imports impulse.take", with(r#"(import "impulse" "take" (func (param i32) (result i32)))"#)),
        ("imports impulse.log", with(r#"(import "impulse" "log" (global i32))"#)),
        ("imports wasi_snapshot_preview1.fd_write", with(r#"(import "wasi_snapshot_preview1" "fd_write" (func))"#)),
        ("imports env.host", with(r#"(import "env" "host" (func (param i32 i32) (result i64)))"#)),
    ];
    for (why, wasm) in refused {
        let (_, kind, detail) = failed(super::check(&wasm));
        assert_eq!(kind, FailureKind::Refused, "{why}");
        assert!(detail.contains(why), "{why}: {detail}");
    }
}

#[test]
fn a_call_makes_up_to_64_requests() {
    assert_eq!(ask(&requesting(64)).unwrap(), 7);
}

#[test]
fn a_guest_past_its_limits_or_off_the_abi_is_refused_by_its_own_fault() {
    let cases = [
        ("does not end", guest(API, LOOP, "")),
        ("of memory", guest(API, "(drop (memory.grow (i32.const 2000))) i64.const 8", "")),
        ("too many linear memories", guest(API, "i64.const 8", "(memory 1)")),
        ("failed to instantiate table", guest(API, "i64.const 8", "(table 100000 funcref)")),
        ("too many tables", guest(API, "i64.const 8", "(table 1 funcref) (table 1 funcref)")),
        ("a reply of 17000000 bytes", guest(API, "i64.const 17000000", "")),
        ("reply out of the guest's memory", guest(API, "i64.const 70000", "")),
        ("speaks wire v1", guest("i32.const 1", "i64.const 8", "")),
        ("nothing pending", guest(API, "(call $take (i32.const 2048)) i64.const 8", "")),
        ("a pointer out of", guest(API, "(call $log (i32.const 65530) (i32.const 10)) i64.const 8", "")),
        ("before impulse_api", guest("(call $log (i32.const 0) (i32.const 1)) i32.const 2", "i64.const 8", "")),
        ("more than 64 requests", requesting(65)),
        ("trapped", guest(API, "unreachable", "")),
        ("does not read", guest(API, "i64.const 4", "")),
    ];
    for (why, wasm) in cases {
        let (ours, kind, detail) = failed(ask(&wasm));
        let expected = if why == "does not end" { FailureKind::Offline } else { FailureKind::Refused };
        assert_eq!((ours, kind), (true, expected), "{why}: {detail}");
        assert!(detail.contains(why), "{why}: {detail}");
    }
}

#[test]
fn a_call_that_only_computes_reaches_no_service() {
    let (ours, kind, detail) = failed(invoke(&asking(), Budget::Rule, LONG, unreached()));
    assert_eq!((ours, kind), (false, FailureKind::Unsupported), "{detail}");
}

#[test]
fn a_budget_bounds_the_work_and_the_reply_and_a_long_call_goes_on_across_slices() {
    let long = repeating(100_000_000, "");
    assert!(failed(invoke(&long, Budget::Rule, LONG, unreached())).2.contains("does not end"));
    assert_eq!(invoke(&long, Budget::Interactive, LONG, unreached()).unwrap(), 7);
    let wordy = guest(API, "i64.const 66000", "");
    assert!(failed(invoke(&wordy, Budget::Rule, LONG, unreached())).2.contains("a reply of 66000 bytes"));
}

#[test]
fn a_deadline_ends_a_guest_that_never_asks_the_host() {
    let endless = guest(API, LOOP, "");
    let queued = failed(invoke(&endless, Budget::Interactive, Duration::ZERO, unreached()));
    assert_eq!((queued.0, queued.1), (false, FailureKind::Offline), "a queue took the time: {}", queued.2);
    let cut = failed(invoke(&endless, Budget::Background, Duration::from_millis(50), unreached()));
    assert_eq!((cut.0, cut.1), (false, FailureKind::Offline), "before its share: {}", cut.2);
}

#[test]
fn cancellation_between_requests_stops_the_next_service_call_without_a_fault() {
    let plugin = Plugin::new(source(), &requesting(2)).unwrap();
    let owner = Arc::new(());
    let deadline = super::Deadline::until(Instant::now() + LONG, &owner, Arc::default());
    let owner = parking_lot::Mutex::new(Some(owner));
    let cancel: Service = Arc::new(move |_, _| {
        assert!(owner.lock().take().is_some(), "second service call after cancellation");
        Ok(Vec::new())
    });
    let result = plugin.invoke::<u32>(&request(wire::Call::Titles), Budget::Source, deadline, cancel);
    let (fault, kind, _) = failed(result);
    assert_eq!((fault, kind), (false, FailureKind::Offline));
}

#[test]
fn a_missed_deadline_is_the_guests_fault_only_past_its_share_of_time() {
    let missed = |share| {
        let limits = Limits { share, ..Budget::Rule.limits() };
        Host::new(source(), limits, Instant::now(), unreached()).left().unwrap_err()
    };
    assert!(matches!(missed(LONG), Stop::Late));
    assert!(matches!(missed(Duration::ZERO), Stop::Spent(_)));
}

#[test]
fn the_network_is_never_the_guests_fault() {
    let slow: Service = Arc::new(|_, left| {
        thread::sleep(left + Duration::from_millis(20));
        Ok(br#"{"ok":7}"#.to_vec())
    });
    let (ours, kind, detail) = failed(invoke(&asking(), Budget::Source, Duration::from_millis(100), slow));
    assert_eq!((ours, kind), (false, FailureKind::Offline), "{detail}");
    let down: Service = Arc::new(|_, _| Err(wire::Error::new(wire::ErrorKind::Offline, "HTTP 503")));
    let (ours, kind, detail) = failed(invoke(&asking(), Budget::Source, LONG, down));
    assert_eq!((ours, kind), (false, FailureKind::Offline), "{detail}");
    let large: Service = Arc::new(|_, _| Ok(vec![b' '; super::ANSWER + 1]));
    let (ours, kind, detail) = failed(invoke(&asking(), Budget::Source, LONG, large));
    assert_eq!((ours, kind), (false, FailureKind::Refused), "{detail}");
}

#[test]
fn a_real_guest_answers_an_extension_and_asks_only_where_its_budget_lets_it() {
    let wasm = std::fs::read(crate::tests::plugin().join("impulse_test_guest.wasm")).unwrap();
    let plugin = Plugin::new(source(), &wasm).unwrap();
    let echo: Service = Arc::new(|request, _| Ok(request.to_vec()));
    let extension = |input: Value, budget| {
        plugin.invoke::<Value>(&request(wire::Call::Extension { input }), budget, Instant::now() + LONG, echo.clone())
    };
    assert_eq!(extension(json!({"a": [1, "b"]}), Budget::Rule).unwrap(), json!({"a": [1, "b"]}));
    let topic = json!({"ask": {"kind": "topic", "name": "game"}});
    assert_eq!(extension(topic.clone(), Budget::Source).unwrap(), json!(r#"{"kind":"topic","name":"game"}"#));
    let (ours, kind, detail) = failed(extension(topic, Budget::Rule));
    assert_eq!((ours, kind), (false, FailureKind::Unsupported), "{detail}");
}

#[test]
fn a_script_reaches_its_engine_before_the_request_with_a_nul_between() {
    // `x=1`, its NUL and the request's `{`.
    let engine = guest(
        API,
        "(select (i64.const 8) (i64.const 0) (i32.and (i32.eq (i32.load8_u (local.get 0)) (i32.const 120)) \
         (i32.eq (i32.load16_u offset=3 (local.get 0)) (i32.const 0x7b00))))",
        "",
    );
    let plugin = Plugin::javascript(source(), b"x=1").unwrap();
    assert!(plugin.code.set(Arc::new(Code::new(&engine).unwrap())).is_ok(), "no engine before the first call");
    let reply = plugin.invoke::<u32>(&request(wire::Call::Titles), Budget::Rule, Instant::now() + LONG, unreached());
    assert_eq!(reply.unwrap(), 7);
    for script in [&b"x=1\0"[..], b"\xff"] {
        let error = Plugin::javascript(source(), script).err().map(Failure::from);
        assert_eq!(error.map(|e| e.kind), Some(FailureKind::Refused));
    }
}

#[test]
fn a_shared_engine_is_compiled_once_and_freed_with_its_last_plugin() {
    let shared = Shared::new(guest(API, "i64.const 8", "").leak());
    let (first, second) = (shared.get().unwrap(), shared.get().unwrap());
    assert!(Arc::ptr_eq(&first, &second));
    let kept = Arc::downgrade(&first);
    drop((first, second));
    assert!(kept.upgrade().is_none());
    assert!(shared.get().is_ok(), "compiled again when needed again");
}

#[test]
fn the_script_engine_holds_to_the_abi() {
    assert!(QUICKJS.get().is_ok());
}

#[test]
fn a_script_that_throws_the_networks_error_on_in_its_own_is_not_at_fault() {
    let down: Service = Arc::new(|_, _| Err(wire::Error::new(wire::ErrorKind::Offline, "HTTP 503")));
    let thrown = |script: &str| {
        let plugin = Plugin::javascript(source(), script.as_bytes()).unwrap();
        failed(plugin.invoke::<u32>(&request(wire::Call::Titles), Budget::Source, Instant::now() + LONG, down.clone()))
    };
    let wrapped = "function main() { try { host({ kind: 'http', url: 'https://a.test/' }) } catch (cause) { throw new Error('no index', { cause }) } }";
    let (ours, kind, detail) = thrown(wrapped);
    assert_eq!((ours, kind), (false, FailureKind::Offline), "{detail}");
    let (ours, _, detail) = thrown(&wrapped.replace("{ cause }", "{ cause: new Error('a typo') }"));
    assert!(ours && detail.contains("no index; caused by Error: a typo"), "{detail}");
}
