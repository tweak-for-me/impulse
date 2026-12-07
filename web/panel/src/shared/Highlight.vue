<script setup lang="ts">
import { computed } from 'vue';

import { spot } from './spot';

/** `text` with the search's match marked. */
const props = defineProps<{ text: string; query: string }>();

const parts = computed(() => {
    const at = spot(props.text, props.query);
    if (!at || at[0] === at[1]) return null;
    return [props.text.slice(0, at[0]), props.text.slice(at[0], at[1]), props.text.slice(at[1])];
});
</script>

<template>
    <template v-if="parts">{{ parts[0] }}<mark>{{ parts[1] }}</mark>{{ parts[2] }}</template>
    <template v-else>{{ text }}</template>
</template>
