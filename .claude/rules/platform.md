---
paths:
  - "crates/{keyhook,logo,topmost,tray,video,sound,capture,firewall,hidden,journal,disk,drive,fetch,pe,updater}/**"
---

# Platform leaves

Small Windows and I/O crates; what each may name is `GRAPH`'s. Each is data in, data out; blocking calls run off the UI thread.

## Invariants
- `keyhook`: the hook runs on its own time-critical thread, never the tao/WebView2 one, and its handler returns at once: Windows removes a hook that stalls, and every app's keys wait for it. The mouse hook is on only while asked (`set_mouse`): it runs on every move.
- `topmost`: raw-HWND calls are made outside GPUI updates.
- `disk`: every app file is written through `replace` (a temp file, then a rename) or `stage`. A `Stored<T>` of another `VERSION` is never written; missing means the defaults. `write_sealed` files open for this Windows user only (DPAPI).
- `fetch`: public CDNs only, https only (plain http to this machine for a test feed, never after an https hop), bodies capped at `MAX_BODY`; an error names the host, never the URL. `guarded` (plugins): every hop `allowed`, public addresses only, no proxy, no headers but the user agent.
- `drive`: scope `drive.appdata` (no file of the user's in reach); only the refresh token is kept, sealed. The client secret comes with a release build (`IMPULSE_GOOGLE_CLIENT_SECRET`) and never lives in Git. An error's detail is the status and Google's reason code, never a body. `shell` never names `drive`; `app` composes it.
- `updater`: nothing unverified is offered (a release needs an asset with a SHA-256 `digest`); the digest is checked before a zip is parsed; `swap` puts the old exe back on failure; never a downgrade or the skipped version.
- `firewall`: a rule is added for Private and Domain only, never Public; the path goes into the elevated script as base64, never as text.
- `hidden`: a program runs in a kill-on-close job, started suspended until it is in it.
- `journal`: `init` first in `main`; one line per message, the profile path scrubbed.
- `logo`: `ico()`, `svg()` and `BEAT` make `crates/app/assets`' icon files, the panel's favicon and `beat.ts`: edit the drawing, then `IMPULSE_BLESS=1 cargo test -p checks brand_files`.

## Traps
- `tray::claim` is the single-instance mutex, skipped by `app` in a debug build; an update's restart is waited for, not woken.
- A `WindowIcon` lives while its window shows it: the next is set before the old drops. The tray keeps its own copy of the picture.
- `topmost::exclusive` is the session's state and lags; `cloak` falls back to a layered window where DWM cannot be read (Wine).
- `capture::window` misses a topmost window over the target; a layer drawn into its frame is in it.
- `firewall::reach`: a rule scoped to a service, package, user, address or interface counts for nothing (a VPN's allow-all must not read as open).
- `fetch`: a 304 from GitHub names an encoding with no body, so a 304's body is left unread; WSAEACCES (10013) is a firewall's or antivirus's block (`Trouble::NetworkBlocked`).
- `drive`: a `put` of more than `ONE_SHOT` (5 MB), or a new object's holding the parts' `BOUNDARY`, goes through an upload session; the session address is used only on the upload host.
- `updater`: builds up to 0.8.1 look only for `Impulse.exe` and reach the zip through 0.9.0 while it is among the feed's 30 newest releases.
- `pe`: `header` and `version` read the headers and one section only: executables can be gigabytes.

## Decisions
- `keyhook` chords match as Wand's: the longest active chord wins, a chord bound twice fires both.
- The update feed is the publisher: the digest vouches for the transport, not the feed; another feed is the user's choice.
- `sound` ships no files: its WAVs are made in memory once.
