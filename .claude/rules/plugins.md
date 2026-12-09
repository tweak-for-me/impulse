---
paths:
  - "crates/plugins/**"
---

# plugins

The WASM host: a plugin the user installs runs as a source, `plugin-<id>`, behind `model`'s traits. Only `app` names this crate; it reaches `model`, `sdk`, `disk` and `fetch`, never `client`.

## Invariants
- Install is approval: `install` takes only the bytes `inspect` showed (same digest). A crash or a failed save leaves the approved version that was there usable; `inspect` refuses a module that does not validate in full or lacks the ABI exports, so a broken pick never replaces a working install.
- `open` refuses files that differ from `plugins.lock` (its only writer is `Store`); a folder the lock does not name is never opened.
- `remove` saves the lock without the entry first: on failure nothing is deleted. A retired cache neither writes nor clears.
- Every guest answer passes `import` before the app sees it, fresh or from disk: counts and lengths bounded, ids unique, points finite; a broken structure is `Refused`; media, tiles and links off the manifest's hosts are left out. Every `Ref` is made from the plugin's own source id.
- A guest runs one instance per call on a blocking thread, never the UI's, inside bounded memory, fuel, reply size, requests and one deadline; past one is `Refused`, naming the plugin.
- A guest's GET is `fetch::guarded` with the manifest's `hosts`, no headers of its own. `download` takes only `plugin-<id>://<host>/<rest>` of this plugin.
- Every file is read bounded (manifest, module, catalogs, zip entries checked before and while inflating, kept answers); nothing is extracted to a path from a zip. A guest's text reaches the log cut short.
- Settings are the user's: the guest gets them with every call and cannot write them; a value that does not fit its field is the default.

## Traps
- wasmi 2.0.1's `Caller::get_export` reads a dangling instance (an access violation): imports reach the guest's memory through the `Memory` kept in `Host`.
- The tests build `tests/guest` for `wasm32-unknown-unknown`: the gate needs that target (`rustup target add wasm32-unknown-unknown`). The fuel test runs a few seconds.
- `serde_json`'s `float_roundtrip` is on for the whole build once this crate is in it.
- `map`, `titles` and `offers` call the guest only when the stream is polled past `Cached`: a reader that takes `Cached` and drops the stream makes no call.
- A bare source id may be a Windows device name: answer caches live under `caches/<source id>` checked for it; two catalogs differing only by case cannot coexist on Windows.

## Decisions
- Kept media is `plugin-<id>://<host>/<rest>`: GPUI's `img()` needs a scheme and an authority, and it still parses as a `model::Ref`.
- Answers are kept as the guest gave them, stamped (wire, version, locale, settings, revision); another stamp asks again. Titles and offers carry no revision: the manifest's `refresh` days decide.
