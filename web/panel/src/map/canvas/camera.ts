import type { MapSet } from '@/api';
import type { Scene, View } from '../scene';
import type { Pair } from './types';

export const GLIDE = 0.08;
export const WALK = 0.1;
export const TURN = 0.06;
export const GROUP_ZOOM = 2.5;
export const NORTH_SNAP = (7 * Math.PI) / 180;
export const clamp = (value: number, low: number, high: number) =>
    Math.min(Math.max(value, low), high);

export const arc = (angle: number) => {
    const turn = Math.PI * 2;
    return ((((angle + Math.PI) % turn) + turn) % turn) - Math.PI;
};
export const ease = (dt: number, tau = GLIDE) => 1 - Math.exp(-dt / tau);
export const closeSpan = (set: MapSet) => set.size * 2 ** set.max * 0.9;
export const apart = (set: MapSet, span: number) => span >= closeSpan(set);

export function covers(set: MapSet, level: number, column: number, row: number) {
    if (level < set.min || level > set.max) return false;
    if (!set.bounds) return true;
    const count = 2 ** level;
    const [low, high] = set.bounds;
    const left = column / count;
    const top = row / count;
    return left < high[0] && left + 1 / count > low[0] && top < high[1] && top + 1 / count > low[1];
}

/** Apply Rust's basis in a drawing loop without a WASM call per vertex. */
export class Proj {
    x = 0;
    y = 0;
    private readonly basis: Float64Array;

    private readonly view: View;
    private readonly width: number;
    private readonly height: number;

    constructor(scene: Scene, view: View, width: number, height: number) {
        this.view = view;
        this.width = width;
        this.height = height;
        this.basis = scene.basis(view, width, height);
    }

    to(x: number, y: number): this {
        const m = this.basis;
        const dx = x - this.view.cx;
        const dy = y - this.view.cy;
        this.x = dx * m[0]! + dy * m[2]! + this.width / 2;
        this.y = dx * m[1]! + dy * m[3]! + this.height / 2;
        return this;
    }

    from(x: number, y: number): Pair {
        const m = this.basis;
        const dx = x - this.width / 2;
        const dy = y - this.height / 2;
        return [this.view.cx + dx * m[4]! + dy * m[6]!, this.view.cy + dx * m[5]! + dy * m[7]!];
    }

    hold(plane: Pair, x: number, y: number) {
        const under = this.from(x, y);
        this.view.cx += plane[0] - under[0];
        this.view.cy += plane[1] - under[1];
    }

    visible(pad: number): [number, number, number, number] {
        const { cx, cy, span } = this.view;
        const dx = this.basis[8]! + pad / span;
        const dy = this.basis[9]! + pad / span;
        return [cx - dx, cy - dy, cx + dx, cy + dy];
    }
}
