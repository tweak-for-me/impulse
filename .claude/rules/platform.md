---
paths:
  - "crates/{keyhook,logo,topmost,tray,video,sound,capture,firewall,hidden,journal,disk,drive,fetch,pe,updater}/**"
---

# Platform leaves

Small Windows and I/O crates with no dependency on our other crates but `model` (`keyhook`, `fetch`). Each is data in, data out; blocking calls run off the UI thread.

## keyhook
- `Matcher` over `Trigger`s: a `model::Chord` (as Wand: the longest active chord wins, a chord bound twice fires both) or a `Key` (exact modifiers of either side and one key, as `RegisterHotKey`). `replace` keeps the keys held.
- `Hook` runs on its own thread, never the tao/WebView2 thread: Windows removes a hook that stalls. Every app's keys wait for it, so the thread is time-critical and out of power throttling; how late keys reach it is logged (the first late one as it comes, a summary as it ends). Its handler returns at once; true on a down hides the key from every app. The keys down at its start come first as `held`. A key the system has up at the next press (lock screen, UAC) is released then.
- The mouse hook runs on every move: on only while asked (`set_mouse`).

## topmost
- `Watch` (the foreground hook's thread; its sink forwards to a channel) and raw-HWND calls taking `isize` handles, made outside GPUI updates. `raise` says whether the window took the foreground; `take_input` first, since a hooked press gives no right to it.
- `cloak` is DWM's; where it cannot be read (Wine) a layered window with no opacity stands in.
- `exclusive(game)`: D3D fullscreen and the game covering its monitor; the state is the session's and lags. `post_input` posts mouse messages only; a wheel's client point becomes the screen point Win32 wants.

## tray
- `Tray` lives on GPUI's main thread; dropping it removes the icon. `claim(after)` is the single-instance mutex: a second start wakes the first; `after` (an update's restart) is waited for, not woken. `app` skips it in a debug build.
- `set_icon` and `window_icon` take a `Draw` (a side in, straight RGBA out), never the drawing itself; a `WindowIcon` is kept while the window shows it, the next set before it drops.

## logo
- `draw(side, rgb)`: the mark in any accent; up to 64 px the line's width and baseline sit on whole pixels. `ico()` and `svg()` are the files in `crates/app/assets`, always lime; the ico is also the panel's favicon, and `BEAT` its pulse's `beat.ts`: edit the drawing, then `IMPULSE_BLESS=1 cargo test -p checks brand_files`.

## video, sound, capture
- `Playback::start(file, device)`: MP4 decoded on its own thread to NV12 textures on the window's D3D11 device (multithread protected); `frame` never blocks; a `Frame` returns its texture to the pool when dropped.
- `sound::play`: async `PlaySoundW`, one at a time, never waits; WAVs made in memory once, no files ship; a missing user file plays the built-in tone. `is_clip` reads the file.
- `capture::window`: one frame through Windows.Graphics.Capture, blocking, its own D3D11 device; a topmost window over the target is not in it, a layer drawn into its frame is.

