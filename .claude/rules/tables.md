---
paths:
  - "crates/tables/**"
---

# tables

Cheat tables run by the user's own Cheat Engine (CE). Impulse never runs a table's code: CE does, hidden, and Impulse drives it. Everything that names CE lives here.

## Surface
- `Engine::start(folder)`: CE from our copy of an install, on `hidden`'s desktop; our `rpc.lua` is written into its `autorun` first. CE dials our 127.0.0.1 listener and says the token from its environment; another caller is dropped. One JSON line per request, one at a time.
- `Engine::load(text)`: the table stripped of its root `<LuaScript>` (`table::strip_lua`), staged in a temp file CE reads, loaded; its `Record`s, then CE's own hotkeys of it removed.

## Rules
- CE is never shipped, hosted or downloaded by us (its licence): the user's install only.
- A table reaches CE only through `Engine::load`, which strips its own Lua: `loadTable` runs it without asking.
- A request that timed out, broke or was dropped midway ends the link: a late answer would read as the next one's.
- The hello is read bounded in time and bytes: anyone on this PC may call the listener.
- CE listens on nothing; we own the listener.

## Traps
- CE's own server socket accepts nothing (`createSocketServer` on 7.7): CE must dial us.
- An error escaping `synchronize` hangs the calling Lua thread: `pcall` inside it.
- A Pascal exception (`loadFromFile` on a missing or locked file) skips `pcall` and corrupts the calling Lua thread for good: `rpc.lua` checks `fileExists` first and reads only our closed staged file. Lua's `io` is no way around it: it cannot open a path outside the ANSI code page (a Cyrillic user name).
- A message box CE shows stops it, since no one sees it: a table version that is not a number (refused by `strip_lua`), or one newer than the user's CE (not handled yet).
- CE's `json` writes an empty table as `{}`: `rpc.lua` leaves an empty list out.
- A group header reports `VarType` `vtByte`: test `group`.
- A hook's child value has no address (`??`) until the hook ran.
- CE killed with a hook active leaves the game patched until it restarts.
- `ceshare.lua` in a copy's `autorun` asks a question no one sees and blocks CE.
