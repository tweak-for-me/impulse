<script setup lang="ts">
import { TwButton, TwModal } from '@tweak/ui';
import { computed, onBeforeUnmount, onMounted, ref, shallowRef, toRef, useTemplateRef, watch, watchEffect } from 'vue';

import type { MapProgress, MapScene } from '@/api';
import { useT } from '@/i18n/texts';
import { mapImage } from '@/session/map';
import type { Player } from '@/session/state';
import { useSession } from '@/session/store';
import { useDialogs } from '@/shared/dialogs';
import { useWide } from '@/shared/wide';
import { createCanvas, type MapCanvas } from '../canvas';
import MapFilters from './MapFilters.vue';
import MapResults from './MapResults.vue';
import { filterPins, indexOf, type LocalView, type Progress, shownGroups } from './model';
import PinCard from './PinCard.vue';
import { useActions } from './use-actions';

const props = defineProps<{ id: number; base: number; initial?: LocalView; scene: MapScene; player: Player | null; found: ReadonlySet<number>; progress: MapProgress }>();
const emit = defineEmits<{ failed: []; leave: [LocalView] }>();
const t = useT();
const wide = useWide();
const session = useSession();
const actions = useActions(toRef(props, 'id'), toRef(props, 'player'));
const { locked } = actions;
const index = indexOf(props.scene);
const { initial } = props;
const query = ref(initial?.query ?? '');
const status = ref<Progress>(initial?.progress ?? 'all');
const groups = shallowRef(initial?.groups ?? shownGroups(props.scene));
const tileSet = ref(initial?.tileSet ?? 0);
const labels = ref(initial?.labels ?? true);
const regions = ref(initial?.regions ?? true);
const pins = computed(() => filterPins(props.scene, index, props.found, {query: query.value, progress: status.value, groups: groups.value}));
const target = computed(() => props.player?.target == null ? undefined : index.byId.get(props.player.target));
const { open: dialog, model } = useDialogs<'filters' | 'results' | 'pin'>();
const filtering = model('filters');
const searching = model('results');
const showing = model('pin');
const selected = ref<number>();
const pin = computed(() => selected.value === undefined ? undefined : index.byId.get(selected.value));
const canvas = useTemplateRef('canvas');
const map = shallowRef<MapCanvas>();
let closed = false;

function select(id: number) {
    selected.value = id;
    map.value?.focus(id);
    dialog.value = 'pin';
}
watch(showing, open => {
    if (!open) {
        selected.value = undefined;
        map.value?.focus(null);
    }
});
watch(wide, () => { if (searching.value) searching.value = false; });
onMounted(async () => {
    if (!canvas.value) return;
    try {
        const owner = await createCanvas(canvas.value, props.scene, mapImage(props.id), select, initial?.camera);
        if (closed) owner.destroy();
        else map.value = owner;
    } catch {
        if (!closed) emit('failed');
    }
});
onBeforeUnmount(() => {
    closed = true;
    emit('leave', {
        base: props.base, camera: map.value?.camera() ?? initial?.camera,
        query: query.value, progress: status.value, groups: groups.value,
        tileSet: tileSet.value, labels: labels.value, regions: regions.value,
    });
    map.value?.destroy();
});
watchEffect(() => {
    void session.theme;
    map.value?.update(pins.value, props.found, tileSet.value, labels.value, regions.value);
});
watchEffect(() => {
    const p = props.player;
    map.value?.player(p?.at ?? null, p?.heading ?? null, p?.fresh ?? false, p?.target ?? null);
});
</script>

<template>
    <div class="flex min-h-0 flex-1 flex-col">
        <div class="flex shrink-0 items-center gap-u-2 px-u-4 pb-u-2">
            <div class="min-w-0 flex-1">
                <p class="type-name truncate">{{ scene.name }}</p>
                <p class="type-hint text-fg-3">{{ t('panel-map-progress', { done: progress.done, total: progress.total }) }}</p>
            </div>
            <TwButton v-if="!wide" square icon="icon-[lucide--search]" :aria-label="t('panel-map-search')" @click="searching = true" />
            <TwButton square icon="icon-[lucide--list-filter]" :aria-label="t('panel-map-filters')" @click="filtering = true" />
        </div>
        <div class="flex min-h-0 flex-1 border-y border-stroke-1">
            <aside v-if="wide" class="flex w-64 shrink-0 flex-col gap-u-2 border-r border-stroke-1 pt-u-2">
                <MapResults v-model="query" :pins :scene :found @select="select" />
            </aside>
            <div class="relative min-w-0 flex-1 overflow-hidden">
                <canvas ref="canvas" class="absolute inset-0 h-full w-full" :aria-label="scene.name" />
                <div class="absolute right-u-2 top-u-2 flex max-h-full flex-col gap-u-1 overflow-y-auto">
                    <TwButton square icon="icon-[lucide--plus]" :aria-label="t('panel-map-zoom-in')" @click="map?.zoom(2)" />
                    <TwButton square icon="icon-[lucide--minus]" :aria-label="t('panel-map-zoom-out')" @click="map?.zoom(0.5)" />
                    <TwButton square icon="icon-[lucide--compass]" :aria-label="t('panel-map-north')" @click="map?.north()" />
                    <TwButton v-if="player?.tracking" square icon="icon-[lucide--locate-fixed]" :disabled="!player.at" :aria-label="t('panel-map-follow')" @click="map?.follow()" />
                </div>
            </div>
        </div>
        <div v-if="player" class="flex shrink-0 flex-wrap items-center gap-u-2 px-u-3 py-u-2">
            <TwButton v-if="target" class="min-w-0 max-w-full flex-1" variant="link" @click="select(target.id)">
                <span class="truncate">{{ target.name }}</span>
                <span v-if="player.distance != null">{{ t('panel-map-distance', { distance: Math.round(player.distance) }) }}</span>
            </TwButton>
            <span v-if="!player.at" class="type-hint text-fg-3">{{ player.run === null ? t('panel-map-idle') : player.tracking ? t('panel-map-lost') : t('panel-map-no-tracking') }}</span>
            <template v-else>
                <TwButton icon="icon-[lucide--map-pin-plus]" :label="t('panel-map-pin')" :disabled="locked" @click="actions.pinHere(false)" />
                <TwButton v-if="player.shot" icon="icon-[lucide--camera]" :label="t('panel-map-shot')" :disabled="locked" @click="actions.pinHere(true)" />
            </template>
        </div>
        <TwModal v-if="!wide" v-model:open="searching" flush :title="t('panel-map-search')" :count="pins.length">
            <div class="flex h-[55dvh] flex-col gap-u-2">
                <MapResults v-model="query" :pins :scene :found @select="select" />
            </div>
        </TwModal>
        <MapFilters v-model:open="filtering" v-model:groups="groups" v-model:status="status" v-model:tile-set="tileSet" v-model:labels="labels" v-model:regions="regions" :scene :index />
        <PinCard v-if="pin" :key="pin.id" v-model:open="showing" :id :pin :player :actions :found="found.has(pin.id)" />
    </div>
</template>
