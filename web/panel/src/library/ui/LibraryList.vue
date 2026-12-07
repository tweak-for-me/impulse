<script setup lang="ts">
import { TwEmpty, TwEyebrow, TwInput } from '@tweak/ui';
import { computed, ref } from 'vue';

import type { Game } from '@/api';
import { useT } from '@/i18n/texts';
import type { Run } from '@/session/state';
import { send } from '@/session/store';

import { arranged } from '../model/games';
import GameRow from './GameRow.vue';

/** The library's search and groups: the game playing, the favorites, then all; `opened` after one is opened.
 *  `compact`: a sidebar's rows. */
const props = defineProps<{ games: Game[]; run: Run | null; online: boolean; compact?: boolean }>();
const emit = defineEmits<{ opened: [] }>();

const t = useT();
const query = ref('');
const trimmed = computed(() => query.value.trim());
const groups = computed(() => {
    const { playing, favorites, all } = arranged(props.games, trimmed.value);
    return [
        { name: t('panel-library-playing'), games: playing },
        { name: t('panel-library-favorites'), games: favorites },
        { name: t('panel-library-all'), games: all },
    ].filter((group) => group.games.length > 0);
});

function open(game: Game): void {
    send({ type: 'open', game: game.game });
    emit('opened');
}
</script>

<template>
    <div class="px-u-4">
        <TwInput
            v-model="query"
            type="search"
            :placeholder="t('panel-library-search')"
            :clear="t('panel-search-clear')"
            size="lg"
            :aria-label="t('panel-library-search')">
            <template #leading><span class="font-bold text-accent-ink" aria-hidden="true">/</span></template>
        </TwInput>
    </div>
    <TwEmpty v-if="games.length === 0" :title="t('panel-library-empty')" />
    <TwEmpty v-else-if="groups.length === 0" :title="t('panel-library-no-match', { query: trimmed })" />
    <section v-for="group in groups" :key="group.name">
        <TwEyebrow class="block px-u-4 pt-u-4 pb-u-1.5">{{ group.name }}</TwEyebrow>
        <ul class="flex flex-col" :class="!compact && 'divide-y divide-stroke-1 border-t border-stroke-1'">
            <GameRow
                v-for="game in group.games"
                :key="game.game"
                :game
                :run
                :query="trimmed"
                :online
                :compact
                @open="open(game)" />
        </ul>
    </section>
</template>
