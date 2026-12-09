<script setup lang="ts">
import { TwBadge, TwButton, TwCover, TwDot, TwListRow } from '@tweak/ui';

import type { Game } from '@/api';
import { useT } from '@/i18n/texts';
import { isRunning, type Run } from '@/session/state';
import { coverOf } from '@/session/store';
import Highlight from '@/shared/Highlight.vue';

import FavoriteButton from './FavoriteButton.vue';
import RunBadge from './RunBadge.vue';
import RunButton from './RunButton.vue';

/** A game of the library: its name opens it; a blocked one says why it cannot start. `compact`: a sidebar's row, the
 *  open one marked, no run button. */
defineProps<{ game: Game; run: Run | null; query: string; online: boolean; compact?: boolean }>();
defineEmits<{ open: [] }>();

const t = useT();
</script>

<template>
    <TwListRow as="li" :title="game.name" :selected="game.open" flush stretch :dense="compact">
        <template #leading>
            <TwDot v-if="compact" tone="accent" :class="!game.open && 'invisible'" />
            <TwCover :name="game.name" :src="game.art ? coverOf(game.game) : undefined" :size="compact ? 'sm' : 'md'" />
        </template>
        <template #title>
            <TwButton
                variant="link"
                text="name"
                wrap
                :disabled="!online"
                :class="compact && game.open ? 'text-accent-ink' : 'text-fg-1'"
                @click="$emit('open')">
                <Highlight :text="game.name" :query />
            </TwButton>
        </template>
        <template v-if="!compact" #description>
            <div class="flex flex-wrap items-center gap-u-2">
                <RunBadge v-if="game.live || run?.game === game.game" :game :run />
                <span v-if="game.blocked && !isRunning(run, game)" class="type-hint text-fg-3">{{ game.blocked }}</span>
            </div>
        </template>
        <template #actions>
            <TwBadge v-if="compact && game.live" tone="accent" :label="t('panel-library-live')" />
            <FavoriteButton :game :online variant="ghost" size="lg" />
            <RunButton v-if="!compact" :game :run :online square size="lg" />
        </template>
    </TwListRow>
</template>
