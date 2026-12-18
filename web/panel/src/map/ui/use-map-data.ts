import { computed, onBeforeUnmount, ref, shallowRef, watch } from 'vue';

import type { MapProgress, MapScene } from '@/api';
import { readProgress, readScene } from '@/session/map';
import { send, useSession, watchMap } from '@/session/store';

export function useMapData(game: number) {
    const session = useSession();
    const scene = shallowRef<MapScene | null>(null);
    const progress = shallowRef<MapProgress | null>(null);
    const found = computed(() => new Set(progress.value?.found));
    const offered = computed(() => (session.map?.game === game ? session.map : null));
    const id = computed(() => offered.value?.scene ?? 0);
    const player = computed(() =>
        session.player?.scene === id.value && session.player.game === game ? session.player : null,
    );
    const failed = ref(false);
    const progressFailed = ref(false);
    const attempt = ref(0);

    watchMap(game);
    onBeforeUnmount(() => watchMap(null));
    watch(
        [id, attempt],
        ([sceneId], _, cleanup) => {
            scene.value = null;
            progress.value = null;
            failed.value = false;
            if (!sceneId) return;
            const request = new AbortController();
            cleanup(() => request.abort());
            readScene(sceneId, request.signal).then(
                (data) => {
                    if (!request.signal.aborted) scene.value = data;
                },
                () => {
                    if (!request.signal.aborted) failed.value = true;
                },
            );
        },
        { immediate: true },
    );
    watch(
        [id, () => offered.value?.progress, attempt],
        ([sceneId, revision], _, cleanup) => {
            progressFailed.value = false;
            if (!sceneId || revision === undefined) return;
            const request = new AbortController();
            cleanup(() => request.abort());
            readProgress(sceneId, revision, request.signal).then(
                (data) => {
                    if (!request.signal.aborted) progress.value = data;
                },
                () => {
                    if (!request.signal.aborted) progressFailed.value = true;
                },
            );
        },
        { immediate: true },
    );

    function retry() {
        if (offered.value?.error) send({ type: 'watch_map', game });
        else attempt.value++;
    }
    return { offered, scene, id, player, found, progress, failed, progressFailed, retry };
}
