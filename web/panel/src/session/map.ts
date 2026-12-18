import type { MapAction, MapCard, MapProgress, MapScene } from '@/api';

import { send } from './store';

/** What the map reads answer, over HTTP from the app; the demo plays them. Every read takes the signal that cancels it. */
export type MapSource = {
    scene(scene: number, signal: AbortSignal): Promise<MapScene>;
    progress(scene: number, revision: number, signal: AbortSignal): Promise<MapProgress>;
    card(scene: number, pin: number, signal: AbortSignal): Promise<MapCard>;
    image(scene: number, path: string, signal: AbortSignal): Promise<Blob>;
};

export const tileSetKey = (set: number) => `tile/${set}/`;
export const tileKey = (set: number, level: number, column: number, row: number) =>
    `${tileSetKey(set)}${level}/${column}/${row}`;
export const iconKey = (icon: number) => `icon/${icon}`;

const IMAGE = /^(?:tile(?:\/\d{1,10}){4}|icon\/\d{1,10})$/;

async function get(path: string, signal: AbortSignal): Promise<Response> {
    const answer = await fetch(path, { signal, cache: 'no-store' });
    if (!answer.ok) throw new Error(`${path}: ${answer.status}`);
    return answer;
}

const whole = (value: number): number => {
    if (!Number.isSafeInteger(value) || value < 0) throw new RangeError(`not a handle: ${value}`);
    return value;
};

const remote: MapSource = {
    async scene(scene, signal) {
        const path = `/map/${whole(scene)}/scene`;
        const response = await get(path, signal);
        const pages = Number(response.headers.get('X-Map-Pages') ?? 1);
        if (!Number.isInteger(pages) || pages < 1 || pages > 4)
            throw new RangeError('bad page count');
        let read: MapScene;
        if (pages === 1) read = await response.json();
        else {
            // A page boundary can split a UTF-8 character.
            const decoder = new TextDecoder();
            let text = decoder.decode(await response.arrayBuffer(), { stream: true });
            for (let page = 1; page < pages; page++) {
                const part = await get(`${path}/${page}`, signal);
                text += decoder.decode(await part.arrayBuffer(), { stream: page + 1 < pages });
            }
            read = JSON.parse(text);
        }
        if (!Array.isArray(read?.pins) || !Array.isArray(read.sets) || !Array.isArray(read.groups))
            throw new TypeError('the scene is malformed');
        return read;
    },
    async progress(scene, revision, signal) {
        const read = (await (
            await get(`/map/${whole(scene)}/progress/${whole(revision)}`, signal)
        ).json()) as MapProgress;
        if (!Array.isArray(read?.found)) throw new TypeError('the progress is malformed');
        return read;
    },
    async card(scene, pin, signal) {
        return (await (
            await get(`/map/${whole(scene)}/pin/${whole(pin)}`, signal)
        ).json()) as MapCard;
    },
    async image(scene, path, signal) {
        if (!IMAGE.test(path)) throw new RangeError(`not an image of the map: ${path}`);
        return (await get(`/map/${whole(scene)}/${path}`, signal)).blob();
    },
};

let source: MapSource = remote;

/** The demo answers the reads itself. */
export function serveMapLocally(local: MapSource): void {
    source = local;
}

export const readScene = (scene: number, signal: AbortSignal): Promise<MapScene> =>
    source.scene(scene, signal);

export const readProgress = (
    scene: number,
    revision: number,
    signal: AbortSignal,
): Promise<MapProgress> => source.progress(scene, revision, signal);

export const readCard = (scene: number, pin: number, signal: AbortSignal): Promise<MapCard> =>
    source.card(scene, pin, signal);

/** The scene's tiles and icons for the canvas: `tile/<set>/<z>/<x>/<y>` or `icon/<id>`. */
export const mapImage =
    (scene: number) =>
    (path: string, signal: AbortSignal): Promise<Blob> =>
        source.image(scene, path, signal);

/** A request for the app, which checks it again against the run and the scene it holds; dropped unless online. */
export function sendMap(scene: number, action: MapAction): void {
    send({ type: 'map', scene, action });
}
