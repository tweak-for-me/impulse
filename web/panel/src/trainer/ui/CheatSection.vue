<script setup lang="ts">
import { TwCollapsible, TwIcon } from '@tweak/ui';
import { computed, ref } from 'vue';

import { useT } from '@/i18n/texts';
import type { Ready, Values } from '@/session/state';

import { countToggles, type Shown } from '../model/sections';
import CheatItem from './CheatItem.vue';

/** A section as the app named it; a search keeps every section open. */
const props = defineProps<{
    shown: Shown;
    ready: Ready;
    sheet: number;
    values: Values | null;
    query: string;
    online: boolean;
    live: boolean;
}>();

const t = useT();
const folded = ref(false);
const open = computed({
    get: () => props.query !== '' || !folded.value,
    set: (next: boolean) => {
        folded.value = !next;
    },
});
const count = computed(() => String(props.shown.cheats.length).padStart(2, '0'));
const on = computed(() => countToggles(props.ready, props.values, props.shown.cheats));
const parentOf = (cheat: number) => {
    const parent = props.ready.cheats[cheat]?.parent;
    return parent == null ? null : (props.ready.cheats[parent]?.name ?? '');
};
</script>

<template>
    <TwCollapsible v-model:open="open" :title="shown.section.name" :count as="section">
        <template v-if="shown.section.pinned" #leading>
            <TwIcon name="icon-[lucide--pin]" class="shrink-0 text-accent-ink" />
        </template>
        <template v-if="on.toggles" #aside>{{ t('panel-session-on', on) }}</template>
        <ul class="flex flex-col divide-y divide-stroke-1">
            <!-- `waits?.`: an older app's values come without them. -->
            <CheatItem
                v-for="cheat in shown.cheats"
                :key="cheat"
                :row="ready.cheats[cheat]!"
                :cheat
                :sheet
                :value="values?.values[cheat]"
                :waits="values?.waits?.[cheat]"
                :parent="parentOf(cheat)"
                :query
                :online
                :live />
        </ul>
    </TwCollapsible>
</template>
