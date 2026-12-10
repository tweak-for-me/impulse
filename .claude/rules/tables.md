---
paths:
  - "crates/tables/**"
---

# tables

Cheat tables run by the user's own Cheat Engine (CE). Impulse never runs a table's code: CE does, hidden, and Impulse drives it over a local socket. Everything that names CE lives here; only `app` names `Tables`.

## Invariants
- CE is never shipped, hosted or downloaded by us (its licence): the user's install only, run only from our copy (`ce/<version-size-mtime-folder>`) without the install's `autorun`. A folder inside our copies is never an install.
- A table reaches CE only through `Engine::load`, which takes it only stripped of its root `<LuaScript>` (`table::for_ce`): `loadTable` runs it without asking.
- We own the listener (127.0.0.1); CE dials it and says the token from its environment; another caller is dropped. The hello is read bounded in time and bytes: anyone on this PC may call.
- A request given up leaves its answer owed, read before the next request goes: a STOP during a write still reaches CE. After `stop`, nothing is sent.
- CE opens the game only while it is still the process found. A stop or a drop switches every record off, children first, before CE ends.
- Cheats and bindings come from one `mapping::map` call: a run sets exactly what the sheet shows.
- A value CE would run as Lua (math, brackets) is never sent: a list or set-value hotkey's value must be a plain number of the record's type. A record whose activation runs Lua in CE (its own or a child's) and a type we cannot set are `Unknown`, with no key.
- `imports.json` commits a table; its file and CE's records of it are kept by revision (SHA-256), so a crash never pairs another's. A file is refused before CE starts unless UTF-8 and a `CheatTable`.
- The CE part is optional: a user without tables is never asked for it, and its absence opens no notice by itself.

## Traps
- CE's own server socket accepts nothing (`createSocketServer` on 7.7): CE must dial us.
- An error escaping `synchronize` hangs the calling Lua thread: `pcall` inside it.
- A Pascal exception (`loadFromFile` on a missing or locked file) skips `pcall` and corrupts the Lua thread for good: `rpc.lua` checks `fileExists` first and reads only our closed staged file. Lua's `io` cannot open a path outside the ANSI code page.
- A message box CE shows stops it, since no one sees it: a `CheatEngineTableVersion` newer than CE or past 30 (`for_ce` drops it). `ceshare.lua` in a copy's `autorun` does the same.
- CE's `json` writes an empty table as `{}`: `rpc.lua` leaves an empty list out.
- A group header reports `VarType` `vtByte`: test `group`.
- Tables write names in math-bold letters our fonts lack: names go through NFKC.
- A qword past 2^53 is not exact in an `f64`: its bounds stop there.
- A hook's child value has no address (`??`) until the game ran the hooked code: a write answers `unreached`.
- `moActivateChildrenAsWell` activates every child, a Lua script too; CE leaves children on at off without `moDeactivateChildrenAsWell`.
- CE reads a hex record's value and step in hex; its step keys add to a list's value, never move along the list. A float shown in hex is never set: CE would write a double's bits.
- CE killed with a hook active leaves the game patched until it restarts. A script's `[DISABLE]` restores code, not the values its hook wrote.
- `NumericalValue` writes 0 to an integer record (7.7): integers and list values go as text, floats as a number (text is read in the user's locale).
- A script switches async unless `Async = false`, even switched along by a group: the load sets it off for every script. Its failure text comes only through `OnActivationFailure`.
- A hotkey with `Active = false` still runs by `doHotkey()`. CE runs only the first hotkey of an id.

## Decisions
- The user starts a table's game (`Launch::User`): its scripts expect a loaded game, and mods switched on during the load would fail.
- A hook that switches others along is one toggle; what it switches has no toggle of its own. A number or a list is `Args::once`: each value a write the game then owns.
- Records outside any group are one category, `General`.
