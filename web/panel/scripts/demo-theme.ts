// `pnpm demo-theme`: the demo's themes, tweak-theme's presets as the app's bridge sends them (no backdrop), from the
// sibling tweak-ui checkout. Run it again when the theme engine changes.
import { readFileSync, writeFileSync } from 'node:fs';

import { loadTheme } from '../../../../tweak-ui/web/theme/index.ts';

const wasm = readFileSync(
    new URL('../../../../tweak-ui/web/theme/dist/theme.wasm', import.meta.url),
);
const resolve = await loadTheme(wasm);
const THEMES = {
    hud: { extends: 'hud' },
    'hud-light': { extends: 'hud', mode: 'light' },
    web: { extends: 'web' },
    'web-light': { extends: 'web', mode: 'light' },
};
const BACKDROPS = new Set(['--panel-backdrop', '--pop-backdrop', '--bar-backdrop']);

const themes = Object.fromEntries(
    Object.entries(THEMES).map(([key, file]) => [
        key,
        resolve(JSON.stringify({ version: 1, ...file })).map(([name, value]) => [
            name,
            BACKDROPS.has(name) ? 'none' : value,
        ]),
    ]),
);
writeFileSync(
    new URL('../src/session/demo-theme.json', import.meta.url),
    `${JSON.stringify(themes, null, 4)}\n`,
);
