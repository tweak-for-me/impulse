import { computed, type MaybeRefOrGetter, ref, toValue, watch } from 'vue';

/** Whole seconds since `since` (Unix seconds); ticks once a second, and only while it is set. */
export function useElapsed(since: MaybeRefOrGetter<number | null>) {
    const now = ref(Date.now());
    watch(
        () => toValue(since) !== null,
        (on, _, onCleanup) => {
            now.value = Date.now();
            if (!on) return;
            const timer = window.setInterval(() => (now.value = Date.now()), 1000);
            onCleanup(() => window.clearInterval(timer));
        },
        { immediate: true },
    );
    return computed(() => {
        const start = toValue(since);
        return start === null ? null : Math.max(0, Math.floor(now.value / 1000) - start);
    });
}
