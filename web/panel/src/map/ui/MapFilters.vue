<script setup lang="ts">
import { TwButton, TwEyebrow, TwListRow, TwModal, TwSelect, TwSwitch } from '@tweak/ui';
import { computed } from 'vue';
import type { MapScene } from '@/api';
import { useT } from '@/i18n/texts';
import WindowList from '@/shared/WindowList.vue';
import { type GroupRow, groupRows, type Index, type Progress } from './model';

const props = defineProps<{scene: MapScene; index: Index}>();
const open = defineModel<boolean>('open', {required: true});
const groups = defineModel<ReadonlySet<number>>('groups', {required: true});
const labels = defineModel<boolean>('labels', {required: true});
const regions = defineModel<boolean>('regions', {required: true});
const status = defineModel<Progress>('status', {required: true});
const tileSet = defineModel<number>('tileSet', {required: true});
const t = useT();
const sets = computed(() => props.scene.sets.map(({name}, value) => ({label: name, value})));
const rows = computed(() => groupRows(props.scene, props.index));
const canFocus = (row: GroupRow) => 'group' in row;
function toggle(index: number, on: boolean) {
    const next = new Set(groups.value);
    if (on) next.add(index);
    else next.delete(index);
    groups.value = next;
}
</script>

<template>
    <TwModal v-model:open="open" :title="t('panel-map-filters')">
        <div class="flex flex-col gap-u-3">
            <TwSelect v-if="sets.length > 1" v-model="tileSet" :items="sets" :aria-label="t('panel-map-base')" />
            <div class="flex flex-wrap gap-u-2">
                <TwButton :pressed="status === 'all'" :label="t('panel-map-all')" @click="status = 'all'" />
                <TwButton :pressed="status === 'missing'" :label="t('panel-map-missing')" @click="status = 'missing'" />
                <TwButton :pressed="status === 'found'" :label="t('panel-map-found')" @click="status = 'found'" />
            </div>
            <div class="flex flex-wrap gap-u-2">
                <TwButton v-if="scene.labels.length" :pressed="labels" :label="t('panel-map-labels')" @click="labels = !labels" />
                <TwButton v-if="scene.regions.length" :pressed="regions" :label="t('panel-map-regions')" @click="regions = !regions" />
            </div>
            <div v-if="rows.length" class="max-h-[38dvh] overflow-y-auto overscroll-contain">
                <WindowList v-slot="{ item }" :items="rows" :estimate="48" :can-focus="canFocus">
                    <TwEyebrow v-if="'title' in item" class="block pt-u-3">{{ item.title }}</TwEyebrow>
                    <TwListRow v-else :title="item.group.name" dense>
                        <template #actions>
                            <span class="type-hint text-fg-3">{{ item.count }}</span>
                            <TwSwitch :model-value="groups.has(item.index)" :aria-label="item.group.name" @update:model-value="toggle(item.index, $event)" />
                        </template>
                    </TwListRow>
                </WindowList>
            </div>
        </div>
    </TwModal>
</template>
