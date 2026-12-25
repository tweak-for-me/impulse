<script setup lang="ts">
import { TwBadge, TwButton } from '@tweak/ui';
import { computed } from 'vue';

import type { CheatRow } from '@/api';
import { useExact, useT } from '@/i18n/texts';
import { hapticTap } from '@/shared/haptics';

import NumberControl from './NumberControl.vue';
import SelectionControl from './SelectionControl.vue';
import SliderControl from './SliderControl.vue';
import TextControl from './TextControl.vue';
import ToggleControl from './ToggleControl.vue';

/** The row sends `set`, `press` and `write`. A draft waits for Apply, Add or Send: a text's is a string. `value` is what the control shows;
 *  `reported` is the game's own, the only thing a readout shows. */
const props = defineProps<{ row: CheatRow; value: number | undefined; reported: number | undefined; disabled: boolean }>();
const emit = defineEmits<{ set: [value: number]; press: []; write: [text: string] }>();
const draft = defineModel<number | string | null>('draft');
const numberDraft = computed({ get: () => (typeof draft.value === 'number' ? draft.value : null), set: (next) => (draft.value = next) });
const textDraft = computed({ get: () => (typeof draft.value === 'string' ? draft.value : null), set: (next) => (draft.value = next) });

const t = useT();
const exact = useExact();
const NONE = '–';
const reading = computed(() => {
    const { control } = props.row;
    if (control.kind !== 'readout' || props.reported === undefined) return NONE;
    if (control.options.length) return control.options[props.reported] ?? NONE;
    return exact(props.reported);
});

function press(): void {
    hapticTap();
    emit('press');
}
</script>

<template>
    <ToggleControl v-if="row.control.kind === 'toggle'" :name="row.name" :value :disabled @set="emit('set', $event)" />
    <TwButton
        v-else-if="row.control.kind === 'button'"
        variant="outline"
        tone="accent"
        icon="icon-[lucide--zap]"
        :label="t('panel-control-press')"
        :disabled
        @click="press" />
    <NumberControl
        v-else-if="row.control.kind === 'number'"
        :name="row.name"
        :control="row.control"
        :value
        :disabled
        @set="emit('set', $event)"
        v-model:draft="numberDraft" />
    <SliderControl
        v-else-if="row.control.kind === 'slider'"
        :name="row.name"
        :control="row.control"
        :value
        :disabled
        @set="emit('set', $event)" />
    <SelectionControl
        v-else-if="row.control.kind === 'selection'"
        :name="row.name"
        :control="row.control"
        :value
        :disabled
        @set="emit('set', $event)"
        v-model:draft="numberDraft" />
    <TextControl
        v-else-if="row.control.kind === 'text'"
        :name="row.name"
        :control="row.control"
        :disabled
        @write="emit('write', $event)"
        v-model:draft="textDraft" />
    <TwBadge v-else-if="row.control.kind === 'readout'" :label="reading" />
    <!-- No run can set it: listed so the user sees what the trainer holds. -->
    <TwBadge v-else :label="t('panel-cheat-unsupported')" />
</template>
