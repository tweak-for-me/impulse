import type { Section } from '@/api';
import type { Ready, Values } from '@/session/state';
import { spot } from '@/shared/spot';

/** A section as the app sent it, with only the cheats the query leaves. */
export type Shown = { section: Section; cheats: number[] };

/** The sections the cheat names match `query` in: their order, their grouping, their wording. */
export function shownSections(ready: Ready, query: string): Shown[] {
    const matches = (cheat: number) => spot(ready.cheats[cheat]?.name ?? '', query) !== null;
    return ready.sections
        .map((section) => ({ section, cheats: section.cheats.filter(matches) }))
        .filter((shown) => shown.cheats.length > 0);
}

/** Two columns in reading order, cut where their rows (a head and its cheats) come closest. */
export function columns(shown: Shown[]): [Shown[], Shown[]] {
    const rows = (one: Shown) => one.cheats.length + 1;
    const total = shown.reduce((sum, one) => sum + rows(one), 0);
    let cut = 0;
    let best = Number.POSITIVE_INFINITY;
    let left = 0;
    shown.forEach((one, index) => {
        left += rows(one);
        const gap = Math.abs(total - 2 * left);
        if (gap < best) {
            best = gap;
            cut = index + 1;
        }
    });
    return [shown.slice(0, cut), shown.slice(cut)];
}

/** How many cheats the sections show: a cheat in two sections counts once. */
export function countShown(shown: Shown[]): number {
    return new Set(shown.flatMap((one) => one.cheats)).size;
}

/** How many of `cheats` are toggles, and how many of those are on; all the sheet's by default (the session's). */
export function countToggles(
    ready: Ready,
    values: Values | null,
    cheats: Iterable<number> = ready.cheats.keys(),
): { toggles: number; on: number } {
    let toggles = 0;
    let on = 0;
    for (const cheat of cheats) {
        if (ready.cheats[cheat]?.control.kind !== 'toggle') continue;
        toggles += 1;
        if (values?.values[cheat]) on += 1;
    }
    return { toggles, on };
}
