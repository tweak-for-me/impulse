<script setup lang="ts">
import { TwDrawer } from '@tweak/ui';

import type { Game } from '@/api';
import { useT } from '@/i18n/texts';
import type { Run } from '@/session/state';

import LibraryList from './LibraryList.vue';

/** The library on a phone; opening a game closes it. */
defineProps<{ games: Game[]; run: Run | null; online: boolean }>();
const open = defineModel<boolean>('open', { required: true });

const t = useT();
</script>

<template>
    <TwDrawer
        v-model:open="open"
        :title="t('panel-library-title')"
        :meta="t('panel-library-count', { count: games.length })"
        :close-label="t('panel-drawer-close')"
        flush>
        <LibraryList :games :run :online @opened="open = false" />
    </TwDrawer>
</template>
