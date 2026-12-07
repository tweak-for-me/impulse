import { type Ref, readonly, ref } from 'vue';

const media = new Map<string, Ref<boolean>>();

/** Whether `query` matches; one listener per query for the page. */
function useMedia(query: string): Readonly<Ref<boolean>> {
    let matches = media.get(query);
    if (!matches) {
        const list = matchMedia(query);
        const shared = ref(list.matches);
        list.addEventListener('change', (event) => {
            shared.value = event.matches;
        });
        media.set(query, shared);
        matches = shared;
    }
    return readonly(matches);
}

/** From 900 px: the library a sidebar, the session and the run in the game's header, rows trail their controls. */
export const useWide = () => useMedia('(min-width: 900px)');

/** From 1280 px the sections take two columns: narrower, a trailing control leaves the name no room. */
export const useTwoColumns = () => useMedia('(min-width: 1280px)');
