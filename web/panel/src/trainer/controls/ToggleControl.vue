<script setup lang="ts">
import { TwSwitch } from '@tweak/ui';
import { computed } from 'vue';

import { hapticTap } from '@/shared/haptics';

import { useDraft } from './use-draft';

const props = defineProps<{ name: string; value: number | undefined; disabled: boolean }>();
const emit = defineEmits<{ set: [value: number] }>();

const { shown, show } = useDraft(() => props.value);
const on = computed({
    get: () => Boolean(shown.value),
    set: (next: boolean) => {
        hapticTap();
        show(Number(next));
        emit('set', Number(next));
    },
});
</script>

<template>
    <TwSwitch v-model="on" :aria-label="name" :disabled pair />
</template>
