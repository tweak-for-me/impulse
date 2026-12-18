import type { MapLabel, MapPin, MapRegion, MapSet } from '@/api';
import { tileKey } from '@/session/map';
import { covers, type Proj } from './camera';
import type { Images } from './images';
import { hex, inkOn, type Theme } from './theme';
import { TILE_STRIDE, type View } from './types';

/** A marker's tip to its head's middle and the head's radius, in CSS pixels. */
export const HEAD_ABOVE = 19.5;
export const HEAD_RADIUS = 11;
export const GROUP_RADIUS = 13;
const FOUND = 0.5;
const ICON = 15;
const BEHIND = 4;
const LABEL_SIZES: [number, number] = [11, 18];
const CONE = 64;
const STALE = 0.4;

let shape: Path2D | undefined;

const pinShape = () => {
    if (shape) return shape;
    shape = new Path2D();
    const reach = Math.acos(HEAD_RADIUS / HEAD_ABOVE);
    shape.moveTo(0, 0);
    shape.lineTo(
        HEAD_RADIUS * Math.cos(Math.PI / 2 - reach),
        -HEAD_ABOVE + HEAD_RADIUS * Math.sin(Math.PI / 2 - reach),
    );
    shape.arc(0, -HEAD_ABOVE, HEAD_RADIUS, Math.PI / 2 - reach, Math.PI / 2 + reach, true);
    shape.closePath();
    return shape;
};

/** The tiles of one level under the view's turn; a missing one is stood in for by what is already here. */
export function drawTiles(
    ctx: CanvasRenderingContext2D,
    tiles: Images,
    set: MapSet,
    index: number,
    level: number,
    list: Float64Array,
    view: View,
    width: number,
    height: number,
) {
    ctx.save();
    ctx.translate(width / 2, height / 2);
    ctx.rotate(view.angle);
    ctx.translate(-width / 2, -height / 2);
    // Turned, the edges rounded to whole pixels leave seams.
    const grow = view.angle === 0 ? 0 : 0.5;
    for (let at = 0; at + TILE_STRIDE <= list.length; at += TILE_STRIDE) {
        const column = list[at] as number;
        const row = list[at + 1] as number;
        if (!covers(set, level, column, row)) continue;
        const left = list[at + 2] as number;
        const top = list[at + 3] as number;
        const wide = (list[at + 4] as number) - left + grow;
        const high = (list[at + 5] as number) - top + grow;
        const near = (left + wide / 2 - width / 2) ** 2 + (top + high / 2 - height / 2) ** 2;
        const bitmap = tiles.get(tileKey(index, level, column, row), near);
        if (bitmap) {
            ctx.drawImage(bitmap, left, top, wide, high);
        } else {
            standIn(ctx, tiles, set, index, level, column, row, [left, top, wide, high]);
        }
    }
    ctx.restore();
}

function standIn(
    ctx: CanvasRenderingContext2D,
    tiles: Images,
    set: MapSet,
    index: number,
    level: number,
    column: number,
    row: number,
    [left, top, wide, high]: [number, number, number, number],
) {
    for (let up = 1; up <= BEHIND && level - up >= set.min; up++) {
        const count = 2 ** up;
        const bitmap = tiles.peek(
            tileKey(index, level - up, Math.floor(column / count), Math.floor(row / count)),
        );
        if (!bitmap) continue;
        const side = bitmap.width / count;
        const down = bitmap.height / count;
        ctx.drawImage(
            bitmap,
            (column % count) * side,
            (row % count) * down,
            side,
            down,
            left,
            top,
            wide,
            high,
        );
        return;
    }
    if (level + 1 > set.max) return;
    for (let part = 0; part < 4; part++) {
        const bitmap = tiles.peek(
            tileKey(index, level + 1, column * 2 + (part & 1), row * 2 + (part >> 1)),
        );
        if (bitmap) {
            ctx.drawImage(
                bitmap,
                left + (part & 1) * (wide / 2),
                top + (part >> 1) * (high / 2),
                wide / 2,
                high / 2,
            );
        }
    }
}

/** One box (low x, low y, high x, high y) per outline, to cull rings before projecting them. */
export function boxesOf(regions: MapRegion[]): Float64Array[] {
    return regions.map((region) => {
        const boxes = new Float64Array(region.outlines.length * 4);
        region.outlines.forEach((ring, at) => {
            let [lowX, lowY, highX, highY] = [Infinity, Infinity, -Infinity, -Infinity];
            for (const [x, y] of ring) {
                lowX = Math.min(lowX, x);
                lowY = Math.min(lowY, y);
                highX = Math.max(highX, x);
                highY = Math.max(highY, y);
            }
            boxes.set([lowX, lowY, highX, highY], at * 4);
        });
        return boxes;
    });
}

export function drawRegions(
    ctx: CanvasRenderingContext2D,
    regions: MapRegion[],
    boxes: Float64Array[],
    proj: Proj,
    zoom: number,
) {
    const [left, top, right, bottom] = proj.visible(8);
    ctx.save();
    ctx.globalAlpha = 0.7;
    ctx.lineJoin = 'round';
    regions.forEach((region, at) => {
        if (zoom < region.zoom[0] || zoom > region.zoom[1]) return;
        const box = boxes[at] as Float64Array;
        ctx.strokeStyle = hex(region.color);
        ctx.lineWidth = region.thickness;
        region.outlines.forEach((ring, part) => {
            const [lowX, lowY, highX, highY] = box.subarray(part * 4, part * 4 + 4);
            if (highX! < left || lowX! > right || highY! < top || lowY! > bottom) return;
            ctx.beginPath();
            ring.forEach(([x, y], point) => {
                proj.to(x, y);
                if (point === 0) ctx.moveTo(proj.x, proj.y);
                else ctx.lineTo(proj.x, proj.y);
            });
            ctx.closePath();
            ctx.stroke();
        });
    });
    ctx.restore();
}

