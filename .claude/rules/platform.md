---
paths:
  - "crates/{shaders,keyhook,gamepad,logo,foreground,tray,video,sound,capture,firewall,hidden,journal,disk,drive,fetch,pe,updater}/**"
---

# Platform leaves

Small Windows and I/O crates; what each may name is `GRAPH`'s. Each is data in, data out; blocking calls run off the UI thread.

## Invariants
- `shaders`: only WGSL enters the worker. A cache hit is sealed to this user and keyed to the exact compiler, host WGSL, target and placement mode and approved source. Never accept code from a bundle.
- `keyhook`: the hook runs on its own time-critical thread, never the tao/WebView2 one, and its handler returns at once: Windows removes a hook that stalls, and every app's keys wait for it. The mouse hook is on only while asked (`set_mouse`): it runs on every move.
- `gamepad`: XInput tells nothing by itself, so a `Watch` asks it every 8 ms: it lives only while a screen of ours answers to a controller and its window is in front. In the game the controller is the game's.
- `foreground`: raw-HWND calls are made outside GPUI updates.
- `disk`: every app file is written through `replace` (a temp file, then a rename) or `stage`. A `Stored<T>` of another `VERSION` is never written; missing means the defaults. `write_sealed` files open for this Windows user only (DPAPI).
- `fetch`: public CDNs only, https only (plain http to this machine for a test feed, never after an https hop), buffered bodies capped at `MAX_BODY`, a stream (`open`, `save`) by its caller; an error names the host, never the URL. `guarded` (plugins): every hop `allowed`, public addresses only, no proxy, no headers but the user agent. Every other agent, `drive`'s too, is a `Proxied`: the proxy in force (the user's, the environment's, Windows'), this machine direct; an error never quotes a proxy address (it may hold a password).
- `drive`: scope `drive.appdata` (no file of the user's in reach); only the refresh token is kept, sealed. The client secret comes with a release build (`IMPULSE_GOOGLE_CLIENT_SECRET`) and never lives in Git. An error's detail is the status and Google's reason code, never a body. `shell` never names `drive`; `app` composes it.
- `updater`: nothing unverified is offered (a release needs an asset with a SHA-256 `digest`); the digest is checked before a zip is parsed; `swap` puts the old exe back on failure; never a downgrade. Where only an administrator may change the executable, a release waits in the data folder as it came and the elevated `--install` checks its digest again: it replaces only itself, then ends, and Impulse restarts plain.
- `updater::Remover`: the copy that removes Impulse claims the one instance and removes the data before the executable, so a removal cut short can be started again. Its delete-on-close handle is opened before it runs: a running executable cannot be marked for deletion.
- `firewall`: a rule is added for Private and Domain only, never Public; the path goes into the elevated script as base64, never as text.
- `hidden`: a program runs in a kill-on-close job, started suspended until it is in it.
- `journal`: `init` first in `main`; one line per message, the profile path scrubbed.
- `logo`: `ico()`, `svg()`, `png()` and `BEAT` make `crates/app/assets`' icon files, `.github/media/logo.png` (the app catalogs'), the panel's favicon and `beat.ts`: edit the drawing, then `IMPULSE_BLESS=1 cargo test -p checks brand_files`.

## Traps
- `keyhook`: a key the hook hides is gone from raw input too, a button or a notch is not (measured on Windows 11): a game reading raw input still gets a click we hide, unless our DLL in it takes the button out (`WorldAim::button`).
- `keyhook`: under Wine the hook's thread asks for a message every 3 s (`BEAT`): without it 4 of 9 chords sent all at once 6 s apart lost their later keys (measured).
- `tray::claim` is the single-instance mutex, skipped by `app` in a debug build; an update's restart is waited for, not woken.
- A `WindowIcon` lives while its window shows it: the next is set before the old drops. The tray keeps its own copy of the picture.
- `capture::window` misses a topmost window over the target; a layer drawn into its frame is in it.
- `firewall::reach`: a rule scoped to a service, package, user, interface or another address than the served one counts for nothing (a VPN's allow-all must not read as open).
- `fetch`: a 304 from GitHub names an encoding with no body, so a 304's body is left unread; WSAEACCES (10013) is a firewall's or antivirus's block (`Trouble::NetworkBlocked`). ureq's own Windows proxy (`win-system-proxy`) is read once and fails on `http=...;https=...`: the registry is read per request instead. A setup script (PAC) is not read.
- `drive`: a `put` of more than `ONE_SHOT` (5 MB), or a new object's holding the parts' `BOUNDARY`, goes through an upload session; the session address is used only on the upload host.
- `updater`: builds up to 0.8.1 look only for `Impulse.exe` and reach the zip through 0.9.0 while it is among the feed's 30 newest releases. Builds up to 0.10 read an update's executable up to 64 MiB only (`fetch::MAX_BODY` then): 0.13.0 passed it, so they update by hand; later builds read up to their own `MAX_SIZE`. GitHub's API allows 60 unsigned requests an hour per address, a 304 included (a shared or CGNAT address spends it for us): its refusal is a 403 whose wait (`Limited`) sets the next check.
- `pe`: `header` and `version` read the headers and one section only: executables can be gigabytes.

## Decisions
- `keyhook` chords match as Wand's: the longest active chord wins, a chord bound twice fires both.
- Under Proton `impulse-proton` ends Impulse with its game through `tray::quit` (`--quit`), a kill only if that fails: an update is put in place, and the last edits are saved, at a quit alone.
- The update feed is the publisher: the digest vouches for the transport, not the feed; another feed is the user's choice.
- `sound` ships no files: its WAVs are made in memory once.
