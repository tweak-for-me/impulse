<script setup lang="ts">
import { TwBadge, TwButton, TwCallout, TwIcon, TwKbd, TwListRow } from '@tweak/ui';
import { computed } from 'vue';

import type { CheatRow, Collection, Control } from '@/api';
import { useExact, useT } from '@/i18n/texts';
import type { Values } from '@/session/state';
import { send } from '@/session/store';
import Highlight from '@/shared/Highlight.vue';
import { hapticTap } from '@/shared/haptics';
import { useWide } from '@/shared/wide';

import CheatControl from '../controls/CheatControl.vue';
import { currentValue, enabled, interactive, isStaged } from '../model/sections';
import CollectionMarks from './CollectionMarks.vue';

/** A cheat: its name, then its collections, keys (wide only: a phone is not where they are pressed), pin and a toggle
 *  or a button; a wider control goes under it, then its actions as buttons. `cheat` indexes the sheet's rows `cheats`;
 *  `level`: the groups it is in. */
const props = defineProps<{
    cheat: number;
    cheats: CheatRow[];
    sheet: number;
    level: number;
    collections: Collection[] | undefined;
    values: Values | null;
    reports: {
        sent: ReadonlyMap<number, number>;
        refused: ReadonlyMap<number, string>;
        reported: ReadonlyMap<number, number>;
    };
    query: string;
    online: boolean;
    live: boolean;
}>();

// A wide row trails a number and a list too, at a width of their own; a slider keeps the line under the name.
const WIDTHS: Partial<Record<Control['kind'], string>> = { number: 'w-64 shrink-0', selection: 'w-48 shrink-0', text: 'w-64 shrink-0' };

const t = useT();
const exact = useExact();
const wide = useWide();
const row = computed(() => props.cheats[props.cheat]!);
const guides = computed(() => row.value.depth);
const value = computed(() => props.values?.values[props.cheat]);
const waits = computed(() => props.values?.waits[props.cheat]);
const parent = computed(() =>
    row.value.parent == null ? null : (props.cheats[row.value.parent]?.name ?? ''),
);
const trailing = computed(() => {
    const kind = row.value.control.kind;
    return kind === 'toggle' || kind === 'button' || kind === 'none' || kind === 'readout' || (wide.value && kind in WIDTHS);
});
// Unknown until its values come: off meanwhile.
const off = computed(() => !enabled(row.value, props.cheat, props.live, props.values));
const controlOff = computed(() => off.value || !interactive(row.value.control));
const hint = computed(() => (parent.value !== null && waits.value === true ? parent.value : null));
const muted = computed(() =>
    hint.value !== null || row.value.control.kind === 'none' ? 'text-fg-3' : !props.live && 'text-fg-2',
);
const reported = computed(() => props.reports.reported.get(props.cheat));
const current = (cheat: number) => currentValue(props.values, props.reports.reported, cheat);
const shown = computed(() => {
    const kind = row.value.control.kind;
    return kind === 'toggle' || kind === 'slider' || kind === 'selection' ? current(props.cheat) : value.value;
});
const draft = defineModel<number | string | null>('draft');
const staged = computed(() => isStaged(row.value.control, draft.value, shown.value));
const set = (value: number, cheat = props.cheat) => send({ type: 'set', sheet: props.sheet, cheat, value });
const press = (cheat = props.cheat) => send({ type: 'press', sheet: props.sheet, cheat });
const write = (text: string) => send({ type: 'write', sheet: props.sheet, cheat: props.cheat, text });
const act = (action: number) => {
    hapticTap();
    if (props.cheats[action]?.control.kind === 'toggle') set(current(action) ? 0 : 1, action);
    else press(action);
};
const actions = computed(() =>
    row.value.actions.map((action) => ({
        action,
        label: props.cheats[action]?.label ?? '',
        toggle: props.cheats[action]?.control.kind === 'toggle',
        on: Boolean(current(action)),
    })),
);
// Its own refusal first, else its first refused action's.
const refusal = computed(() => {
    const { refused } = props.reports;
    const action = row.value.actions.find((cheat) => refused.has(cheat));
    return refused.get(props.cheat) ?? (action == null ? null : refused.get(action));
});
const format = (found: number | undefined) => (found === undefined ? null : exact(found));
const sent = computed(() => format(props.reports.sent.get(props.cheat)));
// A number's own control shows what the app set; what the game holds is a second reading beside it.
const game = computed(() => (row.value.control.kind === 'number' ? format(reported.value) : null));
</script>

<template>
    <TwListRow :title="row.name" :level :guides flush>
        <template #title><span :class="muted"><Highlight :text="row.name" :query /></span></template>
        <template v-if="refusal !== null" #badge>
            <TwBadge tone="warning" :label="t('panel-cheat-refused')" />
        </template>
        <template #actions>
            <span v-if="game !== null" class="type-meta whitespace-nowrap tabular-nums text-fg-3">{{ t('panel-cheat-game', { value: game }) }}</span>
            <span v-if="sent !== null" class="type-meta whitespace-nowrap tabular-nums text-fg-3">{{ t('panel-cheat-sent', { value: sent }) }}</span>
            <CollectionMarks v-if="collections" :collections />
            <template v-if="wide && row.keys.length">
                <span class="sr-only">{{ t('panel-cheat-keys', { keys: row.keys.join(', ') }) }}</span>
                <TwKbd v-for="key in row.keys" :key="key" :label="key" aria-hidden="true" />
            </template>
            <TwBadge v-if="staged" tone="accent" :label="t('panel-control-staged')" />
            <TwButton
                v-if="row.pinnable"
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
                :value="shown"
                :reported
                :disabled="controlOff"
                :class="WIDTHS[row.control.kind]"
                @set="set"
                @press="press"
                @write="write"
                v-model:draft="draft" />
        </template>
        <template v-if="!trailing || hint !== null || refusal !== null || actions.length || row.description || row.instructions" #body>
            <p v-if="hint !== null" class="type-hint flex items-center gap-u-1 text-fg-3">
                <TwIcon name="icon-[lucide--lock]" class="shrink-0" />{{ t('panel-cheat-waits', { name: hint }) }}
            </p>
            <p v-if="refusal !== null" class="type-hint text-warning-ink">{{ refusal }}</p>
            <p v-if="row.description" class="type-hint text-fg-3">{{ row.description }}</p>
            <TwCallout v-if="row.instructions" :tone="refusal !== null ? 'danger' : 'warning'" icon="icon-[lucide--triangle-alert]" :description="row.instructions" />
            <CheatControl
                v-if="!trailing"
                :row
                :value="shown"
                :reported
                :disabled="controlOff"
                @set="set"
                @press="press"
                @write="write"
                v-model:draft="draft" />
            <div v-if="actions.length" class="flex flex-wrap gap-u-2">
                <TwButton
                    v-for="one in actions"
                    :key="one.action"
                    variant="outline"
                    :icon="one.toggle ? 'icon-[lucide--power]' : undefined"
                    :pressed="one.toggle ? one.on : undefined"
                    :label="one.label"
                    :disabled="off"
                    @click="act(one.action)" />
            </div>
        </template>
    </TwListRow>
</template>