export function drawLabels(
    ctx: CanvasRenderingContext2D,
    labels: MapLabel[],
    proj: Proj,
    zoom: number,
    theme: Theme,
) {
    const [left, top, right, bottom] = proj.visible(200);
    ctx.save();
    ctx.textAlign = 'center';
    ctx.textBaseline = 'middle';
    ctx.lineJoin = 'round';
    ctx.lineWidth = 3;
    ctx.strokeStyle = theme.stage;
    let size = 0;
    for (const label of labels) {
        const [x, y] = label.at;
        if (x < left || x > right || y < top || y > bottom) continue;
        if (zoom < label.zoom[0] || zoom > label.zoom[1]) continue;
        const height = Math.min(Math.max(label.size, LABEL_SIZES[0]), LABEL_SIZES[1]);
        if (height !== size) {
            size = height;
            ctx.font = `${size}px ${theme.font}`;
        }
        proj.to(x, y);
        ctx.strokeText(label.text, proj.x, proj.y);
        ctx.fillStyle = hex(label.color);
        ctx.fillText(label.text, proj.x, proj.y);
    }
    ctx.restore();
}

/** A pin with its tip on (`x`, `y`), `scale` times its size; its icon over its head once it is here. */
export function drawPin(
    ctx: CanvasRenderingContext2D,
    pin: MapPin,
    found: boolean,
    x: number,
    y: number,
    scale: number,
    theme: Theme,
    icon: ImageBitmap | undefined,
    ring?: string,
) {
    ctx.save();
    ctx.globalAlpha = found && !ring ? FOUND : 1;
    ctx.translate(x, y);
    ctx.scale(scale, scale);
    ctx.fillStyle = hex(pin.color);
    ctx.fill(pinShape());
    ctx.lineWidth = ring ? 2.5 : 1.25;
    ctx.strokeStyle = ring ?? theme.stage;
    ctx.stroke(pinShape());
    if (icon) {
        ctx.drawImage(icon, -ICON / 2, -HEAD_ABOVE - ICON / 2, ICON, ICON);
    }
    ctx.restore();
}

/** A group of pins: its disc and count. */
export function drawGroup(
    ctx: CanvasRenderingContext2D,
    pin: MapPin,
    count: number,
    found: boolean,
    x: number,
    y: number,
    theme: Theme,
) {
    const ink = inkOn(pin.color, theme);
    ctx.globalAlpha = found ? FOUND : 1;
    ctx.beginPath();
    ctx.arc(x, y, GROUP_RADIUS, 0, Math.PI * 2);
    ctx.fillStyle = hex(pin.color);
    ctx.fill();
    ctx.lineWidth = 1.5;
    ctx.strokeStyle = ink;
    ctx.stroke();
    ctx.fillStyle = ink;
    ctx.fillText(String(count), x, y);
    ctx.globalAlpha = 1;
}

/** The player: a dot with a cone toward `heading` (clockwise from up, before the view's turn). */
export function drawPlayer(
    ctx: CanvasRenderingContext2D,
    x: number,
    y: number,
    heading: number | null,
    turn: number,
    fresh: boolean,
    theme: Theme,
) {
    ctx.save();
    ctx.globalAlpha = fresh ? 1 : STALE;
    ctx.fillStyle = theme.accent;
    if (heading !== null) {
        // Canvas angles run clockwise from the right; up is -PI / 2.
        const way = heading + turn - Math.PI / 2;
        ctx.globalAlpha *= 0.3;
        ctx.beginPath();
        ctx.moveTo(x, y);
        ctx.arc(x, y, CONE, way - 0.5, way + 0.5);
        ctx.closePath();
        ctx.fill();
        ctx.globalAlpha = fresh ? 1 : STALE;
    }
    ctx.beginPath();
    ctx.arc(x, y, 7, 0, Math.PI * 2);
    ctx.fill();
    ctx.lineWidth = 2;
    ctx.strokeStyle = theme.stage;
    ctx.stroke();
    ctx.restore();
}

/** A dashed route from the player and a ring on the tracked pin's head. */
export function drawTarget(
    ctx: CanvasRenderingContext2D,
    tip: [number, number],
    from: [number, number] | null,
    theme: Theme,
) {
    ctx.save();
    ctx.strokeStyle = theme.target;
    ctx.lineWidth = 2;
    if (from) {
        ctx.globalAlpha = 0.8;
        ctx.setLineDash([6, 6]);
        ctx.beginPath();
        ctx.moveTo(from[0], from[1]);
        ctx.lineTo(tip[0], tip[1]);
        ctx.stroke();
        ctx.setLineDash([]);
        ctx.globalAlpha = 1;
    }
    ctx.beginPath();
    ctx.arc(tip[0], tip[1] - HEAD_ABOVE, HEAD_RADIUS + 6, 0, Math.PI * 2);
    ctx.stroke();
    ctx.restore();
}
