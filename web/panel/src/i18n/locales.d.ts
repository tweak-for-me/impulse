/** Each `locales/<tag>.ftl` by tag, its `panel-*` messages only (`locales.ts`). */
declare module 'virtual:panel-locales' {
    export const ids: string[];
    const sources: Record<string, string>;
    export default sources;
}
