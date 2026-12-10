import { type Game, type Sheet, VERSION, type View } from '@/api';

type Of<T extends View['type']> = Extract<View, { type: T }>;

/** A sheet whose cheats arrived. */
export type Ready = Extract<Sheet, { state: 'ready' }>;

export type Run = Of<'run'>;

export type Trainer = Of<'trainer'>;

/** `lost`: never opened, or the server is gone; retried either way. */
export type Link = 'connecting' | 'open' | 'lost';

/** A sheet's values, and which of its cheats wait on their parent. */
export type Values = Of<'values'>;

/** The newest of each view the app sent; the panel keeps nothing else. */
export type State = {
    link: Link;
    /** When this socket's hello came (ms since the epoch): the connection's Since, gone with the socket. */
    opened: number | null;
    /** The code this page came with was refused: used, expired, or tried too often. */
    refused: boolean;
    hello: Of<'hello'> | null;
    theme: Of<'theme'> | null;
    locale: Of<'locale'> | null;
    games: Game[];
    trainer: Trainer | null;
    values: Values | null;
    run: Run | null;
    /** The newest note: the page shows each once, as it comes, the same words again too. */
    note: Of<'note'> | null;
};

export const initial: State = {
    link: 'connecting',
    opened: null,
    refused: false,
    hello: null,
    theme: null,
    locale: null,
    games: [],
    trainer: null,
    values: null,
    run: null,
    note: null,
};

/** What `view` changes. */
export function reduce(view: View): Partial<State> {
    switch (view.type) {
        case 'hello':
            return { hello: view };
        case 'theme':
            return { theme: view };
        case 'locale':
            return { locale: view };
        case 'library':
            return { games: view.games };
        case 'trainer':
            return { trainer: view };
        case 'values':
            return { values: view };
        case 'run':
            return { run: view };
        case 'note':
            return { note: view };
    }
}

/** The shown trainer's values: none until a values view names its sheet. */
export function valuesOf(state: State): Values | null {
    return state.values?.sheet === state.trainer?.sheet ? state.values : null;
}

/** The shown trainer's game is live and the socket is open: its controls act. */
export function isLive(state: State): boolean {
    return (
        state.link === 'open' &&
        state.run?.state === 'live' &&
        state.run.game === state.trainer?.game
    );
}

/** This socket's app said hello in our protocol: commands may go. */
export function isOnline(state: State): boolean {
    return state.link === 'open' && !isOutdated(state);
}

/** The app speaks another protocol: this page is older than the app. */
export function isOutdated(state: State): boolean {
    return state.hello !== null && state.hello.version !== VERSION;
}

/** The run is starting or live for `game`: the one a stop can end. */
export function isRunning(run: Run | null, game: Game): boolean {
    return run?.game === game.game && (run.state === 'starting' || run.state === 'live');
}
