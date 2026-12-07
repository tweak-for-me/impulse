import { describe, expect, it } from 'vitest';

import { columns, type Shown } from './sections';

const section = (name: string, cheats: number): Shown => ({
    section: { name, pinned: false, cheats: [] },
    cheats: Array.from({ length: cheats }, (_, cheat) => cheat),
});

describe('columns', () => {
    it('cuts in reading order where the rows come closest', () => {
        const [left, right] = columns([
            section('a', 1),
            section('b', 4),
            section('c', 3),
            section('d', 1),
        ]);
        expect(left.map((one) => one.section.name)).toEqual(['a', 'b']);
        expect(right.map((one) => one.section.name)).toEqual(['c', 'd']);
    });

    it('keeps a lone section in the first column', () => {
        const [left, right] = columns([section('a', 5)]);
        expect(left).toHaveLength(1);
        expect(right).toHaveLength(0);
    });
});
