import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, it, vi } from 'vitest';

import { loadScene, MARKER_STRIDE, TILE_STRIDE } from './scene.ts';

vi.mock('./map_scene.wasm?url', () => ({ default: 'map_scene.wasm' }));

const built = resolve(__dirname, 'map_scene.wasm');

function serve() {
    const bytes = readFileSync(built);
    vi.stubGlobal(
        'fetch',
        vi.fn(async () => ({
            ok: true,
            status: 200,
            arrayBuffer: async () =>
                bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength),
        })),
    );
}

/** Dense blobs, a grid, overlapping copies and scattered pins: `x, y, found` triples. */
function pins(count: number): Float64Array {
    const triples = new Float64Array(count * 3);
    for (let i = 0; i < count; i++) {
        const [x, y] =
            i % 4 === 0
                ? [0.3 + (i % 97) * 1e-5, 0.3 + (i % 89) * 1e-5]
                : i % 4 === 1
                  ? [(i % 100) / 100, (Math.floor(i / 100) % 100) / 100]
                  : i % 4 === 2
                    ? [0.5, 0.5]
                    : [
                          ((Math.imul(i, 2_654_435_761) >>> 0) % 10000) / 10000,
                          ((i * 40503) % 10000) / 10000,
                      ];
        triples.set([x, y, i % 3 === 0 ? 1 : 0], i * 3);
    }
    return triples;
}

describe('the map scene over WASM', () => {
    it('groups 10,000 pins and lists bounded, whole tuples', async () => {
        serve();
        const scene = await loadScene();
        scene.setPins(pins(10_000));
        const far = scene.frame(0.5, 0.5, 1024, 0, 800, 600, 2, false);
        expect(far.markers.length % MARKER_STRIDE).toBe(0);
        expect(far.markers.length / MARKER_STRIDE).toBe(294);
        let represented = 0;
        for (let i = 3; i < far.markers.length; i += MARKER_STRIDE) represented += far.markers[i]!;
        expect(represented).toBe(7742);
        expect(far.tiles.length / TILE_STRIDE).toBe(16);
        const near = scene.frame(0.5, 0.5, 1e7, 0.3, 800, 600, 2, true);
        expect(near.markers.length / MARKER_STRIDE).toBeLessThanOrEqual(10_000);
        for (let at = 0; at < near.markers.length; at += MARKER_STRIDE) {
            expect(near.markers[at + 3]).toBe(1);
            expect([0, 1]).toContain(near.markers[at + 4]);
        }
    });

    it('keeps a group when the camera pans', async () => {
        serve();
        const scene = await loadScene();
        scene.setPins(pins(10_000));
        const counts = (frame: { markers: Float64Array }) => {
            const byPin = new Map<number, number>();
            for (let at = 0; at < frame.markers.length; at += MARKER_STRIDE) {
                byPin.set(frame.markers[at] ?? -1, frame.markers[at + 3] ?? 0);
            }
            return byPin;
        };
        const before = counts(scene.frame(0.5, 0.5, 4096, 0, 800, 600, 3, false));
        const after = counts(scene.frame(0.5 + 37 / 4096, 0.5, 4096, 0, 800, 600, 3, false));
        expect(after.size).toBeGreaterThan(0);
        for (const [pin, count] of after) {
            if (before.has(pin)) expect(before.get(pin)).toBe(count);
        }
    });

    it('hits the pin that was drawn, by filtered index', async () => {
        serve();
        const scene = await loadScene();
        scene.setPins(new Float64Array([0.5, 0.5, 0, 0.6, 0.5, 1]));
        const { markers } = scene.frame(0.5, 0.5, 1000, 0, 400, 400, 0, false);
        expect(markers.length / MARKER_STRIDE).toBe(2);
        // The second pin's tip is at (300, 200); its head 19.5 px above.
        expect(scene.hit(303, 182)).toBe(1);
        expect(scene.hit(250, 200)).toBe(-1);
    });

    it('projects and unprojects a turned view both ways', async () => {
        serve();
        const scene = await loadScene();
        scene.frame(0.3, 0.6, 5000, 1.1, 800, 600, 2, false);
        const [x, y] = scene.unproject(123, 456);
        const [px, py] = scene.project(x, y);
        expect(px).toBeCloseTo(123, 6);
        expect(py).toBeCloseTo(456, 6);
        const [mx, my] = scene.unproject(400, 300);
        expect(mx).toBeCloseTo(0.3, 12);
        expect(my).toBeCloseTo(0.6, 12);
    });

    it('lays seamless tiles and bounds what it lists', async () => {
        serve();
        const scene = await loadScene();
        const { tiles } = scene.frame(0.5, 0.5, 1024, 0, 800, 600, 2, false);
        const at = (column: number, row: number) => {
            for (let i = 0; i < tiles.length; i += TILE_STRIDE) {
                if (tiles[i] === column && tiles[i + 1] === row) return tiles.slice(i, i + 6);
            }
            throw new Error('missing tile');
        };
        expect(at(1, 1)[4]).toBe(at(2, 1)[2]);
        expect(at(1, 1)[5]).toBe(at(1, 2)[3]);
        const huge = scene.frame(0.5, 0.5, 1e12, 0, 16384, 16384, 24, false);
        expect(huge.tiles.length / TILE_STRIDE).toBeLessThanOrEqual(4096);
    });

    it('keeps scenes apart and refuses more pins than it holds', async () => {
        serve();
        const [one, two] = await Promise.all([loadScene(), loadScene()]);
        one.setPins(new Float64Array([0.5, 0.5, 0]));
        expect(one.frame(0.5, 0.5, 1000, 0, 400, 400, 0, false).markers.length).toBe(MARKER_STRIDE);
        expect(two.frame(0.5, 0.5, 1000, 0, 400, 400, 0, false).markers.length).toBe(0);
        expect(() => one.setPins(new Float64Array((1 << 18) * 3 + 3))).toThrow(RangeError);
    });
});

describe('loadScene', () => {
    it('reports a module that did not load', async () => {
        vi.stubGlobal(
            'fetch',
            vi.fn(async () => ({ ok: false, status: 404 })),
        );
        await expect(loadScene()).rejects.toThrow('404');
    });
});
