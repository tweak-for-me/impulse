# Remote panel: design brief

A new design for Impulse's remote panel, the phone page that drives the desktop app over the home network. The page
is being rebuilt on Vue and on the shared web UI kit (`@tweak/ui`); this brief is what the design has to hold. Paths
at the end: everything named here can be opened and run on this machine.

## The product

Impulse is a desktop app (Windows, Rust) that runs game trainers: a "trainer" is a list of mods for one game
(unlimited health, movement speed, add gold). The remote panel is its companion: the player scans a QR code in
Impulse's title bar and the phone becomes a control deck, so mods can be switched mid-game without leaving the game.
Typical session: the PC runs the game full screen, the phone sits on the desk or in a hand, the player glances at it,
taps a toggle, drags a slider, goes back to the game. Sessions last hours; the phone's screen stays on.

The page shows only what the app sends and sends commands back; it keeps nothing of its own (no settings, no browser
storage). The app owns every name, list, value and failure message.

## The goal

1. **One look with the desktop.** Today the panel is a glassy, rounded, glowing page that looks like another product
   (`.github/media/remote-panel.webp`). The desktop is flat, square, mono caps, one sharp accent
   (`.github/media/desktop.webp`). The panel should read as the same product on a phone, and it follows the desktop's
   theme live: when the user changes accent, mode or preset on the PC, the phone changes too.
2. **Battery.** The phone drains because of endless CSS animations over `backdrop-blur`. The new design has neither.
3. **Built from the kit.** Every element is a kit component or a composition of them.

## Fixed: the design system

The design system is not up for change in this work. It is shared by the desktop (GPUI), this panel and other apps,
and comes from one theme engine:

