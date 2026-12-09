<script setup lang="ts">
import type { Game } from '@/api';
import { useT } from '@/i18n/texts';
import type { Run } from '@/session/state';

import LibraryList from './LibraryList.vue';

/** The library beside the trainer on a wide screen. */
defineProps<{ games: Game[]; run: Run | null; online: boolean }>();

const t = useT();
</script>

<template>
    <aside
        class="tw-panel flex w-75 shrink-0 flex-col overflow-y-auto overscroll-contain border-y-0 border-s-0 pt-u-2 pb-u-4"
        :aria-label="t('panel-library-title')">
        <p class="flex items-baseline gap-1.5 px-u-4 pt-u-4 pb-u-2.5">
            <span class="type-eyebrow text-fg-2">{{ t('panel-library-title') }}</span>
            <span class="type-eyebrow text-fg-4" aria-hidden="true">/</span>
            <span class="type-eyebrow tabular-nums text-fg-1">{{ games.length }}</span>
        </p>
        <LibraryList :games :run :online compact />
    </aside>
</template>
