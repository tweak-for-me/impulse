<script setup lang="ts">
import { useLanguage } from '@/i18n/texts';
import { formatClock, NO_CLOCK } from '@/library/model/clock';
import { useElapsed } from '@/library/use-elapsed';

/** The live run's clock from `since` (Unix seconds): its own component, so a tick redraws it alone. */
const props = defineProps<{ since: number | null }>();

const tag = useLanguage();
const elapsed = useElapsed(() => props.since);
</script>

<template>
    <span class="type-headline tabular-nums" :class="elapsed === null ? 'text-fg-4' : 'text-fg-1'">
        {{ elapsed === null ? NO_CLOCK : formatClock(tag, elapsed) }}
    </span>
</template>
