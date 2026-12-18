import type { MapPin } from '@/api';
import type { View } from '../scene';

export { MARKER_STRIDE, TILE_STRIDE } from '../scene';

export type Pair = [number, number];

export type { View } from '../scene';

/** A glide on its way: what the view eases to, each part on its own. */
export interface Glide {
    span?: number;
    angle?: number;
    center?: Pair;
    /** A plane point held under a view pixel while the span changes. */
    anchor?: { plane: Pair; px: Pair };
}

/** The player's last fix, and where the marker is drawn on its way there. */
export interface Fix {
    x: number;
    y: number;
    heading: number | null;
    fresh: boolean;
}

export interface Walk {
    x: number;
    y: number;
    heading: number | null;
}

export type Fetch = (path: string, signal: AbortSignal) => Promise<Blob>;

export type Camera = { view: View | null; following: boolean };

export interface MapCanvas {
    camera(): Camera;
    update(
        pins: MapPin[],
        found: ReadonlySet<number>,
        set: number,
        labels: boolean,
        regions: boolean,
    ): void;
    /** `heading`: radians clockwise from the plane's up (north); `target`: a pin id. */
    player(
        at: [number, number] | null,
        heading: number | null,
        fresh: boolean,
        target: number | null,
    ): void;
    focus(pin: number | null): void;
    follow(): void;
    north(): void;
    zoom(factor: number): void;
    destroy(): void;
}
