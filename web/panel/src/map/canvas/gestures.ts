/** Where the fingers are: their middle, and for two the distance and the angle between them. */
export interface Pose {
    x: number;
    y: number;
    dist: number;
    angle: number;
}

export interface GestureHost {
    /** A hand took hold: glides on their way stop. */
    start(): void;
    /** The fingers moved from `prev` to `next`; `pinch` when there are two or more. */
    move(prev: Pose, next: Pose, pinch: boolean): void;
    /** A press and release of one finger that never moved or was cancelled. */
    tap(x: number, y: number): void;
    /** The hand let go (or was taken away); `turned` when two fingers had turned the map. */
    end(turned: boolean): void;
    wheel(x: number, y: number, factor: number): void;
}

// A touch jitters more than a mouse does.
const SLOP_TOUCH = 8;
const SLOP_MOUSE = 3;
// A wheel notch (100 px) zooms by a third of an octave.
const NOTCH = 300;
const PINCH_WHEEL = 100;
const LINE = 16;
const PAGE = 400;

/** Pointer, pinch and wheel on `canvas`; returns what stops listening and drops every hold. */
export function listen(canvas: HTMLCanvasElement, host: GestureHost) {
    const fingers = new Map<number, { x: number; y: number }>();
    let tapping = false;
    let dragging = false;
    let turned = false;
    let from = { x: 0, y: 0, slop: SLOP_TOUCH };
    let last: Pose | null = null;

    const at = (event: { clientX: number; clientY: number }) => {
        const box = canvas.getBoundingClientRect();
        return { x: event.clientX - box.left, y: event.clientY - box.top };
    };

    const pose = (): Pose | null => {
        const [first, second] = [...fingers.values()];
        if (!first) return null;
        if (!second) return { x: first.x, y: first.y, dist: 0, angle: 0 };
        return {
            x: (first.x + second.x) / 2,
            y: (first.y + second.y) / 2,
            dist: Math.hypot(second.x - first.x, second.y - first.y),
            angle: Math.atan2(second.y - first.y, second.x - first.x),
        };
    };

    const release = (id: number) => {
        if (canvas.hasPointerCapture?.(id)) canvas.releasePointerCapture(id);
    };

    const finish = () => {
        const wasTurned = turned;
        tapping = dragging = turned = false;
        last = null;
        host.end(wasTurned);
    };

    const down = (event: PointerEvent) => {
        if (event.pointerType === 'mouse' && event.button !== 0) return;
        if (fingers.has(event.pointerId)) return;
        const place = at(event);
        if (fingers.size === 0) {
            tapping = true;
            dragging = false;
            from = { ...place, slop: event.pointerType === 'mouse' ? SLOP_MOUSE : SLOP_TOUCH };
            host.start();
        } else {
            tapping = false;
            dragging = true;
        }
        fingers.set(event.pointerId, place);
        canvas.setPointerCapture?.(event.pointerId);
        last = pose();
    };

    const move = (event: PointerEvent) => {
        const finger = fingers.get(event.pointerId);
        if (!finger) return;
        const point = at(event);
        if (point.x === finger.x && point.y === finger.y) return;
        Object.assign(finger, point);
        const next = pose();
        if (!next || !last) return;
        if (!dragging) {
            if (Math.hypot(next.x - from.x, next.y - from.y) <= from.slop) return;
            dragging = true;
            tapping = false;
            // The slop is not lost from the drag: it starts where the finger first went down.
            last = { ...last, x: from.x, y: from.y };
        }
        const pinch = fingers.size > 1;
        if (pinch && Math.abs(next.angle - last.angle) > 1e-9) turned = true;
        host.move(last, next, pinch);
        last = next;
    };

    const up = (event: PointerEvent) => {
        const finger = fingers.get(event.pointerId);
        if (!finger) return;
        move(event);
        const tap = tapping && fingers.size === 1;
        fingers.delete(event.pointerId);
        release(event.pointerId);
        if (fingers.size > 0) {
            last = pose();
            return;
        }
        const place = { x: finger.x, y: finger.y };
        finish();
        if (tap) host.tap(place.x, place.y);
    };

    // A cancelled pointer, or one whose capture was lost, ends the hold without a tap.
    const cancel = (event: PointerEvent) => {
        if (!fingers.delete(event.pointerId)) return;
        release(event.pointerId);
        tapping = false;
        if (fingers.size > 0) last = pose();
        else finish();
    };

    const wheel = (event: WheelEvent) => {
        event.preventDefault();
        const scale = event.deltaMode === 1 ? LINE : event.deltaMode === 2 ? PAGE : 1;
        const delta = event.deltaY * scale;
        const place = at(event);
        host.wheel(place.x, place.y, 2 ** (-delta / (event.ctrlKey ? PINCH_WHEEL : NOTCH)));
    };

    const drop = () => {
        for (const id of fingers.keys()) release(id);
        fingers.clear();
        if (last) finish();
    };

    const events: [string, EventListener, AddEventListenerOptions?][] = [
        ['pointerdown', down as EventListener],
        ['pointermove', move as EventListener],
        ['pointerup', up as EventListener],
        ['pointercancel', cancel as EventListener],
        ['lostpointercapture', cancel as EventListener],
        ['wheel', wheel as EventListener, { passive: false }],
    ];
    for (const [name, handler, options] of events) canvas.addEventListener(name, handler, options);
    return {
        /** Drops every hold without a tap: the page was hidden. */
        drop,
        stop() {
            drop();
            for (const [name, handler, options] of events) {
                canvas.removeEventListener(name, handler, options);
            }
        },
    };
}
