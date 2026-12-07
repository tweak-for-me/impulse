<script setup lang="ts">
import { TwEmpty, TwIcon, TwKbd, TwSpinner } from '@tweak/ui';
import { computed } from 'vue';

import { useT } from '@/i18n/texts';

import type { Why } from '../why';

/** Why no trainer shows, centered; its way out (Reload, the library) is in the bottom bar, under the thumb. */
defineProps<{ why: Why }>();

const t = useT();
const steps = computed(() => [
    t('panel-offline-step-1'),
    t('panel-offline-step-2'),
    t('panel-offline-step-3'),
    t('panel-offline-step-4'),
]);
</script>

<template>
    <TwEmpty
        v-if="why === 'refused'"
        tone="danger"
        :title="t('panel-placeholder-refused')"
        :description="t('panel-placeholder-refused-body')"
        class="min-h-full">
        <template #leading><TwIcon name="icon-[lucide--circle-x]" /></template>
    </TwEmpty>
    <TwEmpty
        v-else-if="why === 'outdated'"
        tone="warning"
        :title="t('panel-placeholder-outdated')"
        :description="t('panel-placeholder-outdated-body')"
        class="min-h-full">
        <template #leading><TwIcon name="icon-[lucide--refresh-cw]" /></template>
    </TwEmpty>
    <TwEmpty v-else-if="why === 'offline'" :title="t('panel-placeholder-offline')" class="min-h-full">
        <template #leading><TwIcon name="icon-[lucide--wifi-off]" /></template>
        <ol class="flex w-full max-w-sm flex-col border-t border-stroke-1 text-left">
            <li v-for="(step, index) in steps" :key="index" class="flex items-center gap-u-3 border-b border-stroke-1 py-u-2.5">
                <TwKbd :label="String(index + 1)" />
                <span class="type-hint text-fg-1">{{ step }}</span>
            </li>
        </ol>
    </TwEmpty>
    <TwEmpty v-else-if="why === 'connecting'" :title="t('panel-placeholder-connecting')" class="min-h-full">
        <template #leading><TwSpinner /></template>
    </TwEmpty>
    <TwEmpty v-else :title="t('panel-placeholder-pick')" :description="t('panel-placeholder-pick-body')" class="min-h-full">
        <template #leading><TwIcon name="icon-[lucide--library]" /></template>
    </TwEmpty>
</template>
