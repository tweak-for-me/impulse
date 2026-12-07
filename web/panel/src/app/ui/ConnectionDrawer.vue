<script setup lang="ts">
import { TwBadge, TwCallout, TwDot, TwDrawer } from '@tweak/ui';
import { computed } from 'vue';

import { useLanguage, useT } from '@/i18n/texts';
import type { Link } from '@/session/state';

import { TONES, useLinkWord } from './link';

/** The link to the app, read only: pairing, language and theme are the app's. */
const props = defineProps<{ link: Link; since: number | null }>();
const open = defineModel<boolean>('open', { required: true });

const t = useT();
const tag = useLanguage();
const word = useLinkWord(() => props.link);
const host = location.host;
const opened = computed(() =>
    props.since === null ? null : new Intl.DateTimeFormat(tag.value, { timeStyle: 'short' }).format(props.since),
);
</script>

<template>
    <TwDrawer v-model:open="open" :title="t('panel-connection-title')" :close-label="t('panel-drawer-close')">
        <dl class="flex flex-col">
            <div class="flex min-h-control-lg items-center gap-u-4 border-b border-stroke-1 py-u-2">
                <dt class="type-meta w-24 shrink-0 text-fg-3">{{ t('panel-connection-address') }}</dt>
                <dd class="type-name truncate tabular-nums text-fg-1">{{ host }}</dd>
            </div>
            <div class="flex min-h-control-lg items-center gap-u-4 border-b border-stroke-1 py-u-2">
                <dt class="type-meta w-24 shrink-0 text-fg-3">{{ t('panel-connection-link') }}</dt>
                <dd>
                    <TwBadge :tone="TONES[link]"><TwDot :tone="TONES[link]" />{{ word }}</TwBadge>
                </dd>
            </div>
            <div v-if="opened" class="flex min-h-control-lg items-center gap-u-4 border-b border-stroke-1 py-u-2">
                <dt class="type-meta w-24 shrink-0 text-fg-3">{{ t('panel-connection-since') }}</dt>
                <dd class="type-name tabular-nums text-fg-1">{{ opened }}</dd>
            </div>
        </dl>
        <div class="flex flex-col gap-u-4 pt-u-4">
            <TwCallout icon="icon-[lucide--smartphone]" :text="t('panel-connection-pairing')" />
            <p class="type-hint text-fg-3">{{ t('panel-connection-follows') }}</p>
        </div>
    </TwDrawer>
</template>