## firewall
- `reach(program, port)` reads the policy without admin; a Block rule wins over an Allow; a rule scoped to a service, package, user, address or interface counts for nothing (a VPN's allow-all must not read as open).
- `allow(program)`: an elevated hidden PowerShell through UAC adds the rule for Private and Domain only, never Public. The path goes in as base64, never into the script's text.

## hidden
- `Hidden::start(exe, env)` (blocking): the program on a desktop of its own (a shared or same-named one may deny the open), from its folder, our environment with `env` over it, in a kill-on-close job: dropping the value or this process's end ends it and what it started. Started suspended until it is in the job.

## journal
- `init` first in `main`. `OURS` lists the workspace crates (a test fails when one is missing). Messages are one line, the profile path scrubbed.

## disk
- `replace` writes every app file (a temp file named from `TEMP`, then a rename). `rename` retries briefly past an antivirus lock, for the update's swap. `stage` for a file written as a stream (`Staged::publish`, removed if dropped).
- `Stored<T>`: missing means the defaults, not JSON moves aside, an object carries `VERSION` and one of another version is never written. `get_mut` marks it dirty and `flush` saves; `try_edit` publishes only what saved. The default has no file and never saves.
- `write_sealed`/`read_sealed`: a JSON file only this Windows user opens (DPAPI: a stored token or sign-in); read is None when the file is missing, damaged or another user's.

## drive
- `Drive` is `model::Cloud` and `CloudAccount` over the user's Drive `appDataFolder` (scope `drive.appdata` and `openid email` for the address; no file of theirs is in reach). Depends on `model` and `disk` only; `shell` never names it, `app` composes it.
- `sign_in` gives the consent page and the wait; the UI opens the page. The browser answers on `127.0.0.1:<port>` (PKCE and a `state`; a request with another `state`, a favicon, is passed over); dropping the wait ends it. A permission the user unticked is `Refused`, and so is a sign-in that names no address; a give-up is checked under the sign-in's lock. The client id is public; Google's token call also wants the client's secret, which a build brings (`IMPULSE_GOOGLE_CLIENT_SECRET`, a repository secret in a release build) and never lives in Git.
- Only the refresh token is kept, sealed with `disk::write_sealed` (this Windows user only); the access token lives in memory and is renewed one call at a time. A 401 renews once; a refused refresh (`invalid_grant`) forgets the sign-in; busy answers (429, 5xx, a rate-limit 403) are retried after `Service::retry_ms`; `storageQuotaExceeded` is `Full`; a call that did not get through is `Offline`.
- A write is one request, its bytes `application/octet-stream`: a new object is multipart (metadata and bytes), a `put` over one PATCHes its bytes (the name stays). Bytes past `ONE_SHOT` (5 MB, Google's bound), or a new object's holding the parts' `BOUNDARY`, go through an upload session instead (opened with a PATCH over an object), one PUT read as it is sent (from its start again on a retry); the session address is used only on the upload host. `open` gives the body unread and unbounded: the reader bounds it. A `put` over an object that is gone makes a new one. An error's detail is the status and Google's reason code, never a body.
- Tests run on a server of their own (`fake.rs`) through `Service`; the real endpoints are `Service::google()`.

## fetch
- `get(url, etag)`: blocking GET for public CDNs only; the WeMod API goes through `wand`'s bridge. https only (plain http to this machine for a test feed, never after an https hop). Body capped at `MAX_BODY` (64 MiB), left unread on a 304 (GitHub's names an encoding with no body) and on a 4xx or 5xx. Fails on a 30 s stall, never on the whole time. An error names the host, never the URL. A socket Windows refuses (WSAEACCES, 10013: a firewall's or antivirus's block) reports `Trouble::NetworkBlocked`. `name_as(domain, agent)` sets a domain's User-Agent once.
- `open`, `range` (exactly the asked bytes as a 206, else an error), `get_bare`. Redirects are followed by hand, 5 at most.
- `guarded` for plugins: https only, every hop passes `allowed(host)`, public addresses only, no proxy, no headers but the user agent; out of scope or past `limit` is an error carrying `Refused`.

## updater
- `check` reads a GitHub-shaped release list; a draft, a non-semver tag or a release without an asset with a SHA-256 `digest` and an https address is dropped, so nothing unverified is offered. Releases carry `Impulse.zip` alone; builds up to 0.8.1 look only for `Impulse.exe` and reach the zip through 0.9.0, the last release with one, while it is among the feed's 30 newest. `newer` never offers a downgrade or the skipped version.
- The feed is the publisher: the digest vouches for the transport, not the feed. Another feed is the user's choice (`update_feed`).
- `download` writes `<exe>.new` after the digest matches; a zip's digest is checked before it is parsed, then its one `Impulse.exe` entry is extracted up to `MAX_BODY`. `swap` renames the running exe to `.old`, then `.new` into place, and puts the old one back on failure. `cleanup` at start; `restart` passes `--restarted <pid>` for `tray::claim`.
- `sections(CHANGELOG.md)`: `## [x.y.z] - YYYY-MM-DD`; a `-pre` shares its release's section.

## pe
- `header`, `export`, `export_slot`, `code`, `version`. `header` and `version` read headers and the one section only: executables can be gigabytes.
