---
paths:
  - "crates/tables/**"
---

# tables

Cheat tables run by the user's own Cheat Engine (CE). Impulse never runs a table's code: CE does, hidden, and Impulse drives it. Everything that names CE lives here.

## Surface
- `Tables::new(root)`, only `app` names it: the source's `Trainers` (a table's sheet), `Imports`, `Setup` (the part Cheat Engine, no `get`), `Folders` (the CE folder). Its runner refuses until runs come.
- `Engine::start(folder)`: CE from our copy of an install, on `hidden`'s desktop; our `rpc.lua` is written into its `autorun` first. CE dials our 127.0.0.1 listener and says the token from its environment; another caller is dropped. One JSON line per request, one at a time.
- `Engine::load(text)`: the table without its root `<LuaScript>` and a version CE would box (`table::for_ce`), staged in a temp file CE reads, loaded; its `Record`s, then CE's own hotkeys of it removed.
- `mapping::map(records, freeze)`: the `Cheat`s a sheet lists and, by key, the `Binding` each sets in CE. A plain group is a category; a hook (a script, a group that activates its records) is a toggle and the `parent` of what lies under it; a number or a list is a control, its freeze (`<ID>/freeze`) and its set-value hotkeys as buttons (`<ID>/hotkey/<hotkey ID>`).

## Rules
- CE is never shipped, hosted or downloaded by us (its licence): the user's install only.
- A table reaches CE only through `Engine::load`, which strips its own Lua: `loadTable` runs it without asking.
- A request that timed out, broke or was dropped midway ends the link: a late answer would read as the next one's.
- The hello is read bounded in time and bytes: anyone on this PC may call the listener.
- CE listens on nothing; we own the listener.
- Cheats and bindings come from one `map` call: a run sets exactly what the sheet shows.
- `imports.json` commits a table; its file and CE's records of it are kept by revision (the file's SHA-256), so a crash never pairs another's. A file no entry names goes at load, never when `imports.json` could not be read. The records are kept, not the cheats: the mapping runs per sheet, and the listed count follows it.
- A file not UTF-8 or not a `CheatTable` is refused before CE starts. A table is kept only once CE read it; the same file twice is one table.
- CE runs only from our copy (`ce/<version-size-mtime-folder>`), without the install's `autorun`: in place our script would run on the user's own starts. A copy is made staged then renamed, one at a time; the first of a session removes the others, before any CE keeps their files open. A folder inside our copies is never an install.
- The CE part is listed once found or a table is imported: a user without tables is never asked for it. The folder is always listed.
- A record whose activation runs a `{$lua}` script, its own or a child's, and a value of a type we cannot set (string, AOB) are listed as `Unknown` with no key; what lies under such a hook waits on it.

## Traps
- CE's own server socket accepts nothing (`createSocketServer` on 7.7): CE must dial us.
- An error escaping `synchronize` hangs the calling Lua thread: `pcall` inside it.
- A Pascal exception (`loadFromFile` on a missing or locked file) skips `pcall` and corrupts the calling Lua thread for good: `rpc.lua` checks `fileExists` first and reads only our closed staged file. Lua's `io` is no way around it: it cannot open a path outside the ANSI code page (a Cyrillic user name).
- A message box CE shows stops it, since no one sees it: a `CheatEngineTableVersion` newer than CE or not a number. CE reads the number only up to 30, so `for_ce` drops one above.
- CE's `json` writes an empty table as `{}`: `rpc.lua` leaves an empty list out.
- A group header reports `VarType` `vtByte`: test `group`.
- Tables write names in math-bold letters our fonts lack: names go through NFKC.
- A qword past 2^53 is not exact in an `f64`: its bounds stop there.
- A hook's child value has no address (`??`) until the hook ran.
- `moActivateChildrenAsWell` activates every child, a Lua script too, and on down.
- CE reads a hex record's value and step in hex. Its step keys add to a list's value, never move along the list.
- CE killed with a hook active leaves the game patched until it restarts.
- `ceshare.lua` in a copy's `autorun` asks a question no one sees and blocks CE.
