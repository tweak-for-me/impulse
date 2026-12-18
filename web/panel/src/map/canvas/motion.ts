import { arc, ease, TURN, WALK } from './camera';
import type { Fix, Glide, View, Walk } from './types';

/** Moves the drawn player toward its fix by `dt` seconds; true while it has further to go. */
export function walkStep(fix: Fix, walk: Walk, span: number, dt: number): boolean {
    let moving = false;
    const [dx, dy] = [fix.x - walk.x, fix.y - walk.y];
    if (Math.hypot(dx, dy) * span < 0.25) {
        [walk.x, walk.y] = [fix.x, fix.y];
    } else {
        const k = ease(dt, WALK);
        [walk.x, walk.y] = [walk.x + dx * k, walk.y + dy * k];
        moving = true;
    }
    if (fix.heading === null || walk.heading === null) {
        walk.heading = fix.heading;
    } else {
        const gap = arc(fix.heading - walk.heading);
        if (Math.abs(gap) < 1e-3) {
            walk.heading = fix.heading;
        } else {
            walk.heading = arc(walk.heading + gap * ease(dt, TURN));
            moving = true;
        }
    }
    return moving;
}

/** Eases the view toward the glide's ends by `dt` seconds; true while any part has further to go. */
export function glideStep(glide: Glide, at: View, dt: number) {
    const k = ease(dt);
    let moving = false;
    if (glide.span !== undefined) {
        const gap = glide.span - at.span;
        if (Math.abs(gap) <= at.span * 1e-3) at.span = glide.span;
        else [at.span, moving] = [at.span + gap * k, true];
    }
    if (glide.angle !== undefined) {
        const gap = arc(glide.angle - at.angle);
        if (Math.abs(gap) < 1e-3) at.angle = glide.angle;
        else [at.angle, moving] = [arc(at.angle + gap * k), true];
    }
    if (glide.center) {
        const [dx, dy] = [glide.center[0] - at.cx, glide.center[1] - at.cy];
        if (Math.hypot(dx, dy) * at.span < 0.25) {
            [at.cx, at.cy] = glide.center;
        } else {
            [at.cx, at.cy, moving] = [at.cx + dx * k, at.cy + dy * k, true];
        }
    }
    return moving;
}
