import type { CheatRow, Command, Game, PanelScript, RunState } from '@/api';
import { VERSION } from '@/api';

import themes from './demo-theme.json';
import type { Ready } from './state';
import { answerLocally, opened, receive } from './store';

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
    keys: [],
    control,
    parent: null,
    ...more,
});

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
        'Add Gold',
        { kind: 'number', min: 0, max: 99999, step: 100, apply: true },
        { instructions: 'Open the inventory first.', keys: ['F6'] },
    ),
    row('Item Weight', { kind: 'number', min: 0, max: 10, step: 1, apply: false }),
    row(
        'Time of Day',
        { kind: 'selection', options: ['Dawn', 'Noon', 'Dusk', 'Night'] },
        { keys: ['← F7', '→ F8'] },
    ),
    row('Save Position', { kind: 'button' }, { keys: ['F9'] }),
    row('Jump Height', { kind: 'slider', min: 1, max: 5, step: 1 }, { parent: 3 }),
    row('Fly Mode', { kind: 'none' }),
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
let values = [1, 0, 1.5, 1, 0, 2, 1, 0, 2, 0];
let sheet = 1;
let since: number | null = null;

/** The window's sections: pinned first, then by category. */
function sectioned(): Ready {
    const pinned = cheats.flatMap((one, index) => (one.pinned ? [index] : []));
    return {
        ...ready,
        sections: [
            ...(pinned.length ? [{ name: 'Pinned', pinned: true, cheats: pinned }] : []),
            { name: 'Player', pinned: false, cheats: [0, 1, 2, 3, 8] },
            { name: 'Inventory', pinned: false, cheats: [4, 5] },
            { name: 'World', pinned: false, cheats: [6, 7, 9] },
        ],
    };
}

const library = () => receive({ type: 'library', games: games.map((one) => ({ ...one })) });

/** A child waits while its parent is off. */
const sendValues = () =>
    receive({
        type: 'values',
        sheet,
        values,
        waits: cheats.map(({ parent }) => parent !== null && !values[parent]),
    });

function sendTrainer(): void {
    sheet += 1;
    const game = games.find((one) => one.open)?.game ?? null;
    const trainer = game === 0 ? sectioned() : ({ state: 'none' } as const);
    receive({ type: 'trainer', sheet, game, trainer });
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
}

/** The app's answers, as far as a page can play them. */
function answer(command: Command): void {
    const note = (text: string) => receive({ type: 'note', text });
    switch (command.type) {
        case 'open':
            open(command.game);
            break;
        case 'favorite':
            for (const game of games)
                if (game.game === command.game) game.favorite = !game.favorite;
            library();
            break;
        case 'start':
            // The app opens the game it starts.
            open(command.game);
            sendRun('starting', command.game);
            setTimeout(() => sendRun('live', command.game), 1200);
            break;
        case 'stop':
            sendRun('stopping', command.game);
            setTimeout(() => sendRun('idle', null), 800);
            break;
        case 'set':
            values = values.map((value, index) =>
                index === command.cheat ? command.value : value,
            );
            sendValues();
            break;
        case 'press':
            note(`${cheats[command.cheat]?.name} activated.`);
            break;
        case 'pin': {
            const one = cheats[command.cheat];
            if (one) one.pinned = !one.pinned;
            sendTrainer();
            break;
        }
        case 'reset':
            values = values.map((value, index) =>
                cheats[index]?.control.kind === 'toggle' ? 0 : value,
            );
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
    opened();
    receive({ type: 'hello', version: VERSION });
    receive({ type: 'theme', vars: theme as [string, string][] });
    receive({ type: 'locale', tag, layers: [], script: SCRIPTS[tag] ?? 'default' });
    sendRun(query.get('run') === 'live' ? 'live' : 'idle', query.get('run') === 'live' ? 0 : null);
    sendTrainer();
}
