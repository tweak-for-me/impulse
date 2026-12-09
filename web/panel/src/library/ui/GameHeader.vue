<script setup lang="ts">
import { TwButton, TwCallout } from '@tweak/ui';
import { computed } from 'vue';

import type { Game } from '@/api';
import { useT } from '@/i18n/texts';
import type { Run, Trainer } from '@/session/state';
import { useWide } from '@/shared/wide';

import FavoriteButton from './FavoriteButton.vue';
import RunBadge from './RunBadge.vue';
import RunButton from './RunButton.vue';

/** The open game: its favorite, its run and how many mods it has. On a phone its title opens the library; wide, the
 *  `session` slot and the run join it. */
const props = defineProps<{ game: Game; run: Run | null; trainer: Trainer; online: boolean }>();
defineEmits<{ library: [] }>();

const t = useT();
const wide = useWide();
const mods = computed(() => (props.trainer.trainer.state === 'ready' ? props.trainer.trainer.cheats.length : 0));
const failed = computed(() => (props.run?.game === props.game.game && props.run.state === 'failed' ? props.run.why : null));
</script>

<template>
    <div class="flex flex-col gap-u-3" :class="wide ? 'px-u-6 pt-u-6 pb-u-4' : 'px-u-4 pt-u-4'">
        <div class="flex" :class="wide ? 'items-end gap-u-6' : 'items-start gap-u-3'">
            <div class="flex min-w-0 flex-1 flex-col gap-u-2">
                <h1 v-if="wide" class="type-headline truncate text-fg-1">{{ game.name }}</h1>
                <h1 v-else class="flex min-w-0">
                    <TwButton
                        variant="link"
                        text="headline"
                        icon-end="icon-[lucide--chevron-down]"
                        truncate
                        :label="game.name"
                        aria-haspopup="dialog"
                        class="text-fg-1"
                        @click="$emit('library')" />
                </h1>
                <div class="flex items-center gap-u-2">
                    <RunBadge :game :run />
                    <span v-if="mods" class="type-meta text-fg-3">{{ t('panel-section-mods', { count: mods }) }}</span>
                </div>
            </div>
            <slot v-if="wide" name="session" />
            <FavoriteButton :game :online variant="outline" size="lg" />
            <RunButton v-if="wide" :game :run :online size="lg" />
        </div>
        <TwCallout v-if="failed" tone="danger" icon="icon-[lucide--circle-alert]" :title="t('panel-run-failed')" :description="failed" />
    </div>
</template>
