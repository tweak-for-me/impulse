import { describe, expect, it } from 'vitest';

import { scripted } from './fonts';

describe('the script', () => {
    it('puts its faces after the first font and keeps the rest once', () => {
        const vars: [string, string][] = [
            ['--font-ui', '"Chakra Petch", "Microsoft YaHei UI", sans-serif'],
            ['--unit', '4px'],
        ];
        expect(scripted(vars, 'cjk_sc')).toEqual([
            [
                '--font-ui',
                '"Chakra Petch", "Microsoft YaHei UI", "PingFang SC", "Noto Sans CJK SC", sans-serif',
            ],
            ['--unit', '4px'],
        ]);
        expect(scripted(vars, 'default')).toBe(vars);
    });
});
