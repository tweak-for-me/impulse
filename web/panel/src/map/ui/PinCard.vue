<script setup lang="ts">
import { TwButton, TwModal, TwSpinner } from '@tweak/ui';
import { computed, ref, shallowRef, watch } from 'vue';
import type { MapCard, MapPin } from '@/api';
import { useT } from '@/i18n/texts';
import { readCard } from '@/session/map';
import type { Player } from '@/session/state';
import ConfirmDialog from '@/shared/ConfirmDialog.vue';
import type { Actions } from './use-actions';

const props = defineProps<{ id: number; pin: MapPin; found: boolean; player: Player | null; actions: Actions }>();
const open = defineModel<boolean>('open', {required: true});
const t = useT();
const detail = shallowRef<MapCard>();
const failed = ref(false);
const attempt = ref(0);
const confirming = ref(false);
const tracked = computed(() => props.player?.target === props.pin.id);
const locked = props.actions.locked;
const canTeleport = computed(() => props.pin.teleport && props.player?.teleport && !!detail.value && (detail.value.position !== null || props.player.height));
watch([() => props.player?.run, canTeleport], () => { confirming.value = false; });
watch(attempt, (_, __, cleanup) => {
    failed.value = false;
    const request = new AbortController();
    cleanup(() => request.abort());
    readCard(props.id, props.pin.id, request.signal).then(
        data => { if (!request.signal.aborted) detail.value = data; },
        () => { if (!request.signal.aborted) failed.value = true; },
    );
}, {immediate: true});
</script>

<template>
    <TwModal v-model:open="open" :title="pin.name">
        <div class="flex flex-col gap-u-3">
            <TwButton v-if="failed" :label="t('panel-map-retry')" @click="attempt++" />
            <TwSpinner v-else-if="!detail" />
            <template v-else>
                <p v-if="detail.description" class="type-body whitespace-pre-wrap break-words">{{ detail.description }}</p>
                <p v-if="detail.position" class="type-hint text-fg-3">{{ detail.position.join(', ') }}</p>
            </template>
            <div class="flex flex-wrap gap-u-2">
                <TwButton :pressed="found" icon="icon-[lucide--check]" :label="found ? t('panel-map-unmark') : t('panel-map-mark')" @click="actions.found(pin.id, !found)" />
                <TwButton v-if="tracked" :disabled="locked" :label="t('panel-map-stop')" @click="actions.stop(pin.id)" />
                <TwButton v-else-if="player?.tracking" :disabled="locked || found" :label="t('panel-map-track')" @click="actions.track(pin.id)" />
                <TwButton v-if="canTeleport" :disabled="locked" :label="t('panel-map-teleport')" @click="confirming = true" />
            </div>
        </div>
    </TwModal>
    <ConfirmDialog v-if="canTeleport" v-model:open="confirming" :title="t('panel-map-confirm', {name: pin.name})" :description="t('panel-map-move')" :confirm="t('panel-map-teleport')" @confirm="actions.teleport(pin.id)" />
</template>
