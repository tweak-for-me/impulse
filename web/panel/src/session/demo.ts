import type { CheatRow, Command, Game, Line, PanelScript, RunState, Section } from '@/api';
import { VERSION } from '@/api';

import { actDemo, mapRun, watchDemo } from './demo-map';
import themes from './demo-theme.json';
import type { Ready } from './state';
import { answerLocally, receive } from './store';

/** What the app names for the languages that are not Latin or Cyrillic. */
const SCRIPTS: Record<string, PanelScript> = { 'zh-CN': 'cjk_sc', 'zh-TW': 'cjk_tc', ja: 'ja' };

const row = (
    name: string,
    control: CheatRow['control'],
    more: Partial<CheatRow> = {},
): CheatRow => ({
    name,
    description: null,
    instructions: null,
    pinned: false,
    pinnable: true,
    keys: [],
    control,
    parent: null,
    depth: 0,
    actions: [],
    label: null,
    ...more,
});

/** A value's action, drawn on its row: never pinnable, never a row of its own. */
const action = (name: string, label: string, control: CheatRow['control']): CheatRow =>
    row(name, control, { label, pinnable: false });

const games: Game[] = [
    {
        game: 0,
        name: 'Ashfall Frontier',
        favorite: true,
        open: true,
        live: false,
        blocked: null,
        art: false,
    },
    {
        game: 1,
        name: 'Icarus',
        favorite: false,
        open: false,
        live: false,
        blocked: 'The trainer is not loaded yet.',
        art: false,
    },
    {
        game: 2,
        name: 'RimWorld',
        favorite: false,
        open: false,
        live: false,
        blocked: 'Not installed on this PC.',
        art: false,
    },
];

// Indexes matter: 4 waits on 3; 8 (Money) has the actions 9, 10 and 11; 15 and 16 are the unsupported line's.
const cheats: CheatRow[] = [
    row('Unlimited Health', { kind: 'toggle' }, { pinned: true, keys: ['F1'] }),
    row(
        'Unlimited Stamina',
        { kind: 'toggle' },
        { description: 'Never tire. Sprint and climb as long as you like.', keys: ['F2'] },
    ),
    row(
        'Movement Speed',
        { kind: 'slider', min: 0.5, max: 3, step: 0.25 },
        { keys: ['↓ F4', '↑ NUM 4'] },
    ),
    row('Super Jump', { kind: 'toggle' }, { keys: ['F3'] }),
    row(
        'Jump Height',
        { kind: 'slider', min: 1, max: 5, step: 1 },
        { parent: 3, depth: 1, pinnable: false },
    ),
    row(
        'Add Gold',
        { kind: 'number', min: 0, max: 99999, step: 100, apply: true, add: true, once: false },
        { instructions: 'Open the inventory first.', keys: ['F6'] },
    ),
    row('Item Weight', {
        kind: 'number',
        min: 0,
        max: 10,
        step: 1,
        apply: false,
        add: false,
        once: false,
    }),
    row('Ammo in Clip', {
        kind: 'number',
        min: 0,
        max: 999,
        step: 1,
        apply: false,
        add: false,
        once: true,
    }),
    row(
        'Money',
        { kind: 'number', min: 0, max: 999999, step: 250, apply: false, add: false, once: true },
        { actions: [9, 10, 11] },
    ),
    action('Money Freeze', 'Freeze', { kind: 'toggle' }),
    action('Money Set', '= 100000', { kind: 'button' }),
    action('Money Add', '+ 10000', { kind: 'button' }),
    row(
        'Time of Day',
        {
            kind: 'selection',
            options: ['Dawn', 'Noon', 'Dusk', 'Night'],
            presets: [],
            apply: false,
            add: false,
        },
        { keys: ['← F7', '→ F8'] },
    ),
    row('Save Position', { kind: 'button' }, { keys: ['F9'] }),
    row('Fly Mode', { kind: 'none' }, { pinnable: false }),
    row('Weather Script', { kind: 'none' }, { pinnable: false }),
    row('Quest Notes', { kind: 'none' }, { pinnable: false }),
    row(
        'Game Speed',
        {
            kind: 'selection',
            options: ['0.1x', '0.5x', '1x', '2x'],
            presets: [0.1, 0.5, 1, 2],
            apply: false,
            add: false,
        },
        { pinnable: false },
    ),
    row('Weather', { kind: 'readout', options: ['Clear', 'Rain', 'Storm'] }, { pinnable: false }),
];

