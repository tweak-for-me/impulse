import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { describe, expect, it } from 'vitest';

import themes from '@/session/demo-theme.json';

const read = (root: string, kinds: RegExp) =>
    (readdirSync(root, { recursive: true }) as string[])
        .filter((path) => kinds.test(path) && !path.endsWith('.test.ts'))
        .map((path) => ({ path, text: readFileSync(join(root, path), 'utf8') }));

const ours = read('src', /\.(vue|ts|css)$/);

describe('the page', () => {
    it('reads only the properties the theme or the kit declares', () => {
        const kit = read('node_modules/@tweak/ui/src', /\.css$/).map((file) => file.text);
        const declared = new Set([
            ...themes.hud.map(([name]) => name),
            ...kit.flatMap((text) =>
                [...text.matchAll(/(--[\w-]+)\s*:/g)].map((match) => match[1]),
            ),
        ]);
        const unknown = ours.flatMap(({ path, text }) =>
            [...text.matchAll(/(?:var|\()\s*(--[\w-]+)/g)]
                .map((match) => match[1] ?? '')
                .filter((name) => !declared.has(name))
                .map((name) => `${path}: ${name}`),
        );
        expect(unknown).toEqual([]);
    });

    // Idle means still: nothing loops, nothing blurs the page behind it.
    it('runs no endless motion and no backdrop', () => {
        const moving = ours.filter(({ text }) =>
            /\binfinite\b|backdrop-(?:blur|filter)/.test(text),
        );
        expect(moving.map(({ path }) => path)).toEqual([]);
    });
});
