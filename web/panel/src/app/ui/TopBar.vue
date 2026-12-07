<script setup lang="ts">
import { TwBar, TwButton, TwDot } from '@tweak/ui';

import type { Link } from '@/session/state';

import LinkState from './LinkState.vue';

defineProps<{ link: Link }>();
defineEmits<{ connection: [] }>();
</script>

<template>
    <TwBar edge="top" as="header">
        <div class="flex min-w-0 flex-1 items-center gap-u-2.5">
            <TwDot size="lg" tone="accent" />
            <span class="type-heading truncate text-fg-1">Impulse</span>
        </div>
        <TwButton variant="outline" aria-haspopup="dialog" @click="$emit('connection')">
            <LinkState :link />
        </TwButton>
    </TwBar>
</template>
