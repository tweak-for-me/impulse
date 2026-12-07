/** The desktop's collection glyphs by the key the app sends, as literal classes the icon plugin finds. */
const GLYPHS: Record<string, string> = {
    swords: 'icon-[lucide--swords]',
    shield: 'icon-[lucide--shield]',
    heart: 'icon-[lucide--heart]',
    zap: 'icon-[lucide--zap]',
    skull: 'icon-[lucide--skull]',
    crosshair: 'icon-[lucide--crosshair]',
    flame: 'icon-[lucide--flame]',
    gem: 'icon-[lucide--gem]',
    coins: 'icon-[lucide--coins]',
    rocket: 'icon-[lucide--rocket]',
    ghost: 'icon-[lucide--ghost]',
    crown: 'icon-[lucide--crown]',
};

/** An unknown key shows the first, as on the desktop. */
export const glyphOf = (key: string): string => GLYPHS[key] ?? 'icon-[lucide--swords]';
