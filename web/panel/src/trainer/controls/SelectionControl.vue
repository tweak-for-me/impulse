<script setup lang="ts">
import { TwSelect } from '@tweak/ui';
import { computed } from 'vue';

import { useT } from '@/i18n/texts';

import { useDraft } from './use-draft';

/** The value is the option's index. */
const props = defineProps<{ name: string; options: string[]; value: number | undefined; disabled: boolean }>();
const emit = defineEmits<{ set: [value: number] }>();

const t = useT();
const { shown, show } = useDraft(() => props.value);
const items = computed(() => props.options.map((label, value) => ({ label, value })));
const picked = computed({
    get: () => shown.value,
    set: (next: number | undefined) => {
        if (next === undefined) return;
        show(next);
        emit('set', next);
    },
});
</script>

<template>
    <div>
        <TwSelect
            v-model="picked"
            :items
            size="lg"
            :aria-label="name"
            :placeholder="t('panel-control-no-options')"
            :disabled="disabled || options.length === 0" />
    </div>
</template>
