<script setup lang="ts">
import { TwEyebrow } from '@tweak/ui';
import { computed } from 'vue';

import type { Game } from '@/api';
import { useT } from '@/i18n/texts';
import { isRunning, type Run, type Trainer, type Values } from '@/session/state';
import { countToggles } from '@/trainer/model/sections';

import SessionClock from './SessionClock.vue';

/** The session: the toggles on and the live run's clock; why the game cannot start while nothing runs. */
const props = defineProps<{ game: Game; run: Run | null; trainer: Trainer | null; values: Values | null }>();

const t = useT();
const since = computed(() => (props.run?.state === 'live' && props.run.game === props.game.game ? props.run.since : null));
const on = computed(() => {
    const sheet = props.trainer?.trainer;
    if (sheet?.state !== 'ready') return null;
    const counted = countToggles(sheet, props.values?.values ?? null);
    return counted.toggles > 0 ? counted : null;
});
</script>

<template>
    <div class="flex min-w-0 flex-col justify-center">
        <span v-if="game.blocked && !isRunning(run, game)" class="type-hint line-clamp-2 text-fg-3">{{ game.blocked }}</span>
        <template v-else>
            <TwEyebrow as="span" class="max-w-full truncate">
                {{ t('panel-session') }}<template v-if="on"> · {{ t('panel-session-on', on) }}</template>
            </TwEyebrow>
            <SessionClock :since />
        </template>
    </div>
</template>
