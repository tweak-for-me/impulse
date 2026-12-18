import { computed, type Ref, ref, watch } from 'vue';

import type { MapAction } from '@/api';
import { sendMap } from '@/session/map';
import type { Player } from '@/session/state';
import { isOnline } from '@/session/state';
import { useSession } from '@/session/store';

/**
 * What the screen asks of the app. A request that acts on the run is sent once and then waits for the app to answer
 * (a new player view, a note, or the link going): a second press cannot repeat it.
 */
export function useActions(scene: Ref<number>, player: Ref<Player | null>) {
    const session = useSession();
    const pending = ref(false);
    watch([() => session.player, () => session.note, () => isOnline(session)], () => {
        pending.value = false;
    });
    const locked = computed(() => pending.value || player.value?.busy === true);

    const found = (pin: number, on: boolean) => sendMap(scene.value, { type: 'found', pin, on });

    function onRun(make: (run: number) => MapAction): void {
        const run = player.value?.run;
        if (run == null || locked.value) return;
        pending.value = true;
        sendMap(scene.value, make(run));
    }

    return {
        locked,
        found,
        track: (pin: number) => onRun((run) => ({ type: 'track', run, pin })),
        stop: (pin: number) => onRun((run) => ({ type: 'stop', run, pin })),
        teleport: (pin: number) => onRun((run) => ({ type: 'teleport', run, pin })),
        pinHere: (shot: boolean) => onRun((run) => ({ type: 'pin_here', run, shot })),
    };
}

export type Actions = ReturnType<typeof useActions>;
