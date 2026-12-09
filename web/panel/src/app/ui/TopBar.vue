<script setup lang="ts">
import { TwBar, TwButton } from '@tweak/ui';

import type { Link } from '@/session/state';

import Brand from './Brand.vue';
import LinkState from './LinkState.vue';

defineProps<{ link: Link }>();
defineEmits<{ connection: [] }>();
</script>

<template>
    <TwBar edge="top" as="header" class="relative">
        <div class="flex min-w-0 flex-1 items-center">
            <Brand />
        </div>
        <TwButton variant="outline" aria-haspopup="dialog" @click="$emit('connection')">
            <LinkState :link />
        </TwButton>
    </TwBar>
</template>
