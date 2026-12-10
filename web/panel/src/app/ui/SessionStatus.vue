<script setup lang="ts">
import { TwEyebrow } from '@tweak/ui';
import { computed } from 'vue';

import type { Game } from '@/api';
import { useLanguage, useT } from '@/i18n/texts';
import { formatClock, NO_CLOCK } from '@/library/model/clock';
import { useElapsed } from '@/library/use-elapsed';
import { isRunning, type Run, type Trainer, type Values } from '@/session/state';
import { countToggles } from '@/trainer/model/sections';

/** The session: the toggles on and the live run's clock; why the game cannot start while nothing runs. */
const props = defineProps<{ game: Game; run: Run | null; trainer: Trainer | null; values: Values | null }>();

const t = useT();
const tag = useLanguage();
const live = computed(() => props.run?.state === 'live' && props.run.game === props.game.game);
const elapsed = useElapsed(() => (live.value ? (props.run?.since ?? null) : null), live);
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
            <span class="type-headline tabular-nums" :class="elapsed === null ? 'text-fg-4' : 'text-fg-1'">
                {{ elapsed === null ? NO_CLOCK : formatClock(tag, elapsed) }}
            </span>
        </template>
    </div>
</template>
