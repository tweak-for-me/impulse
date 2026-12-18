<script setup lang="ts">
import { TwButton, TwEmpty, TwIcon, TwInput, TwListRow } from '@tweak/ui';
import { computed } from 'vue';
import type { MapPin, MapScene } from '@/api';
import { useT } from '@/i18n/texts';
import WindowList from '@/shared/WindowList.vue';
import { css } from './model';

const props = defineProps<{ pins: MapPin[]; scene: MapScene; found: ReadonlySet<number> }>();
const emit = defineEmits<{ select: [id: number] }>();
const query = defineModel<string>({required: true});
const t = useT();
const rows = computed(() => props.pins.map(pin => ({ key: String(pin.id), pin })));
const canFocus = () => true;
</script>

<template>
    <div class="px-u-3">
        <TwInput v-model="query" type="search" clear :placeholder="t('panel-map-search')" :aria-label="t('panel-map-search')" />
        <p class="type-hint pt-u-1 text-fg-3">{{ t('panel-sheet-matches', { count: rows.length }) }}</p>
    </div>
    <div class="min-h-0 flex-1 overflow-y-auto overscroll-contain">
        <TwEmpty v-if="!rows.length" :title="t('panel-map-no-pins')" />
        <WindowList v-else v-slot="{ item }" :items="rows" :estimate="52" :can-focus="canFocus" recycle>
            <TwListRow :title="item.pin.name" :description="item.pin.group === null ? undefined : scene.groups[item.pin.group]?.name" dense stretch flush>
                <template #leading><TwIcon :name="found.has(item.pin.id) ? 'icon-[lucide--check]' : 'icon-[lucide--map-pin]'" :style="{ color: css(item.pin.color) }" /></template>
                <template #title>
                    <TwButton variant="link" text="name" wrap @click="emit('select', item.pin.id)">{{ item.pin.name }}</TwButton>
                </template>
            </TwListRow>
        </WindowList>
    </div>
</template>
