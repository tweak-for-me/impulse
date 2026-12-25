import { onScopeDispose, shallowReadonly, shallowRef, watch } from 'vue';

import type { MapCommand, MapList, MapScene, MapStatus } from '@/api';

import { mapChannel, send, useSession } from '../store';
import { bits } from './bits';
import { controls } from './controls';
import { type MapResources, Reader } from './reader';

export { bits } from './bits';
export type { MapControls } from './controls';
export { imageReads, type MapImages, MapReadError, type MapResources } from './reader';
export type ReadyMap = Extract<Snapshot, { status: 'ready' }>;

type Revision = Extract<MapStatus, { status: 'ready' }>;

type Snapshot =
    | { status: 'idle' | 'loading' | 'closed' }
    | { status: 'failed'; why?: string }
    | {
          status: 'ready';
          base: number;
          id: number;
          scene: MapScene;
          /** The Found revision the list counted. */
          progress: number;
          found: ReadonlySet<number>;
          notes: number;
          files: number;
          /** This screen's list, as the PC counted it over `progress`. */
          list: MapList;
          resources: MapResources;
      };

export type SceneReader = MapResources & Pick<Reader, 'scene' | 'close'>;
let makeReader = (...args: ConstructorParameters<typeof Reader>): SceneReader =>
    new Reader(...args);

export function demoMaps(create: () => SceneReader) {
    makeReader = create;
}

type Current = {
    reader: SceneReader;
    revision: Revision;
    scene?: MapScene;
    list?: MapList;
    marks?: { text: string; found: ReadonlySet<number> };
};

/** A tab switch keeps the ready scene and its tiles, not the player lease. */
export function openMap(game: number, active = () => true) {
    const view = shallowRef<Snapshot>({ status: 'idle' });
    const visible = shallowRef(document.visibilityState === 'visible');
    let current: Current | null = null;
    let rechecking: number | undefined;
    let away = false;
    const control = controls((cmd) => channel.send(cmd));
    const screen = { view: shallowReadonly(view), close, retry, command, choose, control };
    let closed = useSession().maps?.game !== game;
    if (closed) {
        view.value = { status: 'closed' };
        return screen;
    }
    const channel = mapChannel(game, (event) => {
        if (event === 'leave') return close();
        if (event === 'offline') return clear({ status: 'idle' });
        if (event.type === 'maps') {
            if (event.game !== game) return close();
            return renew();
        }
        if (event.type === 'map_player' || event.type === 'map_result')
            return control.receive(event);
        if (event.type === 'map_list') {
            if (current) {
                current.list = event.list;
                present(current);
            }
            return;
        }
        if (event.map.status !== 'ready') return visible.value ? clear(event.map) : pause();
        accept(event.map);
    });
    watch(
        [view, visible, active],
        ([state, foreground, shown]) => {
            control.show(foreground && shown && state.status === 'ready' ? state.id : undefined);
        },
        { flush: 'sync' },
    );

    /** Scene, Found and list together, once the list counted that Found. The last match stays while the next is pending. */
    function present(copy: Current) {
        const { scene, list, revision } = copy;
        if (
            copy !== current ||
            !visible.value ||
            !scene ||
            list?.scene !== revision.scene ||
            list.progress !== revision.progress
        )
            return;
        if (copy.marks?.text !== revision.found) {
            try {
                const found = new Set(bits(revision.found, scene.pins.length));
                copy.marks = { text: revision.found, found };
            } catch {
                return clear({ status: 'failed' });
            }
        }
        view.value = {
            status: 'ready',
            base: revision.base,
            id: revision.scene,
            scene,
            progress: revision.progress,
            found: copy.marks.found,
            notes: revision.notes,
            files: revision.files,
            list,
            resources: copy.reader,
        };
        control.presented(list.progress);
    }

    /** A change to this screen's list, on the scene it shows. */
    function command(change: MapCommand) {
        if (view.value.status === 'ready')
            channel.send({ type: 'map', scene: view.value.id, command: change });
    }

    /** Switches the map the desktop and every screen show, as its tab does. */
    function choose(map: number) {
        const tabs = useSession().maps;
        const name = tabs?.maps[map];
        if (!closed && tabs?.game === game && tabs.chosen !== map && name !== undefined)
            send({ type: 'choose_map', game, map, name });
    }

    function clear(next: Snapshot) {
        const previous = current;
        current = null;
        previous?.reader.close();
        view.value = next;
    }

    function accept(revision: Revision) {
        if (
            !current ||
            current.revision.scene !== revision.scene ||
            current.revision.base !== revision.base
        ) {
            if (!visible.value) return pause();
            clear({ status: 'loading' });
            const reader = makeReader(revision.scene, (status) => {
                if (status === 401) return close();
                if (!visible.value) return pause();
                // A frame from before pagehide can arrive before the renewed watch takes effect.
                if (rechecking === revision.scene) return clear({ status: 'failed' });
                rechecking = revision.scene;
                clear({ status: 'loading' });
                channel.watch(true);
            });
            current = { reader, revision };
            void load(current);
            return;
        }
        current.revision = revision;
        present(current);
    }

    async function load(copy: Current) {
        try {
            copy.scene = await copy.reader.scene();
            present(copy);
        } catch {
            if (copy === current) clear({ status: 'failed' });
        }
    }

    function pause() {
        channel.watch(false);
        clear({ status: 'idle' });
    }

    /** A retained watch still needs the app's replay to notice a scene change. */
    function renew() {
        if (closed || away || useSession().maps?.game !== game) return;
        if (!visible.value && view.value.status !== 'ready') return;
        rechecking = undefined;
        if (view.value.status === 'idle') view.value = { status: 'loading' };
        channel.watch(true);
    }

    function visibility() {
        visible.value = !away && document.visibilityState === 'visible';
        if (!visible.value) {
            if (view.value.status !== 'ready') pause();
        } else if (view.value.status === 'idle') renew();
        else if (current) present(current);
    }

    function hide() {
        away = true;
        pause();
    }

    function show() {
        away = false;
        visibility();
    }

    function close() {
        if (closed) return;
        closed = true;
        document.removeEventListener('visibilitychange', visibility);
        window.removeEventListener('pagehide', hide);
        window.removeEventListener('pageshow', show);
        channel.close();
        clear({ status: 'closed' });
    }

    function retry() {
        if (view.value.status !== 'failed') return;
        clear({ status: 'loading' });
        channel.watch(true);
    }

    document.addEventListener('visibilitychange', visibility);
    window.addEventListener('pagehide', hide);
    window.addEventListener('pageshow', show);
    onScopeDispose(close, true);
    renew();
    return screen;
}
