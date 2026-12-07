<script setup lang="ts">
import { TwButton } from '@tweak/ui';
import { computed } from 'vue';

import type { Game } from '@/api';
import { useT } from '@/i18n/texts';
import { isRunning, type Run } from '@/session/state';
import { send } from '@/session/store';
import { hapticTap } from '@/shared/haptics';

/** Start, Stop (a starting run too: the app abandons it), or busy while stopping; `square`: the glyph alone. A
 *  `size` falls through to the button. */
const props = defineProps<{ game: Game; run: Run | null; online: boolean; square?: boolean }>();

const t = useT();
const stopping = computed(() => props.run?.game === props.game.game && props.run.state === 'stopping');
const stoppable = computed(() => isRunning(props.run, props.game));

function act(): void {
    hapticTap();
    send({ type: stoppable.value ? 'stop' : 'start', game: props.game.game });
}
</script>

<template>
    <TwButton
        v-if="stopping"
        variant="outline"
        :square
        loading
        :label="square ? undefined : t('panel-run-stopping')"
        :aria-label="t('panel-run-stopping')" />
    <TwButton
        v-else-if="stoppable"
        variant="outline"
        tone="danger"
        :square
        icon="icon-[lucide--square]"
        solid
        :label="square ? undefined : t('panel-run-stop')"
        :aria-label="t('panel-game-stop')"
        :disabled="!online"
        @click="act" />
    <TwButton
        v-else
        :variant="square ? 'outline' : 'solid'"
        :tone="square ? 'neutral' : 'accent'"
        :square
        icon="icon-[lucide--play]"
        solid
        :label="square ? undefined : t('panel-run-start')"
        :aria-label="t('panel-game-start')"
        :disabled="!online || game.blocked !== null"
        @click="act" />
</template>
