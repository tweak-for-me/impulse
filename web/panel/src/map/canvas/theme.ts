/** The theme's tokens the canvas paints non-data parts with, read from the page so a theme change shows. */
export interface Theme {
    stage: string;
    text: string;
    accent: string;
    target: string;
    font: string;
    stageLight: number;
    textLight: number;
}

/** The relative lightness of `#rgb` or `#rrggbb[aa]`, 0 to 1; `fallback` for anything else. */
export function lightness(css: string, fallback: number): number {
    const digits = /^#([0-9a-f]{3}|[0-9a-f]{6}|[0-9a-f]{8})$/i.exec(css)?.[1];
    if (!digits) return fallback;
    const full = digits.length === 3 ? [...digits].map((digit) => digit + digit).join('') : digits;
    return lightOf(Number.parseInt(full.slice(0, 6), 16));
}

/** The relative lightness of an RGB integer, 0 to 1. */
export function lightOf(color: number): number {
    const red = (color >> 16) & 255;
    const green = (color >> 8) & 255;
    const blue = color & 255;
    return (0.2126 * red + 0.7152 * green + 0.0722 * blue) / 255;
}

export function readTheme(canvas: HTMLCanvasElement): Theme {
    const style = getComputedStyle(canvas);
    const token = (name: string) => style.getPropertyValue(name).trim();
    const stage = token('--stage-base');
    const text = token('--text-1');
    return {
        stage,
        text,
        accent: token('--accent-base'),
        target: token('--warning-base'),
        font: style.fontFamily,
        stageLight: lightness(stage, 0),
        textLight: lightness(text, 1),
    };
}

/** The theme's stage or text color, whichever reads better on a data color. */
export function inkOn(color: number, theme: Theme): string {
    const light = lightOf(color);
    return Math.abs(theme.stageLight - light) >= Math.abs(theme.textLight - light)
        ? theme.stage
        : theme.text;
}

const colors = new Map<number, string>();

/** A data color: an RGB integer as CSS. */
export function hex(color: number): string {
    let css = colors.get(color);
    if (css === undefined) {
        css = `#${(color & 0xffffff).toString(16).padStart(6, '0')}`;
        colors.set(color, css);
    }
    return css;
}
