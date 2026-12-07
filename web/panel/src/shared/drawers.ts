import { computed, type Ref, ref, type WritableComputedRef } from 'vue';

/** Drawers of which one at most is open: `model(name)` is that drawer's `v-model:open`. */
export function useDrawers<Name extends string>() {
    const open = ref(null) as Ref<Name | null>;
    const model = (name: Name): WritableComputedRef<boolean> =>
        computed({
            get: () => open.value === name,
            set: (on) => {
                open.value = on ? name : null;
            },
        });
    return { open, model };
}
