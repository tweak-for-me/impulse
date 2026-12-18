import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

import type { MapPin, MapScene } from '@/api';
import { createCanvas } from './canvas';
import { sceneFrom } from './scene';

const scene = {
    ...(await sceneFrom(new Uint8Array(readFileSync(resolve(__dirname, 'map_scene.wasm'))))),
    frame: vi.fn(),
    setPins: vi.fn(),
    hit: vi.fn(() => -1),
    project: vi.fn((x: number, y: number): [number, number] => [x * 1000, y * 1000]),
    unproject: vi.fn((x: number, y: number): [number, number] => [x / 1000, y / 1000]),
};
vi.mock('@/map/scene', async (original) => ({
    ...(await original<typeof import('./scene')>()),
    loadScene: async () => scene,
}));

const pin = (id: number, x = 0.5, y = 0.5): MapPin => ({
    id,
    at: [x, y],
    name: `pin ${id}`,
    group: 0,
    color: 0xff0000,
    icon: id % 2 ? id : null,
    teleport: false,
});

const data = (pins: MapPin[]): MapScene => ({
    name: 'world',
    background: 0x112233,
    sets: [{ name: 'ground', size: 256, min: 0, max: 4, bounds: null }],
    groups: [],
    pins,
    labels: [{ text: 'town', at: [0.5, 0.5], color: 0xffffff, size: 12, zoom: [0, 9] }],
    regions: [
        {
            name: 'zone',
            color: 0x00ff00,
            thickness: 2,
            zoom: [0, 9],
            outlines: [
                [
                    [0.4, 0.4],
                    [0.6, 0.4],
                    [0.5, 0.6],
                ],
            ],
        },
    ],
});

let frames: FrameRequestCallback[] = [];
let draws: Record<string, number>;
let canvas: HTMLCanvasElement;

const run = (now = 16) => {
    const due = frames;
    frames = [];
    for (const callback of due) callback(now);
};

const fetcher = () => {
    const paths: string[] = [];
    const image = vi.fn((path: string, signal: AbortSignal) => {
        paths.push(path);
        return new Promise<Blob>((_, reject) =>
            signal.addEventListener('abort', () => reject(new Error('aborted'))),
        );
    });
    return { image, paths };
};

beforeEach(() => {
    frames = [];
    draws = {};
    vi.stubGlobal('requestAnimationFrame', (callback: FrameRequestCallback) =>
        frames.push(callback),
    );
    vi.stubGlobal('cancelAnimationFrame', () => {
        frames = [];
    });
    vi.stubGlobal(
        'Path2D',
        class {
            moveTo() {}
            lineTo() {}
            arc() {}
            closePath() {}
        },
    );
    canvas = document.createElement('canvas');
    Object.defineProperty(canvas, 'clientWidth', { value: 800 });
    Object.defineProperty(canvas, 'clientHeight', { value: 600 });
    const ctx = new Proxy(
        {},
        {
            get: (_, name: string) => () => {
                draws[name] = (draws[name] ?? 0) + 1;
            },
            set: () => true,
        },
    );
    canvas.getContext = (() => ctx) as unknown as typeof canvas.getContext;
    scene.frame.mockReset();
    scene.setPins.mockReset();
    scene.hit.mockReset();
    scene.hit.mockReturnValue(-1);
    scene.frame.mockReturnValue({ markers: new Float64Array(0), tiles: new Float64Array(0) });
});

afterEach(() => vi.unstubAllGlobals());

