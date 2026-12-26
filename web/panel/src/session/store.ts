import { shallowReactive, shallowReadonly } from 'vue';

import type { Command, View } from '@/api';

import { themeFonts } from './fonts';
import { initial, isOnline, reduce, type State } from './state';

type MapWire = Extract<Command, { scene: number }>;
type MapView = Extract<View, { type: `map${string}` }>;
type MapEvent = MapView | 'offline' | 'leave';

const RETRY_FIRST = 1000;
const RETRY_LAST = 10_000;

// Field by field: a values view re-renders what reads the values, not the whole page.
const state = shallowReactive<State>({ ...initial });
const shown = shallowReadonly(state) as State;
let socket: WebSocket | null = null;
let mapFeed: ((event: MapEvent) => void) | null = null;
let pairing = false;
let retryTimer: number | null = null;
let local: ((command: Command) => void) | null = null;

function clearRetry(): void {
    if (retryTimer !== null) {
        window.clearTimeout(retryTimer);
        retryTimer = null;
    }
}

function update(patch: Partial<State>): void {
    Object.assign(state, patch);
}

/** The next socket sends every view again: until its hello, run and values come, nothing acts. */
function unlink(link: State['link']): void {
    mapFeed?.('offline');
    themeFonts([]);
    update({ link, opened: null, values: null, run: null, engines: null, maps: null });
}

/** The newest of each view, read only. */
export function useSession(): State {
    return shown;
}

const isMapView = (view: View): view is MapView => view.type.startsWith('map');

/** A view from the app; the demo feeds them too. The link is up once the app said hello on it. */
export function receive(view: View): void {
    if (isMapView(view)) {
        receiveMap(view);
        return;
    }
    if (view.type === 'theme' && isOnline(state)) themeFonts(view.fonts);
    update(reduce(view));
    if (view.type === 'hello') update({ link: 'open', opened: Date.now(), refused: false });
}

function receiveMap(view: MapView): void {
    if (!isOnline(state) || pairing) return;
    if (view.type === 'map_state' && view.game !== state.maps?.game) return;
    // Every `maps` renews the watch, the same game too: the app keeps a watch it has and replays its state and list.
    if (view.type === 'maps') update(reduce(view));
    mapFeed?.(view);
}

/** A game's cover, served once the window has shown it. */
export const coverOf = (game: number): string => `/art/${game}`;

/** Dropped unless online: the views that come back with the link are the truth. */
export function send(command: Exclude<Command, MapWire | { type: 'watch_map' }>): void {
    transmit(command);
}

function transmit(command: Command): void {
    if (!isOnline(state)) return;
    if (local) local(command);
    else if (socket?.readyState === WebSocket.OPEN) socket.send(JSON.stringify(command));
}

/** Only the current map screen can release or renew this socket's watch, or change its list. */
export function mapChannel(game: number, receive: (event: MapEvent) => void) {
    mapFeed?.('leave');
    let watching = false;
    const feed = (event: MapEvent) => {
        if (event === 'offline' || (typeof event !== 'string' && event.type === 'maps'))
            watching = false;
        if (typeof event !== 'string' && event.type !== 'maps' && !watching) return;
        receive(event);
    };
    mapFeed = feed;
    function watch(on: boolean): void {
        if (mapFeed !== feed || (!on && !watching)) return;
        if (on && (!isOnline(state) || state.maps?.game !== game || pairing)) return;
        watching = on;
        transmit({ type: 'watch_map', game: on ? game : null });
    }
    return {
        watch,
        send(command: MapWire): void {
            if (mapFeed === feed && watching) transmit(command);
        },
        close() {
            if (mapFeed !== feed) return;
            watch(false);
            mapFeed = null;
        },
    };
}

/** The demo answers the commands itself. */
export function answerLocally(answer: (command: Command) => void): void {
    local = answer;
}

/** A scan can change the cookie before the POST resolves. Retire the old connection first. */
async function pair(): Promise<void> {
    if (pairing) return;
    pairing = true;
    clearRetry();
    mapFeed?.('leave');
    const old = socket;
    socket = null;
    old?.close();
    unlink('connecting');
    while (location.hash.slice(1)) {
        const code = location.hash.slice(1);
        history.replaceState(null, '', location.pathname + location.search);
        const answer = await fetch('/pair', {
            method: 'POST',
            body: code,
            signal: AbortSignal.timeout(12_000),
            redirect: 'error',
        }).catch(() => null);
        update({ refused: !answer?.ok });
    }
    pairing = false;
    open(RETRY_FIRST);
}

/** Pairs, then keeps one socket open. */
export async function connect(): Promise<void> {
    await pair();
    window.addEventListener('hashchange', () => {
        if (location.hash.slice(1)) void pair();
    });
    // A phone drops sockets while asleep: try again as it wakes or comes back online.
    document.addEventListener('visibilitychange', () => {
        if (document.visibilityState === 'visible' && !socket) open(RETRY_FIRST);
    });
    window.addEventListener('online', () => {
        if (!socket) open(RETRY_FIRST);
    });
}

function open(retry: number): void {
    if (pairing) return;
    clearRetry();
    const scheme = location.protocol === 'https:' ? 'wss:' : 'ws:';
    const ws = new WebSocket(`${scheme}//${location.host}/ws`);
    socket = ws;
    let wasOpen = false;
    ws.onopen = () => {
        wasOpen = true;
    };
    ws.onmessage = (event) => {
        if (socket !== ws) return;
        try {
            receive(JSON.parse(event.data) as View);
        } catch {
            // A malformed frame is dropped rather than breaking the session loop.
        }
    };
    ws.onclose = () => {
        if (socket !== ws) return;
        socket = null;
        unlink(wasOpen ? 'connecting' : 'lost');
        const nextRetry = wasOpen ? RETRY_FIRST : Math.min(retry * 2, RETRY_LAST);
        retryTimer = window.setTimeout(() => {
            retryTimer = null;
            if (!socket) open(nextRetry);
        }, retry);
    };
}
