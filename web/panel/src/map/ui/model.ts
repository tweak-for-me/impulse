import type { MapGroup, MapPin, MapScene } from '@/api';
import type { Camera } from '../canvas/types';

export type Progress = 'all' | 'missing' | 'found';

export type LocalView = Filters & {
    base: number;
    camera?: Camera;
    tileSet: number;
    labels: boolean;
    regions: boolean;
};

/** A scene's pins as the search reads them, built once per scene. */
export type Index = {
    /** Lowercase name, group and category of each pin, by its place in `scene.pins`. */
    text: string[];
    byId: Map<number, MapPin>;
    /** Pins in each group. */
    counts: number[];
};

export type Filters = {
    query: string;
    progress: Progress;
    /** The groups whose pins show; a pin of no group always does. */
    groups: ReadonlySet<number>;
};

export function indexOf(scene: MapScene): Index {
    const counts = scene.groups.map(() => 0);
    const byId = new Map<number, MapPin>();
    const text = scene.pins.map((pin) => {
        byId.set(pin.id, pin);
        const group = pin.group === null ? undefined : scene.groups[pin.group];
        if (pin.group !== null && group) counts[pin.group] = (counts[pin.group] ?? 0) + 1;
        return `${pin.name}\n${group?.name ?? ''}\n${group?.category ?? ''}`.toLowerCase();
    });
    return { text, byId, counts };
}

/** The groups the map shows before the user chooses. */
export function shownGroups(scene: MapScene): Set<number> {
    const shown = new Set<number>();
    scene.groups.forEach((group, at) => {
        if (group.shown) shown.add(at);
    });
    return shown;
}

/** The pins that pass the search, the progress filter and the group choice, in the scene's order. */
export function filterPins(
    scene: MapScene,
    index: Index,
    found: ReadonlySet<number>,
    filters: Filters,
): MapPin[] {
    const wanted = filters.query.trim().toLowerCase();
    return scene.pins.filter((pin, at) => {
        if (pin.group !== null && !filters.groups.has(pin.group)) return false;
        if (filters.progress !== 'all' && found.has(pin.id) !== (filters.progress === 'found'))
            return false;
        return !wanted || (index.text[at] ?? '').includes(wanted);
    });
}

export type GroupRow =
    | { key: string; title: string }
    | { key: string; index: number; group: MapGroup; count: number };

/** The groups under their categories, in the order each category first appears. */
export function groupRows(scene: MapScene, index: Index): GroupRow[] {
    const byCategory = new Map<string, number[]>();
    scene.groups.forEach((group, at) => {
        const list = byCategory.get(group.category);
        if (list) list.push(at);
        else byCategory.set(group.category, [at]);
    });
    const rows: GroupRow[] = [];
    for (const [category, members] of byCategory) {
        if (category) rows.push({ key: `category:${category}`, title: category });
        for (const at of members) {
            const group = scene.groups[at];
            if (group)
                rows.push({ key: `group:${at}`, index: at, group, count: index.counts[at] ?? 0 });
        }
    }
    return rows;
}

/** A data color (an RGB integer) as CSS. */
export const css = (color: number): string =>
    `#${(color & 0xffffff).toString(16).padStart(6, '0')}`;