describe('createCanvas', () => {
    it('draws once, then idles until something changes', async () => {
        const { image } = fetcher();
        const map = await createCanvas(canvas, data([pin(1)]), image, vi.fn());
        map.update([pin(1)], new Set(), 0, true, true);
        run();
        expect(scene.frame).toHaveBeenCalledTimes(1);
        expect(draws.fillRect).toBe(1);
        expect(draws.strokeText).toBe(1);
        expect(frames).toHaveLength(0);
        map.zoom(2);
        expect(frames).toHaveLength(1);
        map.destroy();
    });

    it('idles after focusing corners even if the base map changes during a glide', async () => {
        const pins = [pin(0, 0, 0), pin(1, 0, 1), pin(2, 1, 0), pin(3, 1, 1)];
        const world = data(pins);
        world.sets.push({
            name: 'small',
            size: 256,
            min: 0,
            max: 1,
            bounds: [
                [0.2, 0.2],
                [0.8, 0.8],
            ],
        });
        const map = await createCanvas(canvas, world, fetcher().image, vi.fn());
        const marks = new Set<number>();
        map.update(pins, marks, 0, true, false);
        run();
        for (const point of pins) {
            map.focus(point.id);
            map.update(pins, marks, point.id % 2, false, true);
            for (let i = 0; i < 120; i++) run(32 + 16 * (point.id * 120 + i));
            expect(frames).toHaveLength(0);
        }
        expect(scene.setPins).toHaveBeenCalledTimes(2);
        map.destroy();
    });

    it('packs the filtered pins as x, y, found triples', async () => {
        const map = await createCanvas(canvas, data([]), fetcher().image, vi.fn());
        map.update([pin(7, 0.1, 0.2), pin(9, 0.3, 0.4)], new Set([9]), 0, false, false);
        expect(scene.setPins).toHaveBeenLastCalledWith(
            new Float64Array([0.1, 0.2, 0, 0.3, 0.4, 1]),
        );
        map.destroy();
    });

    it('chooses the tile level using physical pixels and each set’s tile size', async () => {
        vi.stubGlobal('devicePixelRatio', 2);
        const world = data([]);
        world.sets.push({ ...world.sets[0]!, size: 512 });
        const map = await createCanvas(canvas, world, fetcher().image, vi.fn());
        run();
        expect(canvas.width).toBe(1600);
        expect(scene.frame.mock.lastCall?.[6]).toBe(2);
        map.update([], new Set(), 1, false, false);
        run();
        expect(scene.frame.mock.lastCall?.[6]).toBe(1);
        map.destroy();
    });

    it('asks only for visible tiles and icons, by relative path', async () => {
        const { image, paths } = fetcher();
        scene.frame.mockReturnValue({
            markers: new Float64Array([0, 400, 300, 1, 0]),
            tiles: new Float64Array([0, 0, 0, 0, 512, 512, 1, 0, 512, 0, 1024, 512]),
        });
        const map = await createCanvas(canvas, data([pin(1)]), image, vi.fn());
        map.update([pin(1)], new Set(), 0, false, false);
        run();
        expect(paths).toContain('icon/1');
        expect(paths.filter((path) => path.startsWith('tile/0/1/'))).toEqual([
            'tile/0/1/0/0',
            'tile/0/1/1/0',
        ]);
        map.destroy();
    });

    it('selects a tapped pin and zooms on a cluster instead', async () => {
        const select = vi.fn();
        const pins = [pin(5), pin(6)];
        scene.frame.mockReturnValue({
            markers: new Float64Array([0, 400, 300, 1, 0, 1, 100, 100, 3, 0]),
            tiles: new Float64Array(0),
        });
        const map = await createCanvas(canvas, data(pins), fetcher().image, select);
        map.update(pins, new Set(), 0, false, false);
        run();
        scene.hit.mockReturnValue(0);
        tapAt(canvas, 400, 300);
        expect(select).toHaveBeenCalledWith(5);
        scene.hit.mockReturnValue(1);
        tapAt(canvas, 100, 100);
        expect(select).toHaveBeenCalledTimes(1);
        expect(frames.length).toBeGreaterThan(0);
        map.destroy();
    });

    it('keeps a manually positioned camera but not a pick across pin edits', async () => {
        const world = data([pin(1, 0.25, 0.6)]);
        const first = await createCanvas(canvas, world, fetcher().image, vi.fn());
        run();
        first.focus(1);
        for (let i = 1; i <= 100; i++) run(16 * i);
        const camera = first.camera();
        expect(camera.following).toBe(false);
        expect(camera.view?.cx).toBeCloseTo(0.25);
        first.destroy();
        const next = await createCanvas(canvas, data([]), fetcher().image, vi.fn(), camera);
        next.player([0.9, 0.1], null, true, null);
        run();
        expect(next.camera()).toEqual(camera);
        next.destroy();
    });

    it('animates a followed player only while it moves', async () => {
        const map = await createCanvas(canvas, data([]), fetcher().image, vi.fn());
        map.update([], new Set(), 0, false, false);
        run();
        map.player([0.5, 0.5], 0, true, null);
        run(32);
        expect(frames).toHaveLength(0);
        map.player([0.52, 0.5], 0, true, null);
        run(48);
        expect(frames).toHaveLength(1);
        for (let at = 0; at < 200 && frames.length; at++) run(64 + at * 16);
        expect(frames).toHaveLength(0);
        map.destroy();
    });

    it('handles 10,000 pins with only the visible markers drawn', async () => {
        const pins = Array.from({ length: 10_000 }, (_, id) =>
            pin(id, (id % 100) / 100, Math.floor(id / 100) / 100),
        );
        const visible = new Float64Array(40 * 5);
        for (let at = 0; at < 40; at++) visible.set([at, 10 + at * 5, 50, 1, 0], at * 5);
        scene.frame.mockReturnValue({ markers: visible, tiles: new Float64Array(0) });
        const map = await createCanvas(canvas, data(pins), fetcher().image, vi.fn());
        map.update(
            pins,
            new Set(pins.map((one) => one.id).filter((id) => id % 3 === 0)),
            0,
            true,
            true,
        );
        expect(scene.setPins.mock.lastCall?.[0]).toHaveLength(30_000);
        run();
        expect(draws.fill).toBe(40);
        map.destroy();
    });

    it('releases frames, requests and listeners on destroy', async () => {
        const { image } = fetcher();
        scene.frame.mockReturnValue({
            markers: new Float64Array(0),
            tiles: new Float64Array([0, 0, 0, 0, 256, 256]),
        });
        const signals: AbortSignal[] = [];
        const map = await createCanvas(
            canvas,
            data([]),
            (path, signal) => {
                signals.push(signal);
                return image(path, signal);
            },
            vi.fn(),
        );
        run();
        expect(signals.length).toBeGreaterThan(0);
        map.destroy();
        expect(signals.every((signal) => signal.aborted)).toBe(true);
        map.update([pin(1)], new Set(), 0, true, true);
        map.zoom(2);
        expect(frames).toHaveLength(0);
        map.destroy();
    });
});

function tapAt(target: HTMLCanvasElement, x: number, y: number) {
    target.getBoundingClientRect = () => ({ left: 0, top: 0 }) as DOMRect;
    target.setPointerCapture = () => {};
    target.releasePointerCapture = () => {};
    for (const type of ['pointerdown', 'pointerup']) {
        const event = new MouseEvent(type, { clientX: x, clientY: y });
        Object.assign(event, { pointerId: 1, pointerType: 'touch' });
        target.dispatchEvent(event);
    }
}
