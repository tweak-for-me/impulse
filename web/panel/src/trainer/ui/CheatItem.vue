<script setup lang="ts">
import { TwBadge, TwButton, TwCallout, TwKbd, TwListRow } from '@tweak/ui';
import { computed, ref } from 'vue';

import type { CheatRow, Control } from '@/api';
import { useT } from '@/i18n/texts';
import { send } from '@/session/store';
import Highlight from '@/shared/Highlight.vue';
import { useWide } from '@/shared/wide';

import CheatControl from '../controls/CheatControl.vue';

/** A cheat: its name, then its keys (wide only: a phone is not where they are pressed), pin and a toggle or a
 *  button; a wider control goes under it. */
const props = defineProps<{
    row: CheatRow;
    cheat: number;
    sheet: number;
    value: number | undefined;
    /** Whether it waits on its parent, whose name `parent` is. */
    waits: boolean | undefined;
    parent: string | null;
    query: string;
    online: boolean;
    live: boolean;
}>();

// A wide row trails a number and a list too, at a width of their own; a slider keeps the line under the name.
const WIDTHS: Partial<Record<Control['kind'], string>> = { number: 'w-64 shrink-0', selection: 'w-48 shrink-0' };

const t = useT();
const wide = useWide();
const trailing = computed(() => {
    const kind = props.row.control.kind;
    return kind === 'toggle' || kind === 'button' || kind === 'none' || (wide.value && kind in WIDTHS);
});
// Unknown until its values come: off meanwhile.
const off = computed(() => !props.live || (props.parent !== null && props.waits !== false));
const hint = computed(() => (props.parent !== null && props.waits === true ? props.parent : null));
const muted = computed(() =>
    hint.value !== null || props.row.control.kind === 'none' ? 'text-fg-3' : !props.live && 'text-fg-2',
);
const staged = ref(false);
const set = (value: number) => send({ type: 'set', sheet: props.sheet, cheat: props.cheat, value });
const press = () => send({ type: 'press', sheet: props.sheet, cheat: props.cheat });
</script>

<template>
    <TwListRow as="li" :title="row.name" flush>
        <template #title><Highlight :text="row.name" :query :class="muted" /></template>
        <template #actions>
            <template v-if="wide && row.keys.length">
                <span class="sr-only">{{ t('panel-cheat-keys', { keys: row.keys.join(', ') }) }}</span>
                <TwKbd v-for="key in row.keys" :key="key" :label="key" aria-hidden="true" />
            </template>
            <TwBadge v-if="staged" tone="accent" :label="t('panel-control-staged')" />
            <TwButton
                variant="ghost"
                square
                icon="icon-[lucide--pin]"
                :pressed="row.pinned"
                :aria-label="row.pinned ? t('panel-cheat-unpin', { name: row.name }) : t('panel-cheat-pin', { name: row.name })"
                :disabled="!online"
                :class="!row.pinned && 'text-fg-4'"
                @click="send({ type: 'pin', sheet, cheat })" />
            <CheatControl
                v-if="trailing"
                :row
                :value
                :disabled="off"
                :class="WIDTHS[row.control.kind]"
                @set="set"
                @press="press"
                @staged="staged = $event" />
        </template>
        <template v-if="!trailing || hint !== null || row.description || row.instructions" #body>
            <p v-if="hint !== null" class="type-hint text-fg-3">{{ t('panel-cheat-waits', { name: hint }) }}</p>
            <p v-if="row.description" class="type-hint text-fg-3">{{ row.description }}</p>
            <TwCallout v-if="row.instructions" tone="warning" icon="icon-[lucide--triangle-alert]" :description="row.instructions" />
            <CheatControl
                v-if="!trailing"
                :row
                :value
                :disabled="off"
                @set="set"
                @press="press"
                @staged="staged = $event" />
        </template>
    </TwListRow>
</template>
