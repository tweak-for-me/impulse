<script setup lang="ts">
import { TwButton, TwEmpty, TwSpinner } from '@tweak/ui';

import { shallowRef, watch } from 'vue';
import { useT } from '@/i18n/texts';
import MapBoard from './ui/MapBoard.vue';
import type { LocalView } from './ui/model';
import { useMapData } from './ui/use-map-data';

const props = defineProps<{ game: number }>();
const { offered, scene, id, player, found, progress, failed, progressFailed, retry } = useMapData(props.game);
const t = useT();
const local = shallowRef<LocalView>();
watch(() => offered.value?.base, () => { local.value = undefined; });
function keep(view: LocalView) {
    if (view.base === offered.value?.base) local.value = view;
}
</script>

<template>
    <div v-if="failed || progressFailed || offered?.error" class="flex flex-1 flex-col items-center justify-center gap-u-3">
        <TwEmpty :title="offered?.error || t('panel-map-failed')" />
        <TwButton icon="icon-[lucide--refresh-cw]" :label="t('panel-map-retry')" @click="retry" />
    </div>
    <MapBoard v-else-if="scene && progress && offered" :key="id" :base="offered.base" :initial="local"
        :scene :id :player :found :progress @leave="keep" @failed="failed = true" />
    <div v-else class="flex flex-1 items-center justify-center gap-u-2" role="status">
        <TwSpinner />{{ t('panel-map-loading') }}
    </div>
</template>
