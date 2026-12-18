// The map's geometry, run by the `map-scene` crate's WASM: the same camera, grouping and picking as the desktop's.
//
// Contract
// - Plane points are the unit square, y down. A view pixel is a CSS pixel from the canvas's top left.
// - `angle` turns the map clockwise about the view's middle, in radians. `span` is the plane's width in CSS pixels.
// - Call `setPins` when the shown pins change, and `frame` per drawn camera. `hit`, `project` and `unproject` use the
//   camera of the last `frame`. Grouping follows the zoom step and `apart`, never the position: a pan keeps it.
// - Work is bounded: at most `MAX_PINS` pins, and a `frame` whose level would need more than 4096 tiles lists none.
// - Nothing is shared between scenes. Drop the `Scene` to release its memory.
import type { MapSet } from '@/api';
import wasmUrl from './map_scene.wasm?url';

export type View = { cx: number; cy: number; span: number; angle: number };
export const TILE = 256;
const FULL: NonNullable<MapSet['bounds']> = [
    [0, 0],
    [1, 1],
];

/** Numbers per marker in `frame().markers`: index, x, y, count, found (0 or 1). */
export const MARKER_STRIDE = 5;
/** Numbers per tile in `frame().tiles`: column, row, left, top, right, bottom. */
export const TILE_STRIDE = 6;

export type Frame = {
    /** Visible markers, drawn in order, as `[index, x, y, count, found01]` tuples at their tip in CSS pixels. */
    markers: Float64Array;
    /**
     * Tiles of `level` as `[column, row, left, top, right, bottom]` tuples in the unrotated viewport, to draw under
     * one rotation about the view's middle. The caller drops tiles outside the map's bounds.
     */
    tiles: Float64Array;
};

export type Scene = {
    layout(set: MapSet, width: number, height: number): { low: number; high: number; fit: View };
    /** Constrains this view in place and returns the tile level. */
    constrain(view: View, set: MapSet, width: number, height: number): number;
    basis(view: View, width: number, height: number): Float64Array;
    /** `x, y, found` triples (found 0 or 1) of the filtered pins; a pin's index is its place in them. */
    setPins(points: Float64Array): void;
    frame(
        cx: number,
        cy: number,
        span: number,
        angle: number,
        width: number,
        height: number,
        level: number,
        apart: boolean,
    ): Frame;
    /** The filtered pin index under a view pixel in the last frame, or -1. A group answers with its first pin. */
    hit(x: number, y: number): number;
    /** A plane point to the last frame's view pixel. */
    project(x: number, y: number): [number, number];
    /** A view pixel of the last frame to its plane point. */
    unproject(x: number, y: number): [number, number];
};

type Exports = {
    memory: WebAssembly.Memory;
    layout(...args: number[]): number;
    constrain(...args: number[]): number;
    basis(...args: number[]): number;
    max_pins(): number;
    pins_buffer(pins: number): number;
    set_pins(pins: number): void;
    frame(...args: number[]): number;
    tile_count(): number;
    markers_at(): number;
    tiles_at(): number;
    hit(x: number, y: number): number;
    project(x: number, y: number): number;
    unproject(x: number, y: number): number;
};

/** A scene over WASM `bytes`; each call is an instance of its own. */
export async function sceneFrom(bytes: BufferSource): Promise<Scene> {
    const { instance } = await WebAssembly.instantiate(bytes, {});
    const wasm = instance.exports as unknown as Exports;
    const maxPins = wasm.max_pins();
    // The memory's buffer is replaced when it grows: views are made after each call that may.
    const read = (at: number, length: number) =>
        new Float64Array(wasm.memory.buffer, at, length).slice();
    const pair = (at: number): [number, number] => {
        const view = new Float64Array(wasm.memory.buffer, at, 2);
        return [view[0] ?? 0, view[1] ?? 0];
    };
    return {
        layout(set, width, height) {
            const [a, b] = set.bounds ?? FULL;
            const at = wasm.layout(
                width,
                height,
                set.size,
                set.min,
                set.max,
                Number(!!set.bounds),
                ...a,
                ...b,
            );
            const v = new Float64Array(wasm.memory.buffer, at, 5);
            return {
                low: v[0]!,
                high: v[1]!,
                fit: { cx: v[2]!, cy: v[3]!, span: v[4]!, angle: 0 },
            };
        },
        constrain(view, set, width, height) {
            const [a, b] = set.bounds ?? FULL;
            const at = wasm.constrain(
                view.cx,
                view.cy,
                view.span,
                view.angle,
                width,
                height,
                set.size,
                set.min,
                set.max,
                ...a,
                ...b,
            );
            const v = new Float64Array(wasm.memory.buffer, at, 3);
            view.cx = v[0]!;
            view.cy = v[1]!;
            return v[2]!;
        },
        basis: (view, width, height) => read(wasm.basis(view.span, view.angle, width, height), 10),
        setPins(points) {
            const count = Math.floor(points.length / 3);
            if (count > maxPins) {
                throw new RangeError(`a scene holds at most ${maxPins} pins, not ${count}`);
            }
            const at = wasm.pins_buffer(count);
            new Float64Array(wasm.memory.buffer, at, count * 3).set(points.subarray(0, count * 3));
            wasm.set_pins(count);
        },
        frame(cx, cy, span, angle, width, height, level, apart) {
            const markers = wasm.frame(cx, cy, span, angle, width, height, level, apart ? 1 : 0);
            return {
                markers: read(wasm.markers_at(), markers * MARKER_STRIDE),
                tiles: read(wasm.tiles_at(), wasm.tile_count() * TILE_STRIDE),
            };
        },
        hit: (x, y) => wasm.hit(x, y),
        project: (x, y) => pair(wasm.project(x, y)),
        unproject: (x, y) => pair(wasm.unproject(x, y)),
    };
}

/** Fetches the module (once the page needs the map) and makes a scene of its own. */
export async function loadScene(): Promise<Scene> {
    const response = await fetch(wasmUrl);
    if (!response.ok) {
        throw new Error(`the map module did not load: ${response.status}`);
    }
    return sceneFrom(await response.arrayBuffer());
}
