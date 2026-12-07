import { computed, onScopeDispose, shallowRef, watch } from 'vue';

/** How long a control keeps showing what it sent while the app has not shown it back. */
const LIFE_MS = 1500;

/**
 * What a control shows: its own draft, set when the user acts, else the app's `view`. A draft ends when `view`
 * equals it (an older echo does not end a newer draft) or `LIFE_MS` after it was set; a held one (a drag) lasts
 * until it is set again unheld.
 */
export function useDraft<T>(view: () => T | undefined) {
    const draft = shallowRef<{ value: T; held: boolean } | null>(null);
    let timer: number | undefined;

    function show(value: T, held = false): void {
        draft.value = { value, held };
        window.clearTimeout(timer);
        if (!held) timer = window.setTimeout(() => (draft.value = null), LIFE_MS);
    }

    watch([draft, view], ([now, echo]) => {
        if (now && !now.held && now.value === echo) {
            window.clearTimeout(timer);
            draft.value = null;
        }
    });
    onScopeDispose(() => window.clearTimeout(timer));

    return { shown: computed(() => (draft.value ? draft.value.value : view())), show };
}
