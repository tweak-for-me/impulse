import { afterEach, describe, expect, it, vi } from 'vitest';

import { type GestureHost, listen } from './gestures';

function setup() {
    const canvas = document.createElement('canvas');
    canvas.getBoundingClientRect = () => ({ left: 10, top: 20 }) as DOMRect;
    const captured = new Set<number>();
    canvas.setPointerCapture = (id) => void captured.add(id);
    canvas.releasePointerCapture = (id) => void captured.delete(id);
    canvas.hasPointerCapture = (id) => captured.has(id);
    const host = {
        start: vi.fn(),
        move: vi.fn(),
        tap: vi.fn(),
        end: vi.fn(),
        wheel: vi.fn(),
    } satisfies GestureHost;
    const handle = listen(canvas, host);
    const fire = (type: string, id: number, x: number, y: number, extra = {}) => {
        const event = new MouseEvent(type, { clientX: x, clientY: y, bubbles: true, ...extra });
        Object.assign(event, { pointerId: id, pointerType: 'touch' });
        canvas.dispatchEvent(event);
    };
    return { canvas, host, handle, captured, fire };
}

afterEach(() => vi.restoreAllMocks());

describe('gestures', () => {
    it('taps in canvas coordinates', () => {
        const { host, fire, captured } = setup();
        fire('pointerdown', 1, 110, 120);
        expect(captured.has(1)).toBe(true);
        fire('pointermove', 1, 112, 121);
        fire('pointerup', 1, 112, 121);
        expect(host.tap).toHaveBeenCalledWith(102, 101);
        expect(host.move).not.toHaveBeenCalled();
        expect(host.end).toHaveBeenCalledWith(false);
        expect(captured.size).toBe(0);
    });

    it('pans past the slop from where the finger went down, and does not tap', () => {
        const { host, fire } = setup();
        fire('pointerdown', 1, 100, 100);
        fire('pointermove', 1, 130, 100);
        expect(host.move).toHaveBeenCalledTimes(1);
        const [prev, next, pinch] = host.move.mock.calls[0] ?? [];
        expect(prev).toMatchObject({ x: 90, y: 80 });
        expect(next).toMatchObject({ x: 120, y: 80 });
        expect(pinch).toBe(false);
        fire('pointerup', 1, 130, 100);
        expect(host.tap).not.toHaveBeenCalled();
    });

    it('uses the release position even without a last pointermove', () => {
        const { host, fire } = setup();
        fire('pointerdown', 1, 100, 100);
        fire('pointerup', 1, 200, 100);
        expect(host.tap).not.toHaveBeenCalled();
        expect(host.move.mock.calls[0]?.[1]).toMatchObject({ x: 190 });
        fire('pointerdown', 1, 100, 100);
        fire('pointerdown', 2, 200, 100);
        fire('pointerup', 2, 100, 200);
        fire('pointerup', 1, 100, 100);
        expect(host.end).toHaveBeenLastCalledWith(true);
    });

    it('pinches about the fingers and reports a turn', () => {
        const { host, fire } = setup();
        fire('pointerdown', 1, 100, 100);
        fire('pointerdown', 2, 200, 100);
        fire('pointermove', 2, 200, 200);
        const [prev, next, pinch] = host.move.mock.calls[0] ?? [];
        expect(pinch).toBe(true);
        expect(prev.dist).toBeCloseTo(100);
        expect(next.dist).toBeCloseTo(Math.hypot(100, 100));
        expect(next.x).toBeCloseTo(140);
        fire('pointerup', 2, 200, 200);
        fire('pointerup', 1, 100, 100);
        expect(host.end).toHaveBeenCalledWith(true);
        expect(host.tap).not.toHaveBeenCalled();
    });

    it('never taps after a second finger touched', () => {
        const { host, fire } = setup();
        fire('pointerdown', 1, 100, 100);
        fire('pointerdown', 2, 100, 100);
        fire('pointerup', 2, 100, 100);
        fire('pointerup', 1, 100, 100);
        expect(host.tap).not.toHaveBeenCalled();
    });

    it('cancel and lost capture end the hold without a tap', () => {
        for (const type of ['pointercancel', 'lostpointercapture']) {
            const { host, fire } = setup();
            fire('pointerdown', 1, 100, 100);
            fire(type, 1, 100, 100);
            expect(host.end).toHaveBeenCalledTimes(1);
            fire('pointerup', 1, 100, 100);
            expect(host.tap).not.toHaveBeenCalled();
        }
    });

    it('drops a hold when the page hides', () => {
        const { host, handle, fire, captured } = setup();
        fire('pointerdown', 1, 100, 100);
        handle.drop();
        expect(host.end).toHaveBeenCalledTimes(1);
        expect(captured.size).toBe(0);
        fire('pointermove', 1, 200, 200);
        expect(host.move).not.toHaveBeenCalled();
    });

    it('ignores a mouse button other than the first', () => {
        const { host, canvas } = setup();
        const event = new MouseEvent('pointerdown', { button: 2 });
        Object.assign(event, { pointerId: 1, pointerType: 'mouse' });
        canvas.dispatchEvent(event);
        expect(host.start).not.toHaveBeenCalled();
    });

    it('turns a wheel into a zoom factor and stops the page scroll', () => {
        const { host, canvas } = setup();
        const event = new WheelEvent('wheel', {
            deltaY: -300,
            clientX: 60,
            clientY: 70,
            cancelable: true,
        });
        canvas.dispatchEvent(event);
        expect(event.defaultPrevented).toBe(true);
        expect(host.wheel).toHaveBeenCalledWith(50, 50, 2);
    });

    it('stops listening', () => {
        const { host, handle, fire } = setup();
        handle.stop();
        fire('pointerdown', 1, 0, 0);
        expect(host.start).not.toHaveBeenCalled();
    });
});
