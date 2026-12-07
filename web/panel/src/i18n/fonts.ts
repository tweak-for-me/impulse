import type { PanelScript } from '@/api';

/** Han forms differ by language: each script's own faces, by platform. */
const FACES: Record<PanelScript, string[]> = {
    default: [],
    ja: ['"Yu Gothic UI"', '"Hiragino Sans"', 'Meiryo', '"Noto Sans CJK JP"', '"Noto Sans JP"'],
    cjk_sc: ['"Microsoft YaHei UI"', '"PingFang SC"', '"Noto Sans CJK SC"'],
    cjk_tc: ['"Microsoft JhengHei UI"', '"PingFang TC"', '"Noto Sans CJK TC"', '"Noto Sans TC"'],
};
const FONTS = new Set(['--font-ui', '--font-mono']);

/** The theme with the script's faces right after each font's first: Latin stays the theme's, Han the language's. */
export function scripted(vars: [string, string][], script: PanelScript): [string, string][] {
    const faces = FACES[script];
    if (faces.length === 0) return vars;
    return vars.map(([name, value]) => {
        if (!FONTS.has(name)) return [name, value];
        const [first = '', ...rest] = value.split(',').map((family) => family.trim());
        return [
            name,
            [first, ...faces, ...rest.filter((family) => !faces.includes(family))].join(', '),
        ];
    });
}
