---
paths:
  - "web/panel/**"
---

# panel

The remote panel: a Vue page `remote` embeds from `web/panel/dist`, on tweak-ui's web kit (`@tweak/ui`, by `file:` from the sibling checkout). It shows what the app sends and sends commands; it keeps nothing.

## Surface
- `src/api.ts`: the protocol, generated from `client::api` (`IMPULSE_BLESS=1 cargo test -p client api`); never edited by hand.
- `src/app/ui/beat.ts` (the top bar's pulse, `Brand`) and `public/favicon.ico`: made from `crates/logo` (`IMPULSE_BLESS=1 cargo test -p checks brand_files`); never edited by hand.
- `src/session/`: the only code that talks to the server. `connect` pairs with the address's `#code`, then keeps one socket to `/ws`; `useSession()` (the newest of each view, read only), `send`, `coverOf` (`/art/<game>`); `state.ts` derives `valuesOf`, `waitsOf`, `isLive`, `isOutdated`, `isRunning`. `demo.ts` plays the app in `pnpm dev` (`/?demo`, `/?demo=fr`, `&theme=web`, `&mode=light`, `&run=live`) and answers commands (`answerLocally`); its theme is `demo-theme.json` (`pnpm demo-theme`, the kit's presets through `@tweak/theme`).
- `src/i18n/`: `useT()`, captions from the `panel-*` share of the root `locales/<tag>.ftl` (`virtual:panel-locales`, cut at build by `locales.ts`) in the language the `Locale` view names, behind its override layers, English until it arrives; `useLanguage()`, the tag numbers follow; `scripted`, the theme's fonts with the script's faces after their first.
- Feature folders: `app/` (the frame: bars, connection dialog, placeholders, notes), `library/` (the games, the open game's header, run and favorite), `trainer/` (sections, rows, the controls, collections), `shared/` (the match mark, the confirm dialog, `useDialogs` for one open at a time, `useWide`, haptics, `shell.ts`: the Android app's bridge, `inShell`, `scan`, `keepAwake`, `paintBars`, and its Back through the kit's `dismissTop`), `fonts/` (the desktop's faces the HUD theme names, cut to woff2). `app` composes; a feature reaches only `shared`, `session` and `i18n`.
- Two layouts by `useWide` (900 px): the phone's (bottom bar, library drawer, one column, no hotkey caps: the keys are pressed elsewhere) and the wide one (library sidebar, session and run in the game's header, sections in cards, no bottom bar; two columns from `useTwoColumns`, 1280 px). A dialog is the kit's `TwModal`: a bottom sheet narrower than 640 px (the kit's), a card wider.

## Rules
- Everything shown comes from the app: names, sections, options, why a game cannot start, hotkey caps and failures arrive worded. The panel's own captions are `t('id')` with a literal `panel-*` id; `checks` matches them to `locales/en.ftl` and finds literal text in templates and in the kit's copy props (rules: `i18n.md`).
- The look is the theme view: `applyTheme` writes its properties, `data-mode`, `data-motion`, `data-pick`. No color, size or font of our own (the files in `fonts/` only serve families the theme names); every `var(--x)` is the theme's or the kit's (`app/contract.test.ts`).
- Controls are the kit's; a missing look is a kit prop, never a dressed `div` or a raw `button`. A dialog is `TwModal`, never a hand-made sheet; `TwDrawer` only for a phone's own sheet (the library).
- No browser storage: the page comes with the theme already on its root (`remote`). Favorites, pins, collections and RESET are commands; the app owns them.
- In the Android app (`android.md`) the offline and refused placeholders offer Scan; a browser has no camera over HTTP. `App` keeps its screen on while `isLive` and gives it the bar face for the system bars.
- Commands go only over an open link to an app of this protocol (`online`). A command names the sheet of the trainer view it acts on, the one a question was asked over too; a refusal comes back as a note. Values show only for the trainer view they name. Controls act only while `isLive`; a child's only once its values say it does not wait; a control shows its own draft until the app echoes it (`useDraft`).
- Idle is still: no endless animation, no backdrop (the test above), no timer but the session clock while a run is live.
- pnpm only. `pnpm verify` is types, lint, the build (code over 500 KB raw or fonts over 160 KB fail) and the tests; CI runs it, `scripts\check.ps1` too once installed. Source files stay under 500 lines (`checks`).

## Traps
- `dist` is embedded at compile time: a new build shows after the next cargo build (`remote`'s build script watches the folder).
- The kit is a copy in `node_modules`: a kit edit shows after `pnpm install` here.
- Plain HTTP on the LAN: secure-context APIs (`crypto.subtle`, the clipboard) are missing. The cookie is `HttpOnly`: the page never sees it, and a socket that never opens may mean not paired or not reachable.
