import { fileURLToPath, URL } from 'node:url';
import tailwindcss from '@tailwindcss/vite';
import { tweakUi } from '@tweak/ui/vite';
import vue from '@vitejs/plugin-vue';
import { defineConfig, type Plugin } from 'vite';

import { panelLocales } from './locales.ts';

/** The page loads over Wi-Fi on every pairing, and the exe carries it: a build over these fails. Fonts apart: one
 *  loads only once its theme and its script show. */
const BUDGET = { code: 500 * 1024, fonts: 160 * 1024, map: 128 * 1024 };

function budget(): Plugin {
    return {
        name: 'panel-budget',
        apply: 'build',
        generateBundle(_, bundle) {
            const size = { code: 0, fonts: 0, map: 0 };
            const initial = new Set<string>();
            function visit(name: string) {
                const file = bundle[name];
                if (file?.type !== 'chunk' || initial.has(name)) return;
                initial.add(name);
                for (const id of file.moduleIds) {
                    if (id.replaceAll('\\', '/').includes('/src/map/'))
                        throw new Error('Map must load on demand');
                }
                file.imports.forEach(visit);
            }
            for (const file of Object.values(bundle)) {
                if (file.type === 'chunk' && file.isEntry) visit(file.fileName);
            }
            const lazy = new Set<string>();
            for (const file of Object.values(bundle)) {
                if (file.type !== 'chunk') continue;
                const group = initial.has(file.fileName) ? initial : lazy;
                group.add(file.fileName);
                for (const css of file.viteMetadata?.importedCss ?? []) group.add(css);
            }
            for (const file of Object.values(bundle)) {
                const bytes = Buffer.byteLength(file.type === 'chunk' ? file.code : file.source);
                const name = file.fileName;
                if (name.endsWith('.woff2')) size.fonts += bytes;
                else if (name.endsWith('.wasm') || (lazy.has(name) && !initial.has(name)))
                    size.map += bytes;
                else size.code += bytes;
            }
            for (const part of ['code', 'fonts', 'map'] as const) {
                if (size[part] > BUDGET[part])
                    this.error(
                        `the panel's ${part} is ${size[part]} bytes, over its ${BUDGET[part]}`,
                    );
            }
        },
    };
}

export default defineConfig({
    plugins: [vue(), tailwindcss(), tweakUi({ sources: ['src'] }), panelLocales(), budget()],
    base: './',
    resolve: {
        alias: [{ find: '@', replacement: fileURLToPath(new URL('./src', import.meta.url)) }],
    },
    server: { host: '127.0.0.1', port: 4173, strictPort: true },
    build: { outDir: 'dist', assetsDir: 'assets', target: 'es2022', sourcemap: false },
});
