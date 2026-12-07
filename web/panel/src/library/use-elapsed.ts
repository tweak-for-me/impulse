import { computed, type MaybeRefOrGetter, onScopeDispose, ref, toValue, watch } from 'vue';

/** Whole seconds since `since` (Unix seconds); ticks once a second, and only while `ticking`. */
export function useElapsed(
    since: MaybeRefOrGetter<number | null>,
    ticking: MaybeRefOrGetter<boolean>,
) {
    const now = ref(Date.now());
    let timer: number | undefined;
    const stop = () => window.clearInterval(timer);
    watch(
        () => toValue(ticking),
        (on) => {
            stop();
            now.value = Date.now();
            if (on) timer = window.setInterval(() => (now.value = Date.now()), 1000);
        },
        { immediate: true },
    );
    onScopeDispose(stop);
    return computed(() => {
        const start = toValue(since);
        return start === null ? null : Math.max(0, Math.floor(now.value / 1000) - start);
    });
}
