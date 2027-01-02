---
paths:
  - "crates/plugins/**"
  - "plugins/**"
  - "crates/client/src/plugins/**"
---

# plugins

The host for JavaScript, WASM and data packs, and `client::plugins`, the facade over it that the UI uses: repositories, updates, places, faults, drafts. Only a provider registers source capabilities. Only `app` names this crate; it reaches `model`, `sdk`, `disk` and `fetch`, never `client`.

## Invariants
- Install is approval: `install` takes only the bytes `inspect` showed (same digest). An update names the installed version it was chosen over (`over`): it is refused once another took that place, or when its own package asks for more than the lock has; neither is read from an index. A crash or a failed save leaves the approved version that was there usable; `inspect` refuses a module that does not validate in full or lacks the ABI exports, so a broken pick never replaces a working install.
- `open` refuses files that differ from `plugins.lock` (its only writer is `Store`); a folder the lock does not name is never opened.
- `remove` saves the lock without the entry first: on failure nothing is deleted. With `keep` the lock holds the values until that id is installed again. A retired cache neither writes nor clears.
- Every guest answer passes `import` before the app sees it, fresh or from disk: counts and lengths bounded, ids unique, points finite; a broken structure is `Refused`; media, tiles and links off the manifest's hosts are left out. Every `Ref` is made from the plugin's own source id.
- A fresh instance runs off the UI thread per call. Admission, fuel slices and host requests share a deadline. Rules never queue. Rules and interactive calls have no services; `info` and `search` mounts are provider calls.
- Only guest faults count toward a stop, never cancellation, the network or queue time. A stopped generation can read validated cached answers; a retired one cannot publish anything.
- Shared storage is per installation, not a cache. Its writes are staged through answer validation. Serialize storage users, not map calls or interactive updates.
- No guest sees paths, account state, native IDs or process objects. Grants are checked at import and by the owner admitting each action. Only a user can approve an install, press Update or start a draft watch: nothing updates by itself.
- A guest's GET is `fetch::guarded` with the manifest's `hosts`, no headers of its own. `download` takes only `plugin-<id>://<host>/<rest>` of this plugin.
- Inspect layers, bodies and flat marks against the same in-memory files as approval, never a path reopened during compilation. On use, recheck the installed asset before any compiler cache lookup. Settings resolve at activation; switches are 0 or 1.
- Every file is read bounded (manifest, module, catalogs, zip entries checked before and while inflating, kept answers); nothing is extracted to a path from a zip. A guest's text reaches the log cut short.
- Every text of a plugin that reaches a screen or the log is checked or cleaned of what shows nothing (`model::unseen`): a manifest or an index that has it in a field is refused there, a README loses it.
- Settings are the user's: the guest gets them with every call and cannot write them; a value that does not fit its field is the default.

### Repositories
- An index is a stranger's text: it fills the page and never the approval, which is the package's own. One bad entry is skipped with its line and reason, the rest stays. A copy on disk goes through the same checks each time it is read.
- Every address is https; a release's package is read no further than the size listed and dropped unless its SHA-256 is the listed one. It lies in the plugins' cache under a name of ours and goes with its `Package`.
- `market://` serves only the addresses the facade made in this run: a view tree, a README or an index cannot name one.
- A silent address keeps its last copy, its age and since when. Each is read on its own; a new address of a moved one is taken only by the user.
- The automatic check asks no server before something installed has a repository, nor one that said to wait (`Retry-After`, kept over a restart), and turns a withdrawn version off once: turned on again it stays on.
- The start's marker names the plugin before its first line runs. Only the last start of this run may delete it.
- A report for an author has no path, no game and none of the user's text settings.

## Traps
- A script's steps are not a module's: wasmi charges each turn of QuickJS's loop for all its branches, about 200,000 steps a turn that takes 0.3 µs (`Limits::script`). Its `opt-level` and `debug-assertions` in `Cargo.toml` decide how fast scripts run in a debug build.
- The tests build `tests/guest` for `wasm32-unknown-unknown`: `rust-toolchain.toml` brings that target. The fuel test runs a few seconds.
- `serde_json`'s `float_roundtrip` is on for the whole build once this crate is in it.
- `map`, `titles` and `offers` call the guest only when the stream is polled past `Cached`: a reader that takes `Cached` and drops the stream makes no call.
- raw.githubusercontent.com answers for a renamed repository without a redirect; only `github.com/<owner>/<name>/raw/HEAD/<file>` leads to the new name.
- A folder watch sees a save in the middle: a reload that fails keeps the version that runs, and its mistakes go with the next good read.
- A bare source id may be a Windows device name: answer caches live under `caches/<source id>` checked for it; two catalogs differing only by case cannot coexist on Windows.

## Decisions
- No plugin comes with the exe: all are from a repository, a file or their own address, so each has one way to be updated. `plugins/` is what authors read; ours are in the `impulse-plugins` repository, the tests' fixtures in `crates/plugins/tests`.
- GitHub is read through raw files and release links, never its API: 60 requests an hour for one address are gone in one check.
- Kept media is `plugin-<id>://<host>/<rest>`: GPUI's `img()` needs a scheme and an authority, and it still parses as a `model::Ref`.
- Answers are kept as the guest gave them, stamped (wire, digest, version, locale, settings, revision); another stamp asks again. Titles and offers carry no revision: the manifest's `refresh` days decide.
