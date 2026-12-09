<script setup lang="ts">
import { TwButton, TwEmpty, TwIconTile, TwKbd, TwSpinner } from '@tweak/ui';
import { computed } from 'vue';

import { useT } from '@/i18n/texts';
import { inShell, scan } from '@/shared/shell';

import type { Why } from '../why';

/** Why no trainer shows, centered; its way out (Reload, the library) is in the bottom bar, under the thumb. A browser
 * has no camera over plain HTTP, so only the Android app offers to scan a new code. */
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
        icon="icon-[lucide--circle-x]"
        :title="t('panel-placeholder-refused')"
        :description="t('panel-placeholder-refused-body')"
        class="min-h-full">
        <template v-if="inShell" #actions>
            <TwButton tone="accent" icon="icon-[lucide--scan-qr-code]" :label="t('panel-scan')" @click="scan" />
        </template>
    </TwEmpty>
    <TwEmpty
        v-else-if="why === 'outdated'"
        tone="warning"
        icon="icon-[lucide--refresh-cw]"
        :title="t('panel-placeholder-outdated')"
        :description="t('panel-placeholder-outdated-body')"
        class="min-h-full" />
    <TwEmpty v-else-if="why === 'offline'" icon="icon-[lucide--wifi-off]" :title="t('panel-placeholder-offline')" class="min-h-full">
        <ol class="flex w-full max-w-sm flex-col border-t border-stroke-1 text-left">
            <li v-for="(step, index) in steps" :key="index" class="flex items-center gap-u-3 border-b border-stroke-1 py-u-2.5">
                <TwKbd :label="String(index + 1)" />
                <span class="type-hint text-fg-1">{{ step }}</span>
            </li>
        </ol>
        <template v-if="inShell" #actions>
            <TwButton tone="accent" icon="icon-[lucide--scan-qr-code]" :label="t('panel-scan')" @click="scan" />
        </template>
    </TwEmpty>
    <TwEmpty v-else-if="why === 'connecting'" :title="t('panel-placeholder-connecting')" class="min-h-full">
        <template #leading>
            <TwIconTile size="lg"><TwSpinner /></TwIconTile>
        </template>
    </TwEmpty>
    <TwEmpty
        v-else
        icon="icon-[lucide--library]"
        :title="t('panel-placeholder-pick')"
        :description="t('panel-placeholder-pick-body')"
        class="min-h-full" />
</template>
