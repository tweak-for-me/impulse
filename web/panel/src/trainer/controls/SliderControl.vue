<script setup lang="ts">
import { TwNumberField, TwSlider } from '@tweak/ui';
import { computed } from 'vue';

import type { Control } from '@/api';
import { useLanguage, useT } from '@/i18n/texts';

import { useDraft } from './useDraft';

const props = defineProps<{
    name: string;
    control: Extract<Control, { kind: 'slider' }>;
    value: number | undefined;
    disabled: boolean;
}>();
const emit = defineEmits<{ set: [value: number] }>();

const t = useT();
const tag = useLanguage();
const { shown, show } = useDraft(() => props.value);

// The server coalesces a burst of sets, so every move goes out; the drag holds its draft until it ends.
const moving = computed({
    get: () => shown.value ?? props.control.min,
    set: (next: number) => {
        show(next, true);
        emit('set', next);
    },
});
// The app settles a typed value as precise as the step; a drag the run outlived ends without a set.
// A value the control already shows (the game's report, or the drag's last move) is not sent again.
function end(next: number | undefined): void {
    if (next === undefined) return;
    const same = next === shown.value;
    show(next);
    if (!same && !props.disabled) emit('set', next);
}
</script>

<template>
    <div class="flex items-center gap-u-3">
        <TwSlider
            v-model="moving"
            look="ticks"
            cells
            :min="control.min"
            :max="control.max"
            :step="control.step"
            :aria-label="name"
            :disabled
            class="flex-1"
            @value-commit="(values: number[]) => end(values[0])" />
        <TwNumberField
            :model-value="moving"
            compact
            :snap="false"
            :min="control.min"
            :max="control.max"
            :step="control.step"
            :aria-label="t('panel-control-value', { name })"
            :locale="tag"
            :disabled
            @update:model-value="end" />
    </div>
</template>
