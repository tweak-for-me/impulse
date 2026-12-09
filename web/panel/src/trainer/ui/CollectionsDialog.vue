<script setup lang="ts">
import { TwButton, TwEmpty, TwListRow, TwModal } from '@tweak/ui';
import { computed, ref } from 'vue';

import type { Collection } from '@/api';
import { useT } from '@/i18n/texts';
import { send } from '@/session/store';
import ConfirmDialog from '@/shared/ConfirmDialog.vue';

import { glyphOf } from '../model/collections';

/** The game's collections: apply one, delete it once confirmed, or ask for a new one (`collect`). */
defineProps<{ collections: Collection[]; sheet: number; online: boolean; live: boolean }>();
defineEmits<{ collect: [] }>();
const open = defineModel<boolean>('open', { required: true });

const t = useT();
// The sheet the question was asked over: if the list changed since, the app refuses the delete.
const doomed = ref<{ collection: number; name: string; sheet: number } | null>(null);
const asking = computed({
    get: () => doomed.value !== null,
    set: (next: boolean) => {
        if (!next) doomed.value = null;
    },
});

function forget(): void {
    if (doomed.value) send({ type: 'forget', sheet: doomed.value.sheet, collection: doomed.value.collection });
}
</script>

<template>
    <TwModal v-model:open="open" :title="t('panel-collections-title')" :count="collections.length" flush>
        <TwEmpty v-if="collections.length === 0" :title="t('panel-collections-none')" />
        <ul v-else class="flex flex-col divide-y divide-stroke-1 border-y border-stroke-1">
            <TwListRow
                v-for="(collection, index) in collections"
                :key="index"
                as="li"
                :title="collection.name"
                :icon="glyphOf(collection.icon)"
                flush>
                <template #actions>
                    <TwButton
                        variant="soft"
                        :label="t('panel-control-apply')"
                        :disabled="!live"
                        @click="send({ type: 'apply', sheet, collection: index })" />
                    <TwButton
                        variant="ghost"
                        size="lg"
                        square
                        icon="icon-[lucide--trash-2]"
                        :aria-label="t('panel-actions-forget', { name: collection.name })"
                        :disabled="!online"
                        @click="doomed = { collection: index, name: collection.name, sheet }" />
                </template>
            </TwListRow>
        </ul>
        <template #actions>
            <TwButton
                variant="outline"
                icon="icon-[lucide--plus]"
                :label="t('panel-collect-title')"
                :disabled="!online"
                @click="$emit('collect')" />
        </template>
    </TwModal>
    <ConfirmDialog
        v-model:open="asking"
        :title="t('panel-forget-title', { name: doomed?.name ?? '' })"
        :description="t('panel-forget-body')"
        :confirm="t('panel-forget-confirm')"
        @confirm="forget" />
</template>
