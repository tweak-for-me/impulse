import { shallowReactive, shallowReadonly } from 'vue';

import type { Command, View } from '@/api';

import { initial, isOnline, reduce, type State } from './state';

const RETRY_FIRST = 1000;
const RETRY_LAST = 10_000;

// Field by field: a values view re-renders what reads the values, not the whole page.
const state = shallowReactive<State>({ ...initial });
const shown = shallowReadonly(state) as State;
let socket: WebSocket | null = null;
let retryTimer: number | null = null;
let local: ((command: Command) => void) | null = null;
/** The game the Map screen wants to watch, and what this socket was last told. */
let wanted: number | null = null;
let told: number | null = null;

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
    told = null;
    update({ link, opened: null, values: null, run: null, map: null, player: null });
}

/** Tells the app what this page watches: the wanted game while the page is shown, nothing otherwise or off the link. */
function syncWatch(): void {
    if (!isOnline(state)) {
        told = null;
        return;
    }
    const game = document.visibilityState === 'visible' ? wanted : null;
    if (game === told) return;
    told = game;
    update({ map: null, player: null });
    send({ type: 'watch_map', game });
}

/** The Map screen's demand for `game`'s map; `null` releases it. Sent after the hello, again on a new socket and as the
 * page comes back, released while it is hidden. */
export function watchMap(game: number | null): void {
    wanted = game;
    syncWatch();
}

document.addEventListener('visibilitychange', syncWatch);

/** The newest of each view, read only. */
export function useSession(): State {
    return shown;
}

/** A view from the app; the demo feeds them too. The link is up once the app said hello on it. */
export function receive(view: View): void {
    if ((view.type === 'map' || view.type === 'player') && view.game !== told) return;
    if (view.type === 'player' && view.scene !== state.map?.scene) return;
    if (view.type === 'map' && view.scene !== state.map?.scene) state.player = null;
    update(reduce(view));
    if (view.type === 'hello') {
        update({ link: 'open', opened: Date.now(), refused: false });
        syncWatch();
    }
}

/** A game's cover, served once the window has shown it. */
export const coverOf = (game: number): string => `/art/${game}`;

/** Dropped unless online: the views that come back with the link are the truth. */
export function send(command: Command): void {
    if (!isOnline(state)) return;
    if (local) local(command);
    else if (socket?.readyState === WebSocket.OPEN) socket.send(JSON.stringify(command));
}

/** The demo answers the commands itself. */
export function answerLocally(answer: (command: Command) => void): void {
    local = answer;
}

/** Pairs with the code the address brought (the QR code's), out of the address bar first; `true` if taken. */
async function pair(): Promise<boolean> {
    const code = location.hash.slice(1);
    if (!code) return false;
    history.replaceState(null, '', location.pathname + location.search);
    const answer = await fetch('/pair', { method: 'POST', body: code }).catch(() => null);
    update({ refused: !answer?.ok });
    return answer?.ok ?? false;
}

/** Pairs, then keeps one socket open. */
export async function connect(): Promise<void> {
    await pair();
    open(RETRY_FIRST);
    // A code scanned into this tab changes only the fragment; its cookie needs a new socket.
    window.addEventListener('hashchange', async () => {
        if (!(await pair())) return;
        const old = socket;
        socket = null;
        old?.close();
        unlink('connecting');
        open(RETRY_FIRST);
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
