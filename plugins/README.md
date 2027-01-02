# Write an Impulse plugin

A plugin adds to Impulse or takes the place of a part of it: a panel, a full-screen home, a theme, maps, a search for cheat tables, a rule. It is a folder with a `manifest.json`, most often a `main.js`, and whatever pictures, tables and texts it brings. There is no build step.

- [`plugin.d.ts`](plugin.d.ts) is the whole contract: every message, widget, operation and request, as types. Your editor completes and checks `main.js` with it.
- [INDEX.md](INDEX.md) tells how to publish, alone or in a repository of plugins.
- [impulse-plugins](https://github.com/tweak-for-me/impulse-plugins) has real ones to learn from: a home for a TV, boss timers, maps.

## The first one

A panel on the game's page that says what game it is and marks it as a favorite. `manifest.json`:

```json
{
  "api": 2,
  "id": "my-favorite",
  "name": "My favorite",
  "version": "1.0.0",
  "locales": ["en"],
  "module": "main.js",
  "permissions": ["read.game", "write.favorite"],
  "contributes": [
    { "id": "favorite", "slot": "panel", "title": "Favorite", "inputs": [] }
  ]
}
```

`main.js`:

```js
// @ts-check
/// <reference path="plugin.d.ts" />

/** @type {Impulse.Main} */
function main({ call }) {
  const { message } = call.input
  if (message.kind === 'action' && message.id === 'star') {
    return { operations: [{ kind: 'set-favorite', game: message.value, on: true }] }
  }
  return {
    view: {
      kind: 'column',
      children: [
        { kind: 'stat', label: 'Mods', value: { path: 'game.mods' } },
        { kind: 'button', label: 'Favorite', icon: 'star', action: 'star', value: { path: 'game.game' }, disabled: { path: 'game.favorite' } },
      ],
    },
  }
}
```

In Impulse open **Settings > Plugins > For authors** and choose **Watch a folder**. You approve what the plugin may do, then every save shows at once, for this session. Its log is there too, with the line of each mistake. **Check a plugin** reads a folder or a `.zip` without running it and lists what is wrong.

## The manifest

`id` never changes: settings, storage and updates go by it. It is up to 25 lowercase letters, digits and hyphens. `version` is semantic (`1.2.0`); an update is a greater one.

The rest fills the plugin's page, and none of it is required. Texts are plain, addresses are https:

```json
{
  "author": "ashgrove",
  "author_url": "https://github.com/ashgrove",
  "description": "Mark the game you look at as a favorite",
  "icon": "icon.svg",
  "license": "MIT",
  "source": "https://github.com/ashgrove/my-favorite",
  "support": ["https://github.com/ashgrove/my-favorite/issues"],
  "impulse": "0.19.0",
  "systems": ["windows", "linux"]
}
```

- `description` is one line of at most 160 characters. Each row of `contributes`, `looks` and `styles` may have its own.
- `icon` is a square .png, .jpg, .webp or .svg up to 512 KB.
- `impulse` is the oldest version it works with. `systems` names where it works, `linux` being Impulse under Wine or Proton; leave it out when that is everywhere.
- `README.md` and `CHANGELOG.md` beside the manifest are its page and its history, up to 256 KB each. Give each version a heading in the changelog (`## 1.2.0`), the newest first. HTML is not read.
- `assets/` holds its files: png, jpg, webp, svg, wgsl, ct, json and txt, at most 512 of 16 MB each and 64 MB together.

`settings` are fields Impulse draws on the plugin's page and hands to every call, as `settings.<id>`. `label` and `hint` name messages of `locales/<language>.ftl`:

```json
{ "settings": [
  { "id": "speed", "kind": "number", "min": 1, "max": 10, "step": 1, "default": 5, "label": "speed" },
  { "id": "key", "kind": "text", "max_length": 64, "default": "", "label": "key", "required": true }
] }
```

The kinds are `switch`, `number`, `text` and `choice`. Impulse asks for a `required` text after the install.

## What it can add

Each row of `contributes` has an `id`, a `slot` and a `title`.

| `slot` | What it is |
| --- | --- |
| `panel` | A panel on the game's page |
| `info` | A page beside the game's mods, made anew for each game. Needs `read.game` |
| `settings` | A page of its own in the settings |
| `status` | A short line in the status bar |
| `dock` | A window in the overlay. Hidden until the user places it |
| `home` | The full-screen home. The user chooses it in place of the window |
| `session` | The session's card, in place of Impulse's |
| `menu`, `command` | A named action, in the menu or in the search. Commands get hotkeys |
| `search` | Rows of the search everywhere |
| `automation` | Hears events and answers with operations. Nothing to see |
| `background` | A job from every minute to once a day. Needs `background` |
| `tables` | A search for cheat tables |
| `autofind` | Decides when a pin counts as found |

Beside `contributes`, a manifest may bring `looks` (themes), `styles` (pins), `tables` and, with `"kind": "maps"`, a source of maps. A plugin of only looks, styles and tables has no `module`.

## How a call goes

Impulse calls `main` with a message and takes one answer. Every call starts afresh: nothing is left in memory but `state`, which each screen has of its own, and the plugin's storage. There are no promises, timers, modules or `eval`, and no files, games or accounts to reach.

- An answer's `view` stands until another answer brings a new one. What it reads (`{ path: 'game.name' }`) Impulse follows by itself, so a changed value costs no call. Draw with paths, and answer messages only when something happens.
- `operations` ask Impulse to do something, each behind its permission. They name the state you want, so one sent twice changes nothing. Never show one as done: show the topic it changes.
- A screen's call may take a second and has no network. For a page or a download answer `work: { id, input }`. Impulse then calls you with `{ kind: 'work' }`, which has the network and up to a minute, and hands what it returned to the screen as `{ kind: 'done' }`.
- A regular expression over a large text is the slowest thing a script can do. Find the place with `indexOf`, `split` or `includes`, and match only there.
- A view may look through 2,000,000 rows in one go with `has` and `tally`, its list filters included. What it would read past that is missing.
- `storage` keeps up to 2 MB in 1024 keys between starts. Views read it as `state.<key>`. Keep no secrets there.
- An error is shown where the view was, with a way to try again. Five in a row stop the plugin.

### Permissions

| | |
| --- | --- |
| `read.run`, `read.game`, `read.games`, `read.sheet`, `read.values`, `read.map`, `read.player`, `read.settings` | The topic of that name, in views and in `call.input.topics` |
| `event.run.live`, `event.run.ended`, `event.pin.found` | That event, for an `automation` |
| `write.favorite` | `set-favorite` |
| `write.selection` | `select-game`, `look-again`, `desktop` |
| `write.run` | `play`: starts the game, with the questions Impulse asks |
| `write.collection`, `write.value` | `set-collection`, `set-value` in a running game |
| `write.found` | `set-found` |
| `write.setting` | `set-setting` |
| `storage` | Keeps its own data |
| `background` | Runs on a schedule |

Ask for what you use: the user sees each before the install, and an update that asks for more waits for a new approval. `hosts` names the sites it fetches from (`api.example.com`, or `*.example.com` for all below it), over https alone. `links` names the sites its texts may open. With `inputs` a contribution's script gets only those topics, and with `[]` none: its view still reads them all, and the calls are lighter.

## Examples

Real ones are in [impulse-plugins](https://github.com/tweak-for-me/impulse-plugins). These are the smallest that work.

**A full-screen home.** `large` is for a sofa or a handheld: a controller and the arrows move between tiles, and `hints` say what its buttons do.

```json
{
  "api": 2, "id": "shelf", "name": "Shelf", "version": "1.0.0", "locales": ["en"], "module": "main.js",
  "permissions": ["read.games", "write.run"],
  "contributes": [{ "id": "home", "slot": "home", "title": "Shelf", "inputs": [] }]
}
```

```js
function main({ call }) {
  const { message } = call.input
  if (message.kind === 'action') return { operations: [{ kind: 'play', game: message.row }] }
  return {
    view: {
      kind: 'column', large: true, focus: 'games', height: 'fill', pad: 'wide',
      hints: [{ button: 'a', label: 'Play' }],
      children: [{
        kind: 'grid', key: 'games', height: 'fill', items: { path: 'games' }, id: 'game', action: 'play', least: 150,
        sort: { by: 'played.at', down: true },
        tile: { kind: 'tile', title: { path: 'row.name' }, picture: { path: 'row.cover' } },
        empty: 'No games yet',
      }],
    },
  }
}
```

**A rule.** It turns on the collection named Session when the mods go live.

```json
{
  "api": 2, "id": "session-on", "name": "Session on", "version": "1.0.0", "locales": ["en"], "module": "main.js",
  "permissions": ["read.sheet", "write.collection", "event.run.live"],
  "contributes": [{ "id": "live", "slot": "automation", "title": "Turn the session on" }]
}
```

```js
function main({ call }) {
  const { message, topics } = call.input
  // The game on the screen may be another than the one that went live.
  if (message.kind !== 'event' || topics.sheet?.run !== message.data.run) return {}
  const found = topics.sheet.collections.find(one => one.name === 'Session')
  return found ? { operations: [{ kind: 'set-collection', run: message.data.run, collection: found.collection, on: true }] } : {}
}
```

**A theme.** `patch` takes the keys of a theme file, over the look it `extends`. Its picture is 16:10; without one Impulse draws a small page in its colors. A look can also bring a `background` picture and `layers` of its own light and weather, drawn by shaders you write as text: [Drawing a look](SHADERS.md).

```json
{
  "api": 2, "id": "late-hours", "name": "Late hours", "version": "1.0.0", "locales": ["en"],
  "looks": [{ "id": "amber", "title": "Amber", "description": "Warmer after midnight", "patch": { "extends": "hud", "accent": "#E8A04C" } }]
}
```

**Pins.** A style can bring a `body` (a WGSL distance function) and `marks` (plain SVG by role) together or separately. See [Bodies and marks](SHADERS.md#bodies-and-marks) for a complete example. `design` is the fallback where custom art cannot be drawn. Without it the marks are round. The shapes are `Round`, `Flag`, `Icon` and `Diamond`, the solids `Medal`, `Beacon` and `Chevrons`. Colors are RGB numbers.

```json
{
  "api": 2, "id": "trail-pins", "name": "Trail pins", "version": "1.0.0", "locales": ["en"],
  "styles": [{ "id": "trail", "title": "Trail", "design": { "normal": "Diamond", "tracked": "Round", "aimed": "Icon", "solid": "Beacon", "body_percent": 75, "tint": 4573402 } }]
}
```

**Tables in a plugin.** Each is a `.ct` in `assets/`. They are offered where the user looks for a table of that game, and imported like any other.

```json
{ "tables": [{ "title": "Hollow Knight, all versions", "game": "Hollow Knight", "file": "assets/hollow-knight.ct", "version": "1.5", "author": "ashgrove" }] }
```

Only bring tables you made or may share.

## Answers of its own kind

Three kinds of call have their own input and answer, not a message:

- **`tables`** names two or three `sites` in its row, each `{ "id", "host", "title" }`, and Impulse asks for each by itself. A site that lets programs in slowly has a `pace` too, `{ "requests": 3, "seconds": 10 }`: a request over it waits its turn. The input is `{ site, query, group, cursor, limit }`. Answer `{ rows, next, partial, going }`: without a `group`, pages `{ title, page }`; with one, its files `{ name, url, member }`, `member` being the path inside an archive. `next` is read when the user asks for more, or at once when nothing is found yet or you say `going`: a search that takes many pages answers after each, so its finds show early and can be stopped. A row may also say `author`, `version`, `date` (`2027-01-31`), `games` and `size`. When the site refuses, say so with `{ status: 'closed', page }` or `{ status: 'busy', retry_after }` in seconds or `{ status: 'unavailable' }`. Obey its `robots.txt`, and never work around a refusal, a limit or a challenge. Impulse downloads a file only after the user confirms it.
- **`autofind`** gets `{ observations }`, at most 128 of `{ category, group, metres, exact, within, elapsed_ms }`, and returns a verdict for each in order: `{ kind: 'native' }`, `{ kind: 'find' }`, `{ kind: 'skip' }` or `{ kind: 'when', within, dwell_ms }`. It has under 100 ms and no services; late, Impulse decides by itself. `within` never goes past the user's own.
- **A source of maps** answers `call.kind` of `titles`, `maps` (`call.title`) and `map` (`call.map`) with the [wire's types](../crates/sdk/src/wire.rs). Keep the ids of maps, groups and pins for good: the user's progress is kept by them.

## Rust and other WebAssembly

Build a core module for `wasm32-unknown-unknown` and name it in `module`. With the [SDK](../crates/sdk/src/guest.rs) implement `Provider` and use `export!`; the [test guest](../crates/plugins/tests/guest/src/lib.rs) is a whole one. For another language follow the [ABI](../crates/plugins/quickjs/README.md#abi). The messages and answers are those of `plugin.d.ts`.

## When it goes wrong

A plugin that breaks Impulse is off after two bad starts, and `Impulse.exe --no-plugins` starts without any. Nothing a plugin does reaches the PC, the game's memory or the user's account: what it may do is this page.
