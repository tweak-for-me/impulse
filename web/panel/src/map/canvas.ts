import type { MapPin, MapScene, MapSet } from '@/api';
import { loadScene, TILE } from '@/map/scene';
import { iconKey, tileKey, tileSetKey } from '@/session/map';
import {
    apart,
    arc,
    clamp,
    closeSpan,
    covers,
    ease,
    GROUP_ZOOM,
    NORTH_SNAP,
    Proj,
} from './canvas/camera';
import {
    boxesOf,
    drawGroup,
    drawLabels,
    drawPin,
    drawPlayer,
    drawRegions,
    drawTarget,
    drawTiles,
} from './canvas/draw';
import { listen, type Pose } from './canvas/gestures';
import { Images } from './canvas/images';
import { glideStep, walkStep } from './canvas/motion';
import { hex, readTheme, type Theme } from './canvas/theme';
import {
    type Camera,
    type Fetch,
    type Fix,
    type Glide,
    MARKER_STRIDE,
    type MapCanvas,
    type Pair,
    TILE_STRIDE,
    type View,
    type Walk,
} from './canvas/types';

export type { MapCanvas } from './canvas/types';

const NO_SET: MapSet = { name: '', size: TILE, min: 0, max: 0, bounds: null };
const TILE_BYTES = 96 * 2 ** 20;
const ICON_BYTES = 16 * 2 ** 20;
const TILES_AT_ONCE = 4;
const ICONS_AT_ONCE = 2;
/** Levels above the view's whose few tiles load first and stand in for a missing one. */
const BACKDROP = 2;
const SELECTED = 1.3;
const EDGE = 64;

interface Drawn {
    pins: MapPin[];
    markers: Float64Array;
}

/**
 * The map on a canvas: tiles, regions, labels, markers and the player, with pan, wheel, pinch and rotate.
 * Draws only when something changed or moves, and releases every request, bitmap and listener on `destroy`.
 */
