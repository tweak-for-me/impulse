<script setup lang="ts">
import { TwBar, TwButton } from '@tweak/ui';

import type { Game } from '@/api';
import { useT } from '@/i18n/texts';
import RunButton from '@/library/ui/RunButton.vue';
import type { Run, Trainer, Values } from '@/session/state';

import SessionStatus from './SessionStatus.vue';

/** Where the thumb rests: the library, the session, the run. */
defineProps<{ game: Game; run: Run | null; trainer: Trainer | null; values: Values | null; online: boolean }>();
defineEmits<{ library: [] }>();

const t = useT();
</script>

<template>
    <TwBar edge="bottom" as="footer">
        <TwButton
            variant="outline"
            square
            size="lg"
            icon="icon-[lucide--library]"
            :aria-label="t('panel-library-title')"
            aria-haspopup="dialog"
            @click="$emit('library')" />
        <SessionStatus :game :run :trainer :values class="flex-1" />
        <RunButton :game :run :online size="lg" />
    </TwBar>
</template>
