<script setup lang="ts">
import { TwBadge, TwDot, TwSpinner } from '@tweak/ui';
import { computed } from 'vue';

import type { Game } from '@/api';
import { useT } from '@/i18n/texts';
import type { Run } from '@/session/state';

/** What the run does for `game`. */
const props = defineProps<{ game: Game; run: Run | null }>();

const t = useT();
const state = computed(() => (props.run?.game === props.game.game ? props.run.state : 'idle'));
const word = computed(() => {
    switch (state.value) {
        case 'idle':
            return t('panel-run-idle');
        case 'starting':
            return t('panel-run-starting');
        case 'live':
            return t('panel-run-live');
        case 'stopping':
            return t('panel-run-stopping');
        case 'failed':
            return t('panel-run-failed');
    }
});
const tone = computed(() => (state.value === 'live' ? 'accent' : state.value === 'failed' ? 'danger' : 'neutral'));
</script>

<template>
    <TwBadge :tone>
        <TwSpinner v-if="state === 'starting' || state === 'stopping'" size="sm" />
        <TwDot v-else :tone />
        {{ word }}
    </TwBadge>
</template>