- **Theme knobs and presets**: accent, mode, contrast, ground, lift, tint, surface, density, radius, text size, fonts,
  style (`soft` or `hud`), motion. Presets `hud` (the desktop's default) and `web`.
- **Tokens**: every color, stroke, shadow, radius, control height, spacing unit and font is a CSS custom property the
  engine resolves (`--accent-base`, `--text-2`, `--panel-fill`, `--radius-md`, `--control-h-md`, `--unit`...). The
  full list is in tweak-ui's `DESIGN.md`, section "Web kit", "Names".
- **Tones**: `accent`, `neutral`, `success`, `warning`, `danger`, `info`, each with base, hover, fg, ink, soft and edge.
- **Text roles**: `eyebrow`, `meta`, `tag`, `field`, `hint`, `body`, `name`, `label`, `heading`, `lead`, `title`,
  `headline`, `display`, `figure`, `code`. A role carries family, size, weight, case and tracking, so `hud` makes it
  caps and mono where `soft` does not. Text is set by role, never by a px size.
- **Faces**: `panel`, `pop`, `bar` (fill, stroke, shadow); surfaces `flat` and `subtle` for the panel.
- **Motion**: a fade is 120 ms ease-out, a slide 180 ms ease-in-out, nothing else (no springs, bounces, scale pops).
  `reduced` keeps fades and snaps what travels; `none` snaps everything.
- **Icons**: Lucide.

So: no new colors, gradients, glows, blur, sizes, fonts or easing. Name paint by token, not by hex, so the mock
survives any theme. If the design truly needs a value the system lacks (a new token, a new text role), raise it as a
question rather than drawing it in.

## Free: components and layout

- **Layout, navigation and information architecture** of the panel are open: what sits where, what is one tap away,
  what folds, how the library and the trainer relate.
- **Components can be added and changed.** The kit has what the panel needed so far (below); a new component, a new
  variant or prop of an existing one, or a changed one is fine. It lands in the kit, built only from the tokens above,
  usable by any app (no Impulse names inside), and where the desktop kit has the same control it should look and
  behave like that one (the desktop's OFF/ON pair, its stepped slider, hotkey caps). Mark each such addition in the
  deliverable.
- What is not wanted: a one-off element styled by hand inside the panel instead of a kit component.

### The kit today (`@tweak/ui`)

| Component | What it offers |
| --- | --- |
| `Button` | `solid`, `soft`, `outline`, `ghost`, `link`; `sm`, `md`, `lg`; icon-only square; round; full width; loading; any tone |
| `Badge`, `Dot`, `Eyebrow` | a tag or count with icon and tone; a status dot (3 sizes, optional halo); a small caps heading |
| `Icon`, `IconTile` | a Lucide glyph; a glyph on a tinted square or circle (3 sizes) |
| `Switch` | the soft look only, with label and description |
| `Slider` | `bar` or `rail`; 3 thicknesses; discrete ticks; a value bubble while held |
| `Input`, `Select`, `FormField` | one height; password reveal; a select with an optional leading glyph; label, note, error |
| `Collapsible`, `ListRow` | a section that folds; a row with title, icon, selected state |
| `Drawer` | a sheet from the bottom edge, swipe down to close |
| `Modal` | one card over a scrim; can require an answer |
| `Toast`, `Toaster` | tones, optional action, close; bottom right on wide screens, full width on phones |
| `Empty`, `Spinner` | a placeholder with title and text; a spinner (moves only in full motion) |

Not in the kit yet, though today's panel has them: a number stepper (minus, field, plus), the desktop's OFF/ON switch
pair, a cover thumbnail with fallback initials, a swipe-to-pin row, a floating dock, a scrolling chip row.

## Hard constraints

- **No glass or blur, no endless animation** (the "breathing" live dots go), no video, no accent-tinted gradients or
  glows. Nothing moves while the page is idle. Values stream in while the game runs: a value change updates its
  control in place, no flash or pulse.
- **Every theme**: the design must hold in `hud` dark (the default: lime `#C6FF3D`, radius 0, Chakra Petch and
  JetBrains Mono, caps), `web` dark and light (rounded, system font), any accent (an `auto` accent comes from the
  game's art: any hue, sometimes dull or dark), densities `compact` to `spacious`, motion `full` to `none`. If the
  desktop uses `glass`, the panel shows `subtle`.
- **Touch first**: targets at least 44 px, thumb reach on a tall phone, nothing only on hover (hover looks appear only
  on devices that hover). A gesture (swipe) always has a visible button doing the same.
- **Accessible**: every control reachable by keyboard and named for a screen reader; state never by color alone;
  contrast is the kit's job as long as the design paints with its tokens.
- **Plain HTTP on the LAN**: no clipboard, no camera, no install as an app, no notifications. Scanning a QR code
  exists only in the optional Android app (a WebView around this page, which also keeps the screen on and vibrates).
- **Size**: the page ships inside the desktop exe. Fonts are a choice to make (the desktop's own files, or the
  system's); Chinese and Japanese fonts cannot be embedded, those always use the system's.

## Platforms

Phone portrait first (360 to 430 px wide, down to 320), phone landscape, tablet, a desktop browser (the panel also
opens on a second PC or a laptop: use the width). Android Chrome, iOS Safari, Android WebView. Mind the notch and the
gesture bar (safe areas).

## What the panel shows and does

Source of truth: the protocol in `web/panel/src/api.ts`. A design may ask for more data, but note it: each addition is
a protocol change.

### Link

- `connecting`, `open`, `lost`; before the app's first message the page shows a placeholder.
- Pairing refused (the code was used, expired or tried too often): scan again.
- Outdated: Impulse was updated and the page is older; a Reload button.
- Offline: how to connect (open Impulse, phone button, turn phone access on, scan, same network).
- The connection view: the PC's address, the link state, how to pair another device, a line that language and theme
  follow Impulse.

### Library

- Games: name, cover (served once the desktop has shown it, else none: today the initials stand in), favorite, open
  (the one the desktop shows), live (its trainer is on), startable (installed, has a trainer, nothing else running).
- Groups: now playing, favorites, all games; a search by name with the match highlighted; count; no match; empty.
  Libraries run from a handful to a few hundred games.
- Actions per game: open it (shows its trainer, the desktop follows), favorite, start (the game and the trainer),
  stop.

### Run

`idle`, `starting`, `live` (with a session clock from `since`), `stopping`, `failed` (with the reason, worded by the
app). One run at a time, for one game.

### Trainer

- States: no trainer for this game yet; loading; failed to download (with the reason); ready.
- Ready: sections in the app's order (a `Pinned` section first when the user pinned mods; a mod then shows in both),
  each with its name and mods; a search over mod names that opens every section with a match.
- A mod: name, an optional description (a line or two), optional instructions (a warning to read before use, e.g.
  "Open the inventory first"), pinned or not, and one control:
  - **toggle**: on or off;
  - **button**: a one-shot action (add 1000 gold);
  - **number**: min and max (either may be absent), step; some are staged and sent with an Apply button, the rest
    apply at once;
  - **slider**: min, max, step, the value also typed in a field;
  - **selection**: a list of worded options (can be empty);
  - **none**: just the name, nothing to set.
- Controls work only while the run is live. Otherwise they show, locked, with a hint to start the game.
- Per section today: how many mods, how many of its toggles are on.

### Collections, reset, pins

- **Collection**: the mods that are on now, saved under a name (a dialog asks for it); applied in one tap (live
  only); deleted. Each has an icon name from the desktop (e.g. `skull`), unused by the panel today.
- **Reset**: turns every mod off. Destructive in effect, today it fires at once.
- **Pin**: moves a mod into the Pinned section (today a swipe left, or the pin button).

### Notes

The app's refusals and failures, already worded, shown briefly. Toasts.

## Text

- The panel's own captions are strings with ids (`panel-*` in `locales/en.ftl`); everything else arrives worded from
  the app. Draw with the real English captions; a new or changed caption gets an id and its English text in the
  deliverable.
- 17 languages: Latin, Cyrillic, Chinese (simplified and traditional), Japanese, Korean, Hindi (Devanagari), Thai. No
  right-to-left. German and Russian run 30 to 40% longer than English; game and mod names can be long and all caps.
  Numbers and the clock follow the language.

## States to draw

- Connecting, offline, refused, outdated, no game open.
- Trainer: none, loading, failed, ready while idle (locked), starting, live, stopping, failed start with its reason.
- Ready: sections open and folded, the Pinned section, a mod with description, one with instructions, each control kind
  (enabled, locked, a slider held, a staged number waiting for Apply, a selection open, a selection with no options),
  a search with matches and with none.
- Collections: none, a few, many, long names; the naming dialog.
- Library: the groups, a long list, missing covers, search, no match, empty.
- Connection view; one toast and three at once; the link lost mid-session.
- A German and a Japanese screen; the main screen in `hud` dark, `web` light and a dull accent.

## Open questions for you

- Navigation: today a floating dock (auto-hides on scroll) with side drawers; the kit's drawer is a bottom sheet.
- The toggle: the soft switch, or the desktop's OFF/ON pair (a kit addition).
- Pins: keep the swipe?
- Hotkeys: the desktop shows each mod's keys (F1, NUM 4); the panel does not get them today. Worth asking for?
- A session summary like the desktop's (clock, active mods)?
- Reset and deleting a collection: confirm, undo through a toast, or neither?
- Wide screens: two columns, the library beside the trainer?
- Fonts: the desktop's files, or the system's.

## Deliverables

Any format (HTML, Figma, images) as long as it covers:

1. Frames for the states above at 390 x 844, plus the main screen wide (tablet or desktop).
2. A map from each element to a kit component and its props, or "new" / "changed" with what it needs.
3. New or changed captions with ids and English text.
4. Motion notes: what fades, what slides, nothing else.
5. Answers or proposals for the open questions, and any protocol additions the design relies on.

## Where things are

Impulse (`/Users/kitbyte/repos/self/pet/impulse`):

- `.github/media/desktop.webp`: the desktop, the look to match; `.github/media/remote-panel.webp`: today's panel.
- `web/panel/src`: today's panel (Preact): behavior reference, not the look. `app/` the frame, `library/` the games,
  `trainer/` sections, mods and controls.
- `web/panel/src/api.ts`: the protocol (generated from `crates/client/src/api.rs`).
- `web/panel/src/session/demo.ts`: sample data. Run it: `pnpm --dir web/panel install`, then
  `pnpm --dir web/panel dev` and open the printed address with `/?demo` (`/?demo=de` for German, `/?demo=ja`).
- `locales/en.ftl`: every caption (the panel's start at `panel-brand`); `locales/*.ftl` the other languages,
  `locales/languages.json` their scripts and fonts.
- `.claude/rules/panel.md`: the panel's rules; `web/panel/PLAN.md`: the migration plan.

tweak-ui, the design system and kits (`/Users/kitbyte/repos/self/pet/tweak-ui`, branch `feat/web-kit`):

- `DESIGN.md`: sections "Theme file" and "Knobs" (what a theme can do), "Tokens", "Motion", "Web kit" (the names).
- `theme/presets/hud.json`: the desktop's default preset; the `web` preset is the kit's defaults,
  `web/ui/src/theme.generated.css` (dark and light values).
- `web/ui/src/components`: the web kit's components; `web/ui/src/{tokens,type,motion,base}.css`: how tokens, text
  roles, motion and tones reach Tailwind classes.
- `web/gallery`: the web kit's Storybook, every component with a toolbar for preset, mode, accent, surface, density
  and motion. Run: `pnpm --dir web/gallery dev`, open `http://localhost:6006`.
- The desktop kit's own gallery (GPUI, the same design system on the desktop, its OFF/ON switch, stepped slider,
  hotkey caps): `cargo run` in the repository root (the first build takes a few minutes).
- `.claude/rules/web.md`: the web kit's rules.
