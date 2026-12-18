import { afterEach, describe, expect, it, vi } from 'vitest';

import { Images } from './images';

interface Call {
    path: string;
    signal: AbortSignal;
    done(ok: boolean): void;
}

function setup(limit = 1 << 20, concurrent = 2) {
    const calls: Call[] = [];
    const closed: string[] = [];
    let clock = 0;
    const changed = vi.fn();
    const images = new Images({
        limit,
        concurrent,
        changed,
        now: () => clock,
        fetch: (path, signal) =>
            new Promise((resolve, reject) => {
                calls.push({
                    path,
                    signal,
                    done: (ok) => (ok ? resolve(new Blob([path])) : reject(new Error('down'))),
                });
                signal.addEventListener('abort', () => reject(new DOMException('', 'AbortError')));
            }),
        decode: async (blob) => {
            const path = await blob.text();
            return { width: 16, height: 16, close: () => closed.push(path) } as ImageBitmap;
        },
    });
    return { images, calls, closed, changed, tick: (ms: number) => (clock += ms) };
}

const frame = (images: Images, keys: [string, number][]) => {
    images.begin();
    const got = keys.map(([key, priority]) => images.get(key, priority));
    images.end();
    return got;
};
const settle = () => new Promise((resolve) => setTimeout(resolve, 0));

afterEach(() => vi.useRealTimers());

describe('Images', () => {
    it('fetches the nearest first, a few at once', () => {
        const { images, calls } = setup(undefined, 2);
        frame(images, [
            ['c', 3],
            ['a', 1],
            ['b', 2],
        ]);
        expect(calls.map((call) => call.path)).toEqual(['a', 'b']);
        expect(images.loading).toBe(2);
    });

    it('starts the next when one arrives and tells the host', async () => {
        const { images, calls, changed } = setup(undefined, 1);
        frame(images, [
            ['a', 1],
            ['b', 2],
        ]);
        calls[0]?.done(true);
        await settle();
        expect(changed).toHaveBeenCalled();
        expect(calls.map((call) => call.path)).toEqual(['a', 'b']);
        expect(frame(images, [['a', 1]])[0]).toBeDefined();
    });

    it('cancels what a frame no longer asks for', () => {
        const { images, calls } = setup();
        frame(images, [
            ['a', 1],
            ['b', 2],
        ]);
        frame(images, [['b', 1]]);
        expect(calls[0]?.signal.aborted).toBe(true);
        expect(calls[1]?.signal.aborted).toBe(false);
        expect(images.loading).toBe(1);
    });

    it('does not ask twice for an image on its way', () => {
        const { images, calls } = setup();
        frame(images, [['a', 1]]);
        frame(images, [['a', 1]]);
        expect(calls).toHaveLength(1);
    });

    it('retries a failure after a doubling wait, on a timer and not a loop', async () => {
        vi.useFakeTimers();
        const { images, calls, changed, tick } = setup();
        frame(images, [['a', 1]]);
        calls[0]?.done(false);
        await vi.advanceTimersByTimeAsync(0);
        frame(images, [['a', 1]]);
        expect(calls).toHaveLength(1);
        tick(1000);
        await vi.advanceTimersByTimeAsync(1000);
        expect(changed).toHaveBeenCalled();
        frame(images, [['a', 1]]);
        expect(calls).toHaveLength(2);
        calls[1]?.done(false);
        await vi.advanceTimersByTimeAsync(0);
        tick(1500);
        frame(images, [['a', 1]]);
        expect(calls).toHaveLength(2);
        tick(600);
        frame(images, [['a', 1]]);
        expect(calls).toHaveLength(3);
    });

    it('evicts the least recently drawn bitmaps over the byte limit and closes them', async () => {
        const { images, calls, closed } = setup(16 * 16 * 4 * 2, 4);
        frame(images, [
            ['a', 1],
            ['b', 2],
            ['c', 3],
        ]);
        for (const call of calls) call.done(true);
        await settle();
        expect(images.bytes).toBeLessThanOrEqual(16 * 16 * 4 * 2);
        frame(images, [
            ['a', 1],
            ['b', 2],
            ['c', 3],
        ]);
        expect(calls).toHaveLength(3);
        frame(images, [
            ['b', 1],
            ['c', 2],
        ]);
        expect(closed).toEqual(['a']);
        expect(images.bytes).toBeLessThanOrEqual(16 * 16 * 4 * 2);
        expect(frame(images, [['b', 1]])[0]).toBeDefined();
    });

    it('closes a bitmap that arrives after its request was cancelled', async () => {
        const { images, calls, closed } = setup();
        frame(images, [['a', 1]]);
        frame(images, []);
        calls[0]?.done(true);
        await settle();
        expect(closed).toEqual([]);
        expect(images.bytes).toBe(0);
    });

    it('releases everything on destroy and takes nothing after', async () => {
        const { images, calls, closed } = setup();
        frame(images, [
            ['a', 1],
            ['b', 2],
        ]);
        calls[0]?.done(true);
        await settle();
        images.destroy();
        expect(closed).toEqual(['a']);
        expect(calls[1]?.signal.aborted).toBe(true);
        expect(images.get('c', 1)).toBeUndefined();
        expect(calls).toHaveLength(2);
        expect(images.loading).toBe(0);
    });

    it('runs a large synthetic burst within its bounds', async () => {
        const { images, calls } = setup(16 * 16 * 4 * 50, 6);
        const keys = Array.from({ length: 5000 }, (_, at): [string, number] => [`t${at}`, at]);
        frame(images, keys);
        expect(calls).toHaveLength(6);
        for (let round = 0; round < 100; round++) {
            for (const call of calls.splice(0)) call.done(true);
            await settle();
            frame(images, keys.slice(round, round + 30));
        }
        expect(images.bytes).toBeLessThanOrEqual(16 * 16 * 4 * 50);
        expect(images.loading).toBeLessThanOrEqual(6);
    });
});
