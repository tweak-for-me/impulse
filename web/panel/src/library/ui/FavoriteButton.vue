<script setup lang="ts">
import { type ButtonVariant, TwButton } from '@tweak/ui';

import type { Game } from '@/api';
import { useT } from '@/i18n/texts';
import { send } from '@/session/store';

defineProps<{ game: Game; online: boolean; variant: ButtonVariant }>();

const t = useT();
</script>

<template>
    <TwButton
        :variant
        square
        icon="icon-[lucide--star]"
        :pressed="game.favorite"
        :aria-label="game.favorite ? t('panel-game-unfavorite') : t('panel-game-favorite')"
        :disabled="!online"
        :class="variant === 'ghost' && !game.favorite && 'text-fg-4'"
        @click="send({ type: 'favorite', game: game.game })" />
</template>
