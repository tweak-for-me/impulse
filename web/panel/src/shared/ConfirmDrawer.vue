<script setup lang="ts">
import { TwButton, TwDrawer } from '@tweak/ui';

import { useT } from '@/i18n/texts';

/** A question that needs an answer: Cancel, or `confirm` in the danger tone. */
defineProps<{ title: string; description: string; confirm: string }>();
const emit = defineEmits<{ confirm: [] }>();
const open = defineModel<boolean>('open', { required: true });

const t = useT();

// The answer first: closing may drop what the question was about.
function confirmed(): void {
    emit('confirm');
    open.value = false;
}
</script>

<template>
    <TwDrawer v-model:open="open" :title :description :close-label="t('panel-drawer-close')">
        <template #footer>
            <TwButton variant="outline" block :label="t('panel-cancel')" @click="open = false" />
            <TwButton tone="danger" block :label="confirm" @click="confirmed" />
        </template>
    </TwDrawer>
</template>
