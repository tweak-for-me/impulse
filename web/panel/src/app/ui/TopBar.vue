<script setup lang="ts">
import { TwBar, TwButton } from '@tweak/ui';

import { useT } from '@/i18n/texts';
import type { Link } from '@/session/state';

import Brand from './Brand.vue';
import LinkState from './LinkState.vue';

defineProps<{ link: Link }>();
defineEmits<{ connection: [] }>();

const t = useT();
const probe = import.meta.env.MODE === 'map-probe';
const openMap = () => location.assign('/map');
</script>

<template>
    <TwBar edge="top" as="header" class="relative">
        <div class="flex min-w-0 flex-1 items-center">
            <Brand />
        </div>
        <TwButton v-if="probe" variant="outline" :label="t('panel-map-title')" @click="openMap" />
        <TwButton variant="outline" aria-haspopup="dialog" @click="$emit('connection')">
            <LinkState :link />
        </TwButton>
    </TwBar>
</template>
