import { describe, expect, it } from 'vitest';

import { VERSION } from '@/api';

import {
    initial,
    isLive,
    isOnline,
    isRunning,
    type Run,
    reduce,
    type State,
    valuesOf,
    waitsOf,
} from './state';

const run: Run = { type: 'run', state: 'live', game: 0, since: 0, why: null };
const shown: State = {
    ...initial,
    link: 'open',
    trainer: { type: 'trainer', sheet: 2, game: 0, trainer: { state: 'pending' } },
    run,
};
/** The store's fold: each view's patch over the state. */
function apply(state: State, ...views: Parameters<typeof reduce>[0][]): State {
    const kept = { ...state };
    for (const view of views) Object.assign(kept, reduce(view));
    return kept;
}

describe('the session state', () => {
    it('shows values only for the trainer view they name', () => {
        const values = (sheet: number) =>
            apply(shown, { type: 'values', sheet, values: [1], waits: [true] });
        expect(valuesOf(values(1))).toBeNull();
        expect(waitsOf(values(1))).toBeNull();
        expect(valuesOf(values(2))).toEqual([1]);
        expect(waitsOf(values(2))).toEqual([true]);
    });

    it('lets controls act only on the live game while the socket is open', () => {
        expect(isLive(shown)).toBe(true);
        expect(isLive({ ...shown, link: 'connecting' })).toBe(false);
        expect(isLive({ ...shown, run: { ...run, game: 1 } })).toBe(false);
        expect(isLive({ ...shown, run: { ...run, state: 'starting' } })).toBe(false);
    });

    it('is online only on a link whose app speaks this protocol', () => {
        expect(isOnline(apply(shown, { type: 'hello', version: VERSION }))).toBe(true);
        expect(isOnline(apply(shown, { type: 'hello', version: VERSION + 1 }))).toBe(false);
        expect(isOnline({ ...shown, link: 'connecting' })).toBe(false);
    });

    it('gives each note its own id, so the same words show twice', () => {
        const first = apply(initial, { type: 'note', text: 'a' }).note;
        const again = apply(initial, { type: 'note', text: 'a' }).note;
        expect(first?.text).toBe('a');
        expect(again?.id).not.toBe(first?.id);
    });

    it('names a game running while it starts or is live', () => {
        const game = {
            game: 0,
            name: 'A',
            favorite: false,
            open: true,
            live: true,
            blocked: null,
            art: false,
        };
        expect(isRunning(run, game)).toBe(true);
        expect(isRunning({ ...run, state: 'stopping' }, game)).toBe(false);
        expect(isRunning({ ...run, game: 1 }, game)).toBe(false);
    });
});
