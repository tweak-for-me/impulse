<script setup lang="ts">
import { TwButton, TwSelect } from '@tweak/ui';
import { computed } from 'vue';

import type { Control } from '@/api';
import { useT } from '@/i18n/texts';
import { hapticTap } from '@/shared/haptics';

import { pickOf } from '../model/sections';
import { useDraft } from './useDraft';

/** The value is the option's index, or `presets[index]` when there are presets. An `apply` list stages its pick
 *  and sends it on each press of Apply or Add; the pick stays for the next press. */
const props = defineProps<{
    name: string;
    control: Extract<Control, { kind: 'selection' }>;
    value: number | undefined;
    disabled: boolean;
}>();
const emit = defineEmits<{ set: [value: number] }>();
const draft = defineModel<number | null>('draft', { default: null });

const t = useT();

const wireOf = (index: number) => props.control.presets[index] ?? index;

const { shown, show } = useDraft(() => pickOf(props.control, props.value));
const items = computed(() => props.control.options.map((label, value) => ({ label, value })));
const picked = computed({
    get: () => (props.control.apply ? (draft.value ?? shown.value) : shown.value),
    set: (next: number | undefined) => {
        if (next === undefined) return;
        if (props.control.apply) draft.value = next;
        else if (next !== shown.value) {
            show(next);
            emit('set', wireOf(next));
        }
    },
});

function submit(): void {
    if (draft.value == null) return;
    hapticTap();
    emit('set', wireOf(draft.value));
}
</script>

<template>
    <div class="flex items-center gap-u-2">
        <div class="min-w-0 flex-1">
            <TwSelect
                v-model="picked"
                :items
                size="lg"
                :aria-label="name"
                :placeholder="control.options.length ? t('panel-control-choose') : t('panel-control-no-options')"
                :disabled />
        </div>
        <TwButton
            v-if="control.apply"
            tone="accent"
            size="lg"
            :label="control.add ? t('panel-control-add') : t('panel-control-apply')"
            :disabled="disabled || draft == null"
            @click="submit" />
    </div>
</template>
