import { afterEach, expect, it, vi } from 'vitest';

import { mapImage, readCard, readProgress, readScene } from './map';

afterEach(() => vi.unstubAllGlobals());

const json = (body: unknown) => ({ ok: true, headers: new Headers(), json: async () => body });

it('joins the same snapshot across a multibyte page boundary', async () => {
    const scene = { sets: [], groups: [], pins: [], name: '家' };
    const bytes = new TextEncoder().encode(JSON.stringify(scene));
    const cut = bytes.indexOf(0xe5) + 1;
    const fetched = vi.fn(
        async (path: string) =>
            new Response(path.endsWith('/1') ? bytes.slice(cut) : bytes.slice(0, cut), {
                headers: { 'X-Map-Pages': '2' },
            }),
    );
    vi.stubGlobal('fetch', fetched);
    const signal = new AbortController().signal;
    expect(await readScene(9, signal)).toEqual(scene);
    expect(fetched).toHaveBeenLastCalledWith('/map/9/scene/1', { signal, cache: 'no-store' });
    vi.stubGlobal('fetch', async () => new Response(null, { headers: { 'X-Map-Pages': '999' } }));
    await expect(readScene(9, signal)).rejects.toThrow('page count');
});

it('reads each resource of a scene, without caching, with the caller’s signal', async () => {
    const fetched = vi.fn(async (_path: string) =>
        json({ pins: [], sets: [], groups: [], found: [], total: 0, done: 0 }),
    );
    vi.stubGlobal('fetch', fetched);
    const signal = new AbortController().signal;
    await readScene(4, signal);
    await readProgress(4, 9, signal);
    await readCard(4, 7, signal);
    expect(fetched.mock.calls.map(([path]) => path)).toEqual([
        '/map/4/scene',
        '/map/4/progress/9',
        '/map/4/pin/7',
    ]);
    expect(fetched).toHaveBeenCalledWith('/map/4/scene', { signal, cache: 'no-store' });
});

it('rejects an answer that is not the app’s, and a status that is not ok', async () => {
    const signal = new AbortController().signal;
    vi.stubGlobal('fetch', async () => json({}));
    await expect(readScene(1, signal)).rejects.toThrow('malformed');
    vi.stubGlobal('fetch', async () => ({ ok: false, status: 404 }));
    await expect(readProgress(1, 1, signal)).rejects.toThrow('404');
});

it('cancels a read with its signal', async () => {
    vi.stubGlobal('fetch', (_: string, init: RequestInit) => {
        return new Promise((_resolve, reject) =>
            init.signal?.addEventListener('abort', () =>
                reject(new DOMException('', 'AbortError')),
            ),
        );
    });
    const control = new AbortController();
    const read = readScene(1, control.signal);
    control.abort();
    await expect(read).rejects.toThrow();
});

it('asks only for tiles and icons, by number', async () => {
    const fetched = vi.fn(async (_path: string) => ({
        ok: true,
        blob: async () => new Blob(['x']),
    }));
    vi.stubGlobal('fetch', fetched);
    const signal = new AbortController().signal;
    const image = mapImage(3);
    await image('tile/0/2/1/1', signal);
    await image('icon/12', signal);
    expect(fetched.mock.calls.map(([path]) => path)).toEqual([
        '/map/3/tile/0/2/1/1',
        '/map/3/icon/12',
    ]);
    for (const path of [
        'scene',
        '../x',
        'tile/0/2/1',
        'icon/1/../2',
        'https://x.test/a',
        'tile/a/b/c/d',
    ])
        await expect(image(path, signal)).rejects.toThrow('not an image');
    expect(fetched).toHaveBeenCalledTimes(2);
});
