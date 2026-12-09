<script setup lang="ts">
import { TwButton, TwModal } from '@tweak/ui';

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
    <TwModal v-model:open="open" :title :description alert>
        <template #actions>
            <TwButton variant="outline" :label="t('panel-cancel')" @click="open = false" />
            <TwButton tone="danger" :label="confirm" @click="confirmed" />
        </template>
    </TwModal>
</template>
