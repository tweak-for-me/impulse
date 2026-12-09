<script setup lang="ts">
import { TwButton, TwCallout, TwChipRow, TwEmpty, TwIconTile, TwInput, TwSpinner } from '@tweak/ui';
import { computed, ref, watch } from 'vue';

import { useT } from '@/i18n/texts';
import type { Trainer } from '@/session/state';
import { send } from '@/session/store';
import ConfirmDialog from '@/shared/ConfirmDialog.vue';
import { useDialogs } from '@/shared/dialogs';
import { useTwoColumns, useWide } from '@/shared/wide';

import { glyphOf } from '../model/collections';
import { columns, countShown, shownSections } from '../model/sections';
import CheatSection from './CheatSection.vue';
import CollectDialog from './CollectDialog.vue';
import CollectionsDialog from './CollectionsDialog.vue';

/** The open game's trainer: collections, search and Reset over its sections. */
const props = defineProps<{
    trainer: Trainer;
    values: number[] | null;
    waits: boolean[] | null;
    online: boolean;
    live: boolean;
}>();

const t = useT();
const query = ref('');
// The sheet Reset was asked over: if it changed since, the app refuses it.
const asked = ref(props.trainer.sheet);
function askReset(): void {
    asked.value = props.trainer.sheet;
    dialog.value = 'reset';
}
const { open: dialog, model } = useDialogs<'collections' | 'collect' | 'reset'>();
const [collections, collect, reset] = [model('collections'), model('collect'), model('reset')];
// Reset off a live run forgets the kept values instead: the question goes with the run.
watch(
    () => props.live,
    (live) => {
        if (!live && dialog.value === 'reset') dialog.value = null;
    },
);

const ready = computed(() => (props.trainer.trainer.state === 'ready' ? props.trainer.trainer : null));
const shown = computed(() => (ready.value ? shownSections(ready.value, query.value.trim()) : []));
const matches = computed(() => countShown(shown.value));
const wide = useWide();
const two = useTwoColumns();
const sides = computed(() => (two.value ? columns(shown.value).filter((side) => side.length > 0) : [shown.value]));
// Search leads a wide sheet, the collections a phone's; the DOM order follows, so focus does too.
const rows = computed(() => (wide.value ? (['search', 'actions'] as const) : (['actions', 'search'] as const)));
// Stays put on a wide sheet; scrolls with the collections on a phone's, where the row is short.
const collectButton = computed(() => ({
    variant: 'outline' as const,
    icon: 'icon-[lucide--plus]',
    label: t('panel-actions-collect'),
    disabled: !props.online,
    'aria-haspopup': 'dialog' as const,
}));
</script>

<template>
    <TwEmpty
        v-if="trainer.trainer.state === 'none'"
        icon="icon-[lucide--package-open]"
        :title="t('panel-sheet-none')"
        :description="t('panel-sheet-none-body')" />
    <TwEmpty v-else-if="trainer.trainer.state === 'pending'" :title="t('panel-sheet-pending')">
        <template #leading>
            <TwIconTile size="lg"><TwSpinner /></TwIconTile>
        </template>
    </TwEmpty>
    <TwEmpty
        v-else-if="trainer.trainer.state === 'failed'"
        icon="icon-[lucide--cloud-off]"
        :title="t('panel-sheet-failed')"
        :description="trainer.trainer.why" />
    <div v-else-if="ready" class="flex flex-col pb-u-6">
        <div class="flex flex-col gap-u-3" :class="wide ? 'pb-u-4' : 'py-u-3'">
            <!-- The layers button stays put, the collections scroll. -->
            <div
                v-for="row in rows"
                :key="row"
                class="flex items-center gap-u-2"
                :class="row === 'search' ? (wide ? 'px-u-6' : 'px-u-4') : wide ? 'pl-u-6 pr-u-2' : 'pl-u-4'">
                <template v-if="row === 'search'">
                    <TwInput
                        v-model="query"
                        type="search"
                        :placeholder="t('panel-sheet-search')"
                        :aria-label="t('panel-sheet-search')"
                        clear
                        size="lg"
                        class="flex-1">
                        <template #leading><span class="font-bold text-accent-ink" aria-hidden="true">/</span></template>
                        <template #trailing>
                            <span class="type-meta whitespace-nowrap tabular-nums" aria-live="polite">
                                {{ query.trim() ? t('panel-sheet-matches', { count: matches }) : t('panel-section-mods', { count: ready.cheats.length }) }}
                            </span>
                        </template>
                    </TwInput>
                    <TwButton
                        variant="outline"
                        tone="danger"
                        size="lg"
                        icon="icon-[lucide--rotate-ccw]"
                        :label="t('panel-actions-reset')"
                        :disabled="!live"
                        aria-haspopup="dialog"
                        @click="askReset" />
                </template>
                <template v-else>
                    <TwButton
                        variant="outline"
                        square
                        icon="icon-[lucide--layers]"
                        :aria-label="t('panel-collections-title')"
                        aria-haspopup="dialog"
                        @click="dialog = 'collections'" />
                    <TwButton v-if="wide" v-bind="collectButton" @click="dialog = 'collect'" />
                    <TwChipRow v-if="!wide || ready.collections.length" class="min-w-0 flex-1">
                        <TwButton v-if="!wide" v-bind="collectButton" @click="dialog = 'collect'" />
                        <TwButton
                            v-for="(collection, index) in ready.collections"
                            :key="index"
                            variant="soft"
                            :icon="glyphOf(collection.icon)"
                            :label="collection.name"
                            truncate
                            class="max-w-42"
                            :disabled="!live"
                            @click="send({ type: 'apply', sheet: trainer.sheet, collection: index })" />
                    </TwChipRow>
                </template>
            </div>
        </div>
        <div v-if="!live" :class="wide ? 'px-u-6 pb-u-4' : 'px-u-4 pb-u-3'">
            <TwCallout icon="icon-[lucide--lock]" :description="t('panel-sheet-start-first')" />
        </div>
        <TwEmpty v-if="shown.length === 0 && query.trim()" :title="t('panel-sheet-no-match', { query: query.trim() })" />
        <div :class="wide ? ['grid items-start gap-u-4 px-u-6', two && 'grid-cols-2'] : 'border-t border-panel-stroke'">
            <div
                v-for="(column, index) in sides"
                :key="index"
                :class="wide && 'tw-panel flex flex-col overflow-hidden rounded-lg'">
                <CheatSection
                    v-for="one in column"
                    :key="one.section.name"
                    :shown="one"
                    :ready
                    :sheet="trainer.sheet"
                    :values
                    :waits
                    :query="query.trim()"
                    :online
                    :live />
            </div>
        </div>
        <CollectionsDialog
            v-model:open="collections"
            :collections="ready.collections"
            :sheet="trainer.sheet"
            :online
            :live
            @collect="dialog = 'collect'" />
        <CollectDialog v-model:open="collect" :sheet="trainer.sheet" :online />
        <ConfirmDialog
            v-model:open="reset"
            :title="t('panel-reset-title')"
            :description="t('panel-reset-body')"
            :confirm="t('panel-actions-reset')"
            @confirm="send({ type: 'reset', sheet: asked })" />
    </div>
</template>
