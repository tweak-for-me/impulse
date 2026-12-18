---
paths:
  - "web/panel/**"
---

# panel

The remote panel: a Vue page `remote` embeds from `web/panel/dist`, on tweak-ui's web kit (`@tweak/ui`, by `file:` from the sibling checkout). It shows what the app sends and sends commands; it keeps nothing.

## Invariants
- `src/session/` is the only code that talks to the server. `app/` composes; a feature (`library/`, `trainer/`, `map/`) reaches only `shared`, `session` and `i18n`.
- Generated, never edited by hand: `src/api.ts` (`IMPULSE_BLESS=1 cargo test -p client api`), `src/app/ui/beat.ts` and `public/favicon.ico` (`IMPULSE_BLESS=1 cargo test -p checks brand_files`).
- Everything shown comes from the app, worded (names, options, why a game cannot start, failures). The panel's own captions are `t('panel-...')` with a literal id; `checks` finds literal text in templates and the kit's copy props.
- The look is the theme view: no color, size or font of our own; every `var(--x)` is the theme's or the kit's (`app/contract.test.ts`).
- Controls are the kit's; a missing look is a kit prop, never a dressed `div` or a raw `button`. A dialog is `TwModal`; `TwDrawer` only for the phone's library.
- No browser storage: the page comes with the theme on its root (`remote`). Favorites, pins, collections and RESET are commands; the app owns them.
- Commands go only over an open link to an app of this protocol: the link opens with its socket's hello, and `send` drops the rest; one on a trainer names the sheet of the view it acts on, and values show only for the view they name. Controls act only while `isLive`; a child's only once its values say it does not wait.
- Idle is still: no endless animation, no backdrop, no timer but the session clock while a run is live.
- Only a visible Map watches the PC. A new scene invalidates pin handles and reads, a new base clears the local camera and filters, a new run invalidates confirmations. Mods loads neither the renderer nor WASM.
- Use `WindowList` for long lists. Flatten expanded groups before mounting. Key each occurrence separately, keep drafts by sheet and cheat, and recycle slots only for stateless content. Include enabled keyboard neighbors across gaps. In a 390 x 844 test, the library needed at most 20 mounted game rows for 2,000 games.
- pnpm only; `pnpm verify` (types, lint, build size limits, tests) passes.

## Traps
- `dist` is embedded at compile time: a new build shows after the next cargo build.
- The kit is a copy in `node_modules`: a kit edit shows after `pnpm install` here.
- Plain HTTP on the LAN: secure-context APIs (`crypto.subtle`, the clipboard) are missing, and a browser has no camera (the Android app scans).
- The cookie is `HttpOnly`: the page never sees it; a socket that never opens may mean not paired or not reachable.

## Decisions
- Two layouts by `useWide` (900 px): the phone's (bottom bar, library drawer, one column, no hotkey caps: the keys are pressed elsewhere) and the wide one (library sidebar, cards, two columns from 1280 px).
- `pnpm dev` plays the app (`/?demo`, `demo.ts`) and answers commands locally.
