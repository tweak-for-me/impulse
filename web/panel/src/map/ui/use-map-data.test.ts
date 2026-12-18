import { flushPromises, mount } from '@vue/test-utils';
import { expect, it, vi } from 'vitest';
import { nextTick } from 'vue';

import { type MapProgress, VERSION, type View } from '@/api';
import { serveMapLocally } from '@/session/map';
import { answerLocally, receive } from '@/session/store';
import { useMapData } from './use-map-data';

it('recovers on newer progress without clearing renderer errors or reusing stale reads', async () => {
    const send = vi.fn();
    answerLocally(send);
    receive({ type: 'hello', version: VERSION });
    const requests: { signal: AbortSignal; resolve: (progress: MapProgress) => void }[] = [];
    const scene = vi.fn();
    serveMapLocally({
        scene: async (id, signal) => scene(id, signal),
        progress: async (_, revision, signal) => {
            if (revision === 1) throw new Error('expired');
            return new Promise((resolve) => requests.push({ signal, resolve }));
        },
        card: vi.fn(),
        image: vi.fn(),
    });
    let data!: ReturnType<typeof useMapData>;
    const owner = mount({
        setup() {
            data = useMapData(0);
            return () => null;
        },
    });
    const map = {
        type: 'map',
        game: 0,
        base: 3,
        scene: 3,
        progress: 1,
        error: null,
    } satisfies View;
    receive(map);
    await flushPromises();
    expect(data.progressFailed.value).toBe(true);
    receive({ ...map, progress: 2 });
    await nextTick();
    const current = { found: [0], done: 1, total: 2 };
    requests[0]!.resolve(current);
    await flushPromises();
    expect(data.progressFailed.value).toBe(false);
    expect(data.progress.value).toBe(current);
    expect(scene).toHaveBeenCalledTimes(1);
    receive({ ...map, progress: 3 });
    await nextTick();
    receive({ ...map, scene: 4, progress: 4 });
    await nextTick();
    expect(requests[1]!.signal.aborted).toBe(true);
    data.failed.value = true;
    requests[2]!.resolve(current);
    requests[1]!.resolve({ found: [], done: 0, total: 1 });
    await flushPromises();
    expect(data.progress.value).toBe(current);
    expect(data.failed.value).toBe(true);
    owner.unmount();
    expect(requests[2]!.signal.aborted).toBe(true);
    expect(scene.mock.lastCall?.[1].aborted).toBe(true);
    expect(send).toHaveBeenLastCalledWith({ type: 'watch_map', game: null });
});
