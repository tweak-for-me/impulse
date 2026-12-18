import type { MapAction, MapPin, MapScene } from '@/api';
import { serveMapLocally } from './map';
import { receive } from './store';

const ground = { name: 'Frontier', size: 256, min: 0, max: 6, bounds: null };
const groups = ['Camps', 'Towers', 'Caches', 'Springs'].map((name, i) => ({
    name,
    category: 'Hills',
    color: [0xf8a55f, 0xa893fc, 0xb4d773, 0x65d5ff][i]!,
    shown: true,
}));
const place = (id: number): MapPin => {
    const group = id % groups.length;
    return {
        id,
        name: `${groups[group]!.name} ${id}`,
        group,
        color: groups[group]!.color,
        at: [(0.5 + (id % 100)) / 100, (0.5 + Math.floor(id / 100)) / 100],
        icon: null,
        teleport: true,
    };
};
function world(): MapScene {
    return {
        name: 'Ashfall Hills',
        background: 0x1c222c,
        groups,
        sets: [ground, { ...ground, name: 'Night' }],
        labels: [{ text: 'North ridge', at: [0.5, 0.35], color: 0xffffff, size: 16, zoom: [0, 7] }],
        regions: [
            {
                name: 'Ridge',
                color: 0x86cfbd,
                thickness: 2,
                zoom: [0, 7],
                outlines: [
                    [
                        [0.25, 0.5],
                        [0.4, 0.25],
                        [0.6, 0.35],
                        [0.75, 0.5],
                    ],
                ],
            },
        ],
        pins: Array.from({ length: 10_000 }, (_, id) => place(id)),
    };
}

function tile(path: string): Promise<Blob> {
    const canvas = document.createElement('canvas');
    canvas.width = canvas.height = ground.size;
    const ctx = canvas.getContext('2d')!;
    ctx.fillStyle = path.startsWith('tile/1/') ? '#182031' : '#304744';
    ctx.fillRect(0, 0, canvas.width, canvas.height);
    ctx.strokeStyle = '#546570';
    for (let i = 0; i < canvas.width; i += 32) ctx.strokeRect(i, i, 32, 32);
    ctx.strokeRect(0, 0, canvas.width, canvas.height);
    return new Promise((resolve, reject) =>
        canvas.toBlob((blob) => (blob ? resolve(blob) : reject())),
    );
}

let data: MapScene | undefined;
let scene = 1;
let revision = 1;
let run = 0;
let live = false;
let watching = false;
let timer: number | undefined;
let target: number | null = null;
let position: [number, number] = [0.5, 0.5];
const lost = new URLSearchParams(location.search).has('lost');
const found = new Set<number>();

function player() {
    const pin = target === null ? null : data?.pins[target];
    receive({
        type: 'player',
        game: 0,
        scene,
        run: live ? run : null,
        at: live && !lost ? position : null,
        target,
        heading: 0,
        fresh: true,
        teleport: live,
        tracking: live,
        height: live && !lost,
        shot: live && !lost,
        busy: false,
        distance:
            pin && !lost
                ? Math.hypot(pin.at[0] - position[0], pin.at[1] - position[1]) * 10000
                : null,
    });
}
function publish() {
    receive({ type: 'map', game: 0, base: 1, scene, progress: revision, error: null });
    player();
}
function move() {
    window.clearInterval(timer);
    if (!watching || !live || lost) return;
    timer = window.setInterval(() => {
        position = [position[0], (position[1] + 0.9998) % 1];
        player();
    }, 250);
}
export function mapRun(on: boolean) {
    live = on;
    run++;
    target = null;
    if (watching) player();
    move();
}
export function watchDemo(game: number | null) {
    watching = game === 0;
    move();
    if (!watching) return;
    data ??= world();
    const map = data;
    serveMapLocally({
        scene: async () => map,
        progress: async () => ({ found: [...found], done: found.size, total: map.pins.length }),
        image: async (_, path) => tile(path),
        card: async (_, id) => ({
            description: map.pins[id]!.name,
            position: [...map.pins[id]!.at, 12],
        }),
    });
    publish();
}
export function actDemo(action: MapAction) {
    if (!watching || !data || ('run' in action && action.run !== run)) return;
    switch (action.type) {
        case 'found':
            if (action.on) found.add(action.pin);
            else found.delete(action.pin);
            if (action.on && target === action.pin) target = null;
            revision++;
            break;
        case 'track':
            target = action.pin;
            break;
        case 'stop':
            target = null;
            break;
        case 'teleport':
            position = data.pins[action.pin]!.at;
            break;
        case 'pin_here': {
            const id = data.pins.length;
            data = {
                ...data,
                pins: [
                    ...data.pins,
                    { ...place(id), at: position, name: `My pin ${id}`, group: null },
                ],
            };
            scene++;
            watchDemo(0);
            return;
        }
    }
    publish();
}
