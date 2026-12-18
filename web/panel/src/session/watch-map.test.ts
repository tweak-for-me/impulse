import { expect, it, vi } from 'vitest';
import { VERSION, type View } from '@/api';
import { answerLocally, receive, useSession, watchMap } from './store';

it('watches only while visible and discards views of released or replaced scenes', () => {
    const send = vi.fn();
    const visibility = vi.spyOn(document, 'visibilityState', 'get').mockReturnValue('visible');
    answerLocally(send);
    watchMap(0);
    expect(send).not.toHaveBeenCalled();
    receive({ type: 'hello', version: VERSION });
    expect(send).toHaveBeenCalledWith({ type: 'watch_map', game: 0 });
    const map = {
        type: 'map',
        game: 0,
        base: 1,
        scene: 1,
        progress: 1,
        error: null,
    } satisfies View;
    const player = {
        type: 'player',
        game: 0,
        scene: 1,
        run: 4,
        at: [0.4, 0.6],
        heading: null,
        fresh: false,
        target: null,
        distance: null,
        teleport: false,
        tracking: true,
        height: true,
        shot: false,
        busy: false,
    } satisfies View;
    const state = useSession();
    receive(map);
    receive(player);
    expect(state.player).toBe(player);
    receive({ ...map, scene: 2 });
    receive(player);
    expect(state.player).toBeNull();
    visibility.mockReturnValue('hidden');
    document.dispatchEvent(new Event('visibilitychange'));
    receive(map);
    expect(state.map).toBeNull();
    visibility.mockReturnValue('visible');
    document.dispatchEvent(new Event('visibilitychange'));
    watchMap(null);
    expect(send.mock.calls.map(([cmd]) => cmd.game)).toEqual([0, null, 0, null]);
    visibility.mockRestore();
});