const ready: Ready = {
    state: 'ready',
    sections: [],
    cheats,
    collections: [
        { name: 'Explore', icon: 'rocket' },
        { name: 'Boss fights', icon: 'skull' },
    ],
};
let values = [1, 0, 1.5, 0, 2, 0, 2, 0, 0, 0, 0, 0, -1, 0, 0, 0, 0, 1, 0];
const defaults = new Map<number, number>([
    [0, 0],
    [1, 0],
    [2, 1],
    [3, 0],
    [4, 1],
    [6, 0],
    [9, 0],
    [17, 1],
]);
// What the game holds, where the app can read it: a sparse projection beside `values`.
const reported = new Map<number, number>();
// A once write is not a value: the run takes it and the app shows what it took.
const sent = new Map<number, number>();
const refused = new Map<number, string>();
let sheet = 1;
let since: number | null = null;

const line = (cheat: number, level = 0): Line => ({ line: 'row', cheat, level });
const byIndex = <T>(found: Map<number, T>): [number, T][] =>
    [...found].sort(([one], [other]) => one - other);

/** Whether a cheat is pinned or has a pinned row up its `parent` chain. */
const inPinned = (index: number): boolean => {
    const one = cheats[index];
    return Boolean(one && (one.pinned || (one.parent !== null && inPinned(one.parent))));
};

/** What stays of a section's lines once the pinned families left: a group or fold with no line under it goes. */
function without(lines: Line[], gone: (cheat: number) => boolean): Line[] {
    const kept = lines.flatMap((one): Line[] => {
        if (one.line === 'row') return gone(one.cheat) ? [] : [one];
        if (one.line === 'unsupported') {
            const left = one.cheats.filter((cheat) => !gone(cheat));
            return left.length ? [{ ...one, cheats: left }] : [];
        }
        return [one];
    });
    return kept.filter((one, at) => {
        if (one.line !== 'group') return true;
        const next = kept[at + 1];
        return next !== undefined && (next.line !== 'group' || next.level > one.level);
    });
}

/** The window's sections: pinned first (a pinned row with its children, which leave their section), then by category. */
function sectioned(): Ready {
    const pinned = cheats.flatMap((_, index) => (inPinned(index) ? [line(index)] : []));
    const all: Section[] = [
        {
            key: 'player',
            name: 'Player',
            pinned: false,
            lines: [
                line(0),
                line(1),
                line(2),
                line(3),
                line(4, 0),
                { line: 'group', key: 'combat', name: 'Combat', level: 1 },
                line(6, 1),
                line(7, 1),
            ],
        },
        {
            key: 'inventory',
            name: 'Inventory',
            pinned: false,
            lines: [
                line(5),
                line(8),
                {
                    line: 'unsupported',
                    key: 'inventory/unsupported',
                    level: 0,
                    kinds: 'Lua, text',
                    cheats: [15, 16],
                },
            ],
        },
        {
            key: 'world',
            name: 'World',
            pinned: false,
            lines: [line(12), line(13), line(14), line(17), line(18)],
        },
    ];
    const rest = all.map((one) => ({ ...one, lines: without(one.lines, inPinned) }));
    return {
        ...ready,
        sections: [
            ...(pinned.length
                ? [{ key: 'pinned', name: 'Pinned', pinned: true, lines: pinned }]
                : []),
            ...rest.filter((one) => one.lines.length > 0),
        ],
    };
}

const library = () => receive({ type: 'library', games: games.map((one) => ({ ...one })) });

/** A child waits while its parent is off. */
function sendValues(): void {
    const active = [...defaults].some(([index, rest]) => values[index] !== rest);
    receive({
        type: 'values',
        sheet,
        values,
        reported: byIndex(reported),
        can_reset: active,
        can_collect: active,
        waits: cheats.map(({ parent }) => parent !== null && !values[parent]),
        sent: byIndex(sent),
        refused: byIndex(refused),
    });
}

