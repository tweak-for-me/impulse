import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, it } from 'vitest';

import type { MapSet } from '@/api';
import { sceneFrom } from '../scene';
import { apart, arc, covers, Proj } from './camera';

const scene = await sceneFrom(
    new Uint8Array(readFileSync(resolve(__dirname, '../map_scene.wasm'))),
);

const set: MapSet = { name: 'ground', size: 256, min: 1, max: 5, bounds: null };

describe('camera', () => {
    it('projects and unprojects the same point at any turn', () => {
        for (const angle of [0, 0.7, -2.4, Math.PI]) {
            const view = { cx: 0.4, cy: 0.6, span: 5000, angle };
            const proj = new Proj(scene, view, 800, 600);
            scene.frame(view.cx, view.cy, view.span, angle, 800, 600, 3, false);
            proj.to(0.43, 0.58);
            const [x, y] = [proj.x, proj.y];
            expect(scene.project(0.43, 0.58)).toEqual([expect.closeTo(x, 9), expect.closeTo(y, 9)]);
            expect(proj.from(x, y)).toEqual([expect.closeTo(0.43, 10), expect.closeTo(0.58, 10)]);
        }
    });

    it('turns clockwise: a point right of the middle moves down the view', () => {
        const proj = new Proj(
            scene,
            { cx: 0.5, cy: 0.5, span: 1000, angle: Math.PI / 2 },
            100,
            100,
        );
        proj.to(0.6, 0.5);
        expect(proj.x).toBeCloseTo(50, 6);
        expect(proj.y).toBeCloseTo(150, 6);
    });

    it('holds a plane point under a pixel', () => {
        const view = { cx: 0.5, cy: 0.5, span: 4000, angle: 0.5 };
        const proj = new Proj(scene, view, 800, 600);
        proj.hold([0.52, 0.47], 120, 340);
        proj.to(0.52, 0.47);
        expect([proj.x, proj.y]).toEqual([expect.closeTo(120, 6), expect.closeTo(340, 6)]);
    });

    it('wraps angles', () => {
        expect(arc(3 * Math.PI)).toBeCloseTo(-Math.PI, 10);
        expect(arc(-0.2)).toBeCloseTo(-0.2, 10);
    });

    it('keeps the view in the bounds, or centers a box smaller than it', () => {
        const bounded = {
            ...set,
            bounds: [
                [0.25, 0.25],
                [0.75, 0.75],
            ] as MapSet['bounds'],
        };
        const view = { cx: 0.9, cy: 0.1, span: 4000, angle: 0 };
        scene.constrain(view, bounded, 800, 600);
        expect(view.cx).toBeCloseTo(0.75 - 400 / 4000, 10);
        expect(view.cy).toBeCloseTo(0.25 + 300 / 4000, 10);
        const small = { cx: 0.1, cy: 0.9, span: 100, angle: 0 };
        scene.constrain(small, bounded, 800, 600);
        expect([small.cx, small.cy]).toEqual([0.5, 0.5]);
    });

    it('picks the level nearest the tile size and limits the span', () => {
        const { low, high, fit } = scene.layout(set, 800, 600);
        const level = (span: number) => scene.constrain({ ...fit, span }, set, 800, 600);
        expect(level(256 * 8)).toBe(3);
        expect(level(1)).toBe(1);
        expect(level(1e9)).toBe(5);
        expect(low).toBe(256);
        expect(high).toBe(256 * 32 * 2);
        expect(apart(set, 256 * 32)).toBe(true);
        expect(apart(set, 256 * 4)).toBe(false);
    });

    it('fits the bounds whole', () => {
        const { fit: view, low } = scene.layout(set, 800, 600);
        expect(view.span).toBeGreaterThanOrEqual(low);
        expect([view.cx, view.cy, view.angle]).toEqual([0.5, 0.5, 0]);
    });

    it('asks only for tiles of served levels that meet the bounds', () => {
        const bounded: MapSet = {
            ...set,
            bounds: [
                [0.25, 0.5],
                [0.5, 0.75],
            ],
        };
        expect(covers(bounded, 2, 1, 2)).toBe(true);
        expect(covers(bounded, 2, 2, 2)).toBe(false);
        expect(covers(bounded, 0, 0, 0)).toBe(false);
        expect(covers(bounded, 6, 0, 0)).toBe(false);
        expect(covers(set, 3, 7, 7)).toBe(true);
    });
});