export async function createCanvas(
    canvas: HTMLCanvasElement,
    scene: MapScene,
    image: Fetch,
    select: (id: number) => void,
    initial?: Camera,
): Promise<MapCanvas> {
    const wasm = await loadScene();
    const context = canvas.getContext('2d');
    if (!context) throw new Error('the canvas has no 2D context');
    const ctx: CanvasRenderingContext2D = context;

    const byId = new Map(scene.pins.map((pin) => [pin.id, pin]));
    const boxes = boxesOf(scene.regions);
    let pins: MapPin[] = [];
    let setIndex = 0;
    let showLabels = false;
    let showRegions = false;
    let found: ReadonlySet<number> = new Set();

    let width = 0;
    let height = 0;
    let ratio = 0;
    let view: View | null = initial?.view ? { ...initial.view } : null;
    let glide: Glide | null = null;
    let following = initial?.following ?? true;
    let locked = false;
    let fix: Fix | null = null;
    let walk: Walk | null = null;
    let target: number | null = null;
    let selected: number | null = null;
    let drawn: Drawn | null = null;
    let theme: Theme | null = null;
    let frame = 0;
    let last = 0;
    let dead = false;

    const schedule = () => {
        if (!dead && !frame) frame = requestAnimationFrame(tick);
    };
    const tiles = new Images({
        fetch: image,
        limit: TILE_BYTES,
        concurrent: TILES_AT_ONCE,
        changed: schedule,
    });
    const icons = new Images({
        fetch: image,
        limit: ICON_BYTES,
        concurrent: ICONS_AT_ONCE,
        changed: schedule,
    });

    function scaled(index: number) {
        const set = scene.sets[index] ?? scene.sets[0] ?? NO_SET;
        return { ...set, size: (set.size || TILE) / (ratio || 1) };
    }
    let current = scaled(setIndex);
    let layout = wasm.layout(current, width, height);
    function measure() {
        const wide = canvas.clientWidth;
        const high = canvas.clientHeight;
        const dpr = globalThis.devicePixelRatio || 1;
        if (wide === width && high === height && dpr === ratio) return;
        [width, height, ratio] = [wide, high, dpr];
        current = scaled(setIndex);
        layout = wasm.layout(current, width, height);
        canvas.width = Math.max(1, Math.round(wide * dpr));
        canvas.height = Math.max(1, Math.round(high * dpr));
        theme = null;
    }

    /** Within the set's zooms and bounds. */
    function clampView(at: View) {
        const { low, high } = layout;
        at.span = clamp(at.span, low, high);
        return wasm.constrain(at, current, width, height);
    }

    function zoomAt(factor: number, x: number, y: number) {
        if (!view) return;
        const { low, high } = layout;
        const next = glide?.center
            ? { center: glide.center, angle: glide.angle }
            : { anchor: { plane: plane(x, y), px: [x, y] as Pair }, angle: glide?.angle };
        glide = { ...next, span: clamp((glide?.span ?? view.span) * factor, low, high) };
        schedule();
    }

    function plane(x: number, y: number): Pair {
        return new Proj(wasm, view as View, width, height).from(x, y);
    }

    /** Moves the view with the fingers: the plane under them stays under them, scaled and turned by the pinch. */
    function drag(prev: Pose, next: Pose, pinch: boolean) {
        if (!view) return;
        glide = null;
        following = false;
        const under = plane(prev.x, prev.y);
        if (pinch && prev.dist > 0 && next.dist > 0) {
            const { low, high } = layout;
            view.span = clamp((view.span * next.dist) / prev.dist, low, high);
            view.angle = arc(view.angle + arc(next.angle - prev.angle));
        }
        new Proj(wasm, view, width, height).hold(under, next.x, next.y);
        clampView(view);
        schedule();
    }

    function tap(x: number, y: number) {
        if (!view || !drawn) return;
        const index = wasm.hit(x, y);
        const pin = drawn.pins[index];
        if (!pin) return;
        const markers = drawn.markers;
        for (let at = 0; at + MARKER_STRIDE <= markers.length; at += MARKER_STRIDE) {
            if (markers[at] !== index) continue;
            if ((markers[at + 3] as number) > 1) {
                const { low, high } = layout;
                following = false;
                glide = {
                    span: clamp(view.span * GROUP_ZOOM, low, high),
                    center: plane(markers[at + 1] as number, markers[at + 2] as number),
                };
                schedule();
                return;
            }
            break;
        }
        selected = pin.id;
        schedule();
        select(pin.id);
    }

    const gestures = listen(canvas, {
        start() {
            glide = null;
        },
        move: drag,
        tap,
        end(turned) {
            if (turned && view && Math.abs(view.angle) < NORTH_SNAP) glide = { angle: 0 };
            schedule();
        },
        wheel(x, y, factor) {
            zoomAt(factor, following && fix ? width / 2 : x, following && fix ? height / 2 : y);
        },
    });

    /** Moves what moves by `dt` seconds; true while it has further to go. */
    function step(dt: number, at: View): boolean {
        let moving = fix && walk ? walkStep(fix, walk, at.span, dt) : false;
        if (glide) {
            // A pin at the edge cannot become the center, even at the final zoom.
            const goal = {
                cx: glide.center?.[0] ?? at.cx,
                cy: glide.center?.[1] ?? at.cy,
                span: glide.span ?? at.span,
                angle: glide.angle ?? at.angle,
            };
            clampView(goal);
            const going = glideStep(
                { ...glide, span: goal.span, center: glide.center && [goal.cx, goal.cy] },
                at,
                dt,
            );
            if (glide.anchor)
                new Proj(wasm, at, width, height).hold(glide.anchor.plane, ...glide.anchor.px);
            if (!going) glide = null;
            moving ||= going;
        }
        if (following && walk) {
            const goal = { ...at, cx: walk.x, cy: walk.y };
            clampView(goal);
            const k = ease(dt);
            const [dx, dy] = [goal.cx - at.cx, goal.cy - at.cy];
            const gap = Math.hypot(dx, dy) * at.span;
            // A far fix is a teleport or a first fix: no glide across the map.
            if (locked || gap < 0.5 || gap > 4 * Math.max(width, height)) {
                [at.cx, at.cy, locked] = [goal.cx, goal.cy, true];
            } else {
                [at.cx, at.cy, moving] = [at.cx + dx * k, at.cy + dy * k, true];
            }
        }
        return moving;
    }

    function tick(now: number) {
        frame = 0;
        if (dead || document.hidden) return;
        const dt = last ? Math.min((now - last) / 1000, 0.1) : 0;
        measure();
        if (width < 1 || height < 1) {
            last = 0;
            return;
        }
        view ??= layout.fit;
        const moving = step(dt, view);
        theme = moving && theme ? theme : readTheme(canvas);
        paint(view, theme);
        last = moving ? now : 0;
        if (moving) schedule();
    }

    function paint(at: View, look: Theme) {
        const level = clampView(at);
        const proj = new Proj(wasm, at, width, height);
        const zoom = Math.log2(at.span / current.size);
        const list = wasm.frame(
            at.cx,
            at.cy,
            at.span,
            at.angle,
            width,
            height,
            level,
            apart(current, at.span),
        );
        drawn = { pins, markers: list.markers };
        tiles.begin();
        icons.begin();
        ctx.setTransform(ratio, 0, 0, ratio, 0, 0);
        ctx.fillStyle = hex(scene.background);
        ctx.fillRect(0, 0, width, height);
        drawTiles(ctx, tiles, current, setIndex, level, list.tiles, at, width, height);
        backdrop(current, level, list.tiles);
        if (showRegions) drawRegions(ctx, scene.regions, boxes, proj, zoom);
        markers(list.markers, look);
        if (showLabels) drawLabels(ctx, scene.labels, proj, zoom, look);
        overlay(at, look);
        tiles.end();
        icons.end();
    }

    /** The tiles `BACKDROP` levels up that cover the view load first: a coarser picture while a tile is on its way. */
    function backdrop(current: MapSet, level: number, list: Float64Array) {
        const up = Math.max(current.min, level - BACKDROP);
        if (up >= level) return;
        const shift = level - up;
        const seen = new Set<number>();
        for (let at = 0; at + TILE_STRIDE <= list.length; at += TILE_STRIDE) {
            const column = (list[at] as number) >> shift;
            const row = (list[at + 1] as number) >> shift;
            const key = row * 2 ** 24 + column;
            if (seen.has(key) || !covers(current, up, column, row)) continue;
            seen.add(key);
            tiles.get(tileKey(setIndex, up, column, row), -1);
        }
    }

    function markers(list: Float64Array, look: Theme) {
        ctx.save();
        ctx.font = `600 12px ${look.font}`;
        ctx.textAlign = 'center';
        ctx.textBaseline = 'middle';
        for (let at = 0; at + MARKER_STRIDE <= list.length; at += MARKER_STRIDE) {
            const pin = pins[list[at] as number];
            if (!pin) continue;
            const [x, y] = [list[at + 1] as number, list[at + 2] as number];
            const all = list[at + 4] === 1;
            if ((list[at + 3] as number) > 1) {
                drawGroup(ctx, pin, list[at + 3] as number, all, x, y, look);
            } else {
                const near = (x - width / 2) ** 2 + (y - height / 2) ** 2;
                const icon = pin.icon === null ? undefined : icons.get(iconKey(pin.icon), near);
                drawPin(ctx, pin, all, x, y, 1, look, icon);
            }
        }
        ctx.restore();
    }

    const near = ([x, y]: Pair) => x > -EDGE && y > -EDGE && x < width + EDGE && y < height + EDGE;

    /** What is not data: the selected pin, the target and the player, over the markers. */
    function overlay(at: View, look: Theme) {
        const player = walk ? wasm.project(walk.x, walk.y) : null;
        const goal = target === null ? undefined : byId.get(target);
        if (goal) {
            const tip = wasm.project(goal.at[0], goal.at[1]);
            if (near(tip)) drawTarget(ctx, tip, player, look);
        }
        const chosen = selected === null ? undefined : byId.get(selected);
        if (chosen) {
            const tip = wasm.project(chosen.at[0], chosen.at[1]);
            if (near(tip)) {
                const icon = chosen.icon === null ? undefined : icons.get(iconKey(chosen.icon), 0);
                drawPin(
                    ctx,
                    chosen,
                    found.has(chosen.id),
                    tip[0],
                    tip[1],
                    SELECTED,
                    look,
                    icon,
                    look.accent,
                );
            }
        }
        if (player && walk && fix && near(player)) {
            drawPlayer(ctx, player[0], player[1], walk.heading, at.angle, fix.fresh, look);
        }
    }

    const observer = new ResizeObserver(() => {
        measure();
        schedule();
    });
    observer.observe(canvas);
    const resolution = globalThis.matchMedia?.(
        `(resolution: ${globalThis.devicePixelRatio || 1}dppx)`,
    );
    const rescale = () => {
        measure();
        schedule();
    };
    resolution?.addEventListener('change', rescale);
    const visibility = () => {
        if (document.hidden) {
            gestures.drop();
        } else {
            theme = null;
            last = 0;
            schedule();
        }
    };
    document.addEventListener('visibilitychange', visibility);
    const touch = canvas.style.touchAction;
    canvas.style.touchAction = 'none';
    measure();
    wasm.setPins(new Float64Array(0));
    schedule();

    return {
        camera: () => ({ view: view && { ...view }, following }),
        update(next, marked, index, labels, regions) {
            if (dead) return;
            if (pins !== next || found !== marked) {
                const points = new Float64Array(next.length * 3);
                next.forEach((pin, at) => {
                    points[at * 3] = pin.at[0];
                    points[at * 3 + 1] = pin.at[1];
                    points[at * 3 + 2] = marked.has(pin.id) ? 1 : 0;
                });
                wasm.setPins(points);
            }
            if (index !== setIndex) {
                tiles.forget(tileSetKey(setIndex));
                current = scaled(index);
                layout = wasm.layout(current, width, height);
            }
            [pins, found, setIndex, showLabels, showRegions] = [
                next,
                marked,
                index,
                labels,
                regions,
            ];
            // The last frame's picks name the old pins.
            drawn = null;
            theme = null;
            schedule();
        },
        player(at, heading, fresh, goal) {
            if (dead) return;
            target = goal;
            if (!at) {
                [fix, walk] = [null, null];
            } else {
                fix = { x: at[0], y: at[1], heading, fresh };
                const far =
                    walk &&
                    view &&
                    Math.hypot(at[0] - walk.x, at[1] - walk.y) * view.span >
                        4 * Math.max(width, height);
                if (!walk || far) walk = { x: at[0], y: at[1], heading };
            }
            schedule();
        },
        focus(pin) {
            if (dead) return;
            const place = pin === null ? undefined : byId.get(pin);
            selected = place ? place.id : null;
            if (place && view) {
                const { low, high } = layout;
                const close = closeSpan(current);
                following = false;
                glide = {
                    center: [place.at[0], place.at[1]],
                    span: clamp(Math.max(view.span, close), low, high),
                };
            }
            schedule();
        },
        follow() {
            if (dead) return;
            [following, locked, glide] = [true, false, null];
            schedule();
        },
        north() {
            if (dead || !view) return;
            glide = { ...glide, angle: 0 };
            schedule();
        },
        zoom(factor) {
            if (!dead) zoomAt(factor, width / 2, height / 2);
        },
        destroy() {
            if (dead) return;
            dead = true;
            cancelAnimationFrame(frame);
            gestures.stop();
            observer.disconnect();
            resolution?.removeEventListener('change', rescale);
            document.removeEventListener('visibilitychange', visibility);
            canvas.style.touchAction = touch;
            tiles.destroy();
            icons.destroy();
            [pins, drawn, fix, walk, glide] = [[], null, null, null, null];
        },
    };
}