function sendTrainer(): void {
    sheet += 1;
    const game = games.find((one) => one.open)?.game ?? null;
    const trainer = game === 0 ? sectioned() : ({ state: 'none' } as const);
    receive({ type: 'trainer', sheet, game, trainer });
    receive({ type: 'maps', game: game === 0 ? game : null });
    sendValues();
}

function open(game: number): void {
    for (const one of games) one.open = one.game === game;
    library();
    sendTrainer();
}

function sendRun(state: RunState, game: number | null): void {
    since = state === 'live' ? Math.floor(Date.now() / 1000) : state === 'idle' ? null : since;
    for (const one of games) one.live = state === 'live' && one.game === game;
    library();
    receive({ type: 'run', state, game, since, why: null });
    mapRun(state === 'live' && game === 0);
}

const isOnce = (cheat: number) => {
    const control = cheats[cheat]?.control;
    return control?.kind === 'number' && control.once;
};

/** The app's answers, as far as a page can play them. */
function answer(command: Command): void {
    const note = (text: string) => receive({ type: 'note', text });
    switch (command.type) {
        case 'watch_map':
            watchDemo(command.game);
            break;
        case 'map':
            actDemo(command.action);
            break;
        case 'open':
            open(command.game);
            break;
        case 'favorite':
            for (const game of games)
                if (game.game === command.game) game.favorite = !game.favorite;
            library();
            break;
        case 'start':
            sent.clear();
            refused.clear();
            reported.clear();
            // The app opens the game it starts.
            open(command.game);
            sendRun('starting', command.game);
            setTimeout(() => sendRun('live', command.game), 1200);
            break;
        case 'stop':
            sent.clear();
            refused.clear();
            reported.clear();
            sendValues();
            sendRun('stopping', command.game);
            setTimeout(() => sendRun('idle', null), 800);
            break;
        case 'set':
            refused.delete(command.cheat);
            if (isOnce(command.cheat)) sent.set(command.cheat, command.value);
            else {
                values = values.map((value, index) =>
                    index === command.cheat ? command.value : value,
                );
                if (reported.has(command.cheat)) reported.set(command.cheat, command.value);
            }
            sendValues();
            break;
        case 'press':
            // Money's actions: a set and a step over what it last took.
            if (command.cheat === 10) sent.set(8, 100000);
            else if (command.cheat === 11) sent.set(8, (sent.get(8) ?? 0) + 10000);
            else note(`${cheats[command.cheat]?.name} activated.`);
            sendValues();
            break;
        case 'pin': {
            const one = cheats[command.cheat];
            if (one?.pinnable) one.pinned = !one.pinned;
            sendTrainer();
            break;
        }
        case 'reset':
            values = values.map((value, index) => defaults.get(index) ?? value);
            sendValues();
            break;
        case 'collect':
            ready.collections = [...ready.collections, { name: command.name, icon: 'swords' }];
            sendTrainer();
            break;
        case 'apply':
            note(`${ready.collections[command.collection]?.name} applied.`);
            break;
        case 'forget':
            ready.collections = ready.collections.filter(
                (_, index) => index !== command.collection,
            );
            sendTrainer();
            break;
    }
}

/**
 * `pnpm dev`, then `/?demo` (`/?demo=fr`, `&theme=web`, `&mode=light`, `&run=live`): views as the app would send them,
 * and its answers to the commands, without the app.
 */
export function play(): void {
    const query = new URLSearchParams(location.search);
    const tag = query.get('demo') || 'en';
    const preset = query.get('theme') === 'web' ? 'web' : 'hud';
    const theme = themes[query.get('mode') === 'light' ? (`${preset}-light` as const) : preset];
    answerLocally(answer);
    receive({ type: 'hello', version: VERSION });
    receive({ type: 'theme', vars: theme as [string, string][] });
    receive({ type: 'locale', tag, layers: [], script: SCRIPTS[tag] ?? 'default' });
    const live = query.get('run') === 'live';
    if (live) {
        sent.set(7, 30).set(8, 99999);
        reported.set(5, 1200).set(18, 1);
        refused.set(3, 'The game did not take the write: its address moved.');
    }
    sendRun(live ? 'live' : 'idle', live ? 0 : null);
    sendTrainer();
}
