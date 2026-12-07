<script setup lang="ts">
import { TwDot } from '@tweak/ui';

import type { Link } from '@/session/state';

import { TONES, useLinkWord } from './link';

const props = defineProps<{ link: Link }>();

const word = useLinkWord(() => props.link);
</script>

<template>
    <span class="inline-flex items-center gap-u-2">
        <TwDot :tone="TONES[link]" />
        {{ word }}
    </span>
</template>
