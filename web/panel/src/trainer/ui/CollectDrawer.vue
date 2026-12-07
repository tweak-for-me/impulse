<script setup lang="ts">
import { TwButton, TwDrawer, TwFormField, TwInput } from '@tweak/ui';
import { computed, ref, watch } from 'vue';

import { useT } from '@/i18n/texts';
import { send } from '@/session/store';

/** A new collection of the mods that are on now, under a name. */
const props = defineProps<{ sheet: number; online: boolean }>();
const open = defineModel<boolean>('open', { required: true });

const t = useT();
const name = ref('');
const named = computed(() => name.value.trim());
watch(open, () => (name.value = ''));

// Offline the name stays typed until the link is back.
function save(): void {
    if (!named.value || !props.online) return;
    send({ type: 'collect', sheet: props.sheet, name: named.value });
    open.value = false;
}
</script>

<template>
    <TwDrawer
        v-model:open="open"
        :title="t('panel-collect-title')"
        :description="t('panel-collect-tip')"
        :close-label="t('panel-drawer-close')">
        <TwFormField :label="t('panel-collect-name')">
            <TwInput v-model="name" @submit="save" />
        </TwFormField>
        <template #footer>
            <TwButton variant="outline" block :label="t('panel-cancel')" @click="open = false" />
            <TwButton tone="accent" block :label="t('panel-collect-save')" :disabled="!named || !online" @click="save" />
        </template>
    </TwDrawer>
</template>
