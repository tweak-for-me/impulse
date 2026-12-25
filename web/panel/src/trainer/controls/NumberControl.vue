<script setup lang="ts">
import { TwButton, TwNumberField } from '@tweak/ui';
import { computed } from 'vue';

import type { Control } from '@/api';
import { EXACT, useLanguage, useT } from '@/i18n/texts';
import { hapticTap } from '@/shared/haptics';

import { isStaged } from '../model/sections';
import { useDraft } from './useDraft';

const props = defineProps<{
    name: string;
    control: Extract<Control, { kind: 'number' }>;
    value: number | undefined;
    disabled: boolean;
}>();
const emit = defineEmits<{ set: [value: number] }>();
const draft = defineModel<number | null>('draft', { default: null });

const t = useT();
const tag = useLanguage();
const { shown, show } = useDraft(() => props.value);

const field = computed<number | undefined>({
    get: () => draft.value ?? (props.control.once ? undefined : (shown.value ?? 0)),
    set: (next) => {
        if (props.control.once) draft.value = next ?? null;
        else if (next === undefined) return;
        else if (props.control.apply) draft.value = next;
        else if (next !== shown.value) {
            show(next);
            emit('set', next);
        }
    },
});

// A write empties the field; Apply and Add keep their staged value so they can repeat it.
function submit(): void {
    if (draft.value === null) return;
    hapticTap();
    emit('set', draft.value);
    if (props.control.once) draft.value = null;
}
</script>

<template>
    <div class="flex items-center gap-u-2">
        <TwNumberField
            v-model="field"
            :min="control.min ?? undefined"
            :max="control.max ?? undefined"
            :step="control.step"
            :placeholder="control.once ? t('panel-control-value-placeholder') : undefined"
            :aria-label="name"
            :decrement-label="t('panel-control-decrease', { name })"
            :increment-label="t('panel-control-increase', { name })"
            :staged="isStaged(control, draft, shown)"
            :snap="!control.once"
            :format-options="control.once ? EXACT : undefined"
            :locale="tag"
            :disabled
            class="flex-1" />
        <TwButton
            v-if="control.once || control.apply"
            tone="accent"
            size="lg"
            :label="control.once ? t('panel-control-send') : control.add ? t('panel-control-add') : t('panel-control-apply')"
            :disabled="disabled || draft === null"
            @click="submit" />
    </div>
</template>
