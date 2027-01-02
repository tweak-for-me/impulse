---
paths:
  - "crates/tables/**"
---

# tables

Cheat tables run by the user's own Cheat Engine (CE). Impulse never runs a table's code: CE does, hidden, and Impulse drives it over a local socket. Everything that names CE lives here; only `app` names `Tables`.

## Invariants
- CE is never shipped or hosted by us (its licence allows it only through its own installer): on the user's click its installer comes from CE's CDN, pinned by digest and publisher, and installs CE itself. CE runs only from our copy (`ce/<version-size-mtime-folder>`) of the user's install, without its `autorun`. A folder inside our copies is never an install. Under Wine the installer puts it beside our copies (`cheat-engine`, `/DIR`), as the data folder is every prefix's and Program Files one's.
- A table reaches CE only through `Engine::load`, stripped of its root `<LuaScript>` (`table::for_ce`) unless the user trusted that revision, and then only for a run: `loadTable` runs it without asking. The sheet's read keeps it stripped.
- CE's target is the pid it opened: a request after CE opened another process is refused, and `stop` opens ours again before switching off. A run whose load fails stops CE before it answers.
- We own the listener (127.0.0.1); CE dials it and says the token from its environment; another caller is dropped. The hello is read bounded in time and bytes: anyone on this PC may call.
- A request given up leaves its answer owed, read before the next request goes: a STOP during a write still reaches CE. After `stop`, nothing is sent.
- CE opens the game only while it is still the process found. A stop or a drop switches every record off, children first, before CE ends.
- Cheats and bindings come from one `mapping::map` call: a run sets exactly what the sheet shows.
- A value CE would run as Lua (math, brackets) is sent only when trusted: untrusted, a list or set-value hotkey's value must be a plain number of the record's type. A record whose activation runs Lua in CE (its own or a child's), or whose value CE would run as Lua, unless the user trusted that file, and a type we cannot set are `Unknown`, with no key. A file's start script alone asks for the trust too. A trust is one revision's: a commit of another clears it.
- `imports.json` commits a table; its file and CE's records of it are kept by revision (SHA-256), so a crash never pairs another's. A file is refused before CE starts unless UTF-8 and a `CheatTable`.
- The CE part is optional: listed while the tables engine is on, its absence opens no notice by itself.

## Traps
- CE's own server socket accepts nothing (`createSocketServer` on 7.7): CE must dial us.
- An error escaping `synchronize` hangs the calling Lua thread: `pcall` inside it.
- A Pascal exception (`loadFromFile` on a missing or locked file) skips `pcall` and corrupts the Lua thread for good: `rpc.lua` checks `fileExists` first and reads only our closed staged file. Lua's `io` cannot open a path outside the ANSI code page.
- A message box CE shows stops it, since no one sees it: a `CheatEngineTableVersion` newer than CE or past 30 (`for_ce` drops it). `ceshare.lua` in a copy's `autorun` does the same, and so does an error in `rpc.lua`: CE never dials, and the start times out.
- CE refuses a signed table (root `<Signature>`, about one in ten on FearLess), silently under Wine, and our cuts void the signature anyway: `for_ce` drops it.
- Under Wine CE's own desktop hides none of its windows: `launch` answers the tutorial question CE's first start asks in each prefix (`First Time User`), and `rpc.lua` hides the rest (`IMPULSE_CE_HIDE`) once up and at each request.
- CE's UE extension (`Extensions\UETools`) calls the process-opened handler it found, and our copy, without CE's autorun, has none: `rpc.lua` puts one first, or its error opens CE's Lua window at every attach.
- Under Proton's Wine (10, 11) the 64-bit CE lists none of a 32-bit game's modules, so `aobscanmodule` and `game.exe+offset` fail: such a game gets `cheatengine-i386.exe` there.
- CE before 7.7 has no `json` and no TCP client (`connectToTCPServer`), and 7.7's `json` writes a number past 2^32 as hex text: `rpc.lua` has its own JSON, and an install before 7.7 is refused.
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
- CE writes a string or byte array past its record's `Size` (a string's NUL too) and drops junk in bytes silently: `run::text` checks the size (a string's less its NUL) and parses the hex itself; `??` keeps a byte.
- A binary record shown as binary reads and writes its value in base 2: `for_ce` drops `ShowAsBinary`, so it goes in decimal.
- `moRecursiveSetValue` hands a record's value to its children too, where a number's setter runs math as Lua: a text record with it needs the trust.
- A trusted script that never returns holds CE's one Lua thread: every later request times out and a stop stays unconfirmed. `rpc.lua`'s stubs of CE's dialogs only spare the common case.

## Decisions
- CE's installer runs with `/ZBDIST`, as Chocolatey runs it: no offers. The site's link is an offers stub, so the release is pinned in code and our releases bump it.
- The user starts a table's game (`Launch::User`): its scripts expect a loaded game, and mods switched on during the load would fail.
- A hook that switches others along is one toggle; what it switches has no toggle of its own. A number or a list is `Args::once`: each value a write the game then owns.
- Records outside any group are one category, `General`.
- Strings and byte arrays are `Kind::Text`, typed and sent once: a hotkey cannot carry a text. Binary is a number below `2^bits`; a custom type is what its script reads.
- A script that switches itself off (a timer or `memrec.Active = false`) is a button, pressed off then on, unless a record has it as its parent.
- The trust is in the offer's revision (`+lua`): the sheet reloads by its stamp, and a late load of the other mapping is dropped.
