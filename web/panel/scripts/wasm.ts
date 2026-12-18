import { execFileSync } from 'node:child_process';
import { copyFileSync } from 'node:fs';

const artifacts = execFileSync(
    'cargo',
    [
        'rustc',
        '--quiet',
        '--locked',
        '--message-format=json-render-diagnostics',
        '-p',
        'map-scene',
        '--lib',
        '--target',
        'wasm32-unknown-unknown',
        '--',
        '-Copt-level=s',
        '-Cstrip=symbols',
        '-Cdebug-assertions=no',
    ],
    { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] },
);
const wasm = artifacts
    .trim()
    .split('\n')
    .map((line) => JSON.parse(line))
    .find((event) => event.reason === 'compiler-artifact' && event.target.name === 'map_scene')
    ?.filenames.find((path: string) => path.endsWith('.wasm'));
if (!wasm) throw new Error('Missing map-scene WASM artifact');
copyFileSync(wasm, new URL('../src/map/map_scene.wasm', import.meta.url));
