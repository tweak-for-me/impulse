<script setup lang="ts">
import { applyTheme, TwBar, TwButton, TwCallout, TwToaster, useToast } from '@tweak/ui';
import { computed, defineAsyncComponent, ref, watch, watchEffect } from 'vue';

import { scripted } from '@/i18n/fonts';
import { provideTexts, texts } from '@/i18n/texts';
import GameHeader from '@/library/ui/GameHeader.vue';
import LibraryDrawer from '@/library/ui/LibraryDrawer.vue';
import LibrarySidebar from '@/library/ui/LibrarySidebar.vue';
import { hasMap, isLive, isOnline, valuesOf } from '@/session/state';
import { useSession } from '@/session/store';
import { useDialogs } from '@/shared/dialogs';
import { keepAwake, paintBars } from '@/shared/shell';
import { useWide } from '@/shared/wide';
import TrainerSheet from '@/trainer/ui/TrainerSheet.vue';

import BottomBar from './ui/BottomBar.vue';
import ConnectionDialog from './ui/ConnectionDialog.vue';
import Placeholder from './ui/Placeholder.vue';
import SessionStatus from './ui/SessionStatus.vue';
import TopBar from './ui/TopBar.vue';
import { why } from './why';

const state = useSession();
const words = computed(() => texts(state.locale?.tag ?? 'en', state.locale?.layers));
provideTexts(words);
const t = (id: string) => words.value.t(id);

// The page's language picks the phone's own fonts for what the theme's lack, and its numbers.
watchEffect(() => {
    document.documentElement.lang = words.value.tag;
});
watchEffect(() => {
    if (state.theme) applyTheme(scripted(state.theme.vars, state.locale?.script ?? 'default'));
    // The phone's system bars take the bar face: the kit's own until the theme comes.
    paintBars(getComputedStyle(document.documentElement).getPropertyValue('--bar-fill').trim());
});
// The phone stays on while the game runs, as a screen on a desk should.
watchEffect(() => keepAwake(isLive(state)));
const { add } = useToast();
watch(
    () => state.note,
    (note) => note && add({ title: note.text }),
);

const { open: dialog, model } = useDialogs<'connection' | 'library'>();
const connection = model('connection');
const library = model('library');

const game = computed(() => state.games.find((one) => one.game === state.trainer?.game) ?? null);
const blocked = computed(() => why(state, game.value));
const MapScreen = defineAsyncComponent(() => import('@/map/MapScreen.vue'));
const available = computed(() => hasMap(state, game.value?.game ?? null) ? game.value?.game : undefined);
const mapping = ref(false);
watch(available, () => { mapping.value = false; });
const values = computed(() => valuesOf(state));
const online = computed(() => isOnline(state));
// A link the page had and lost: the mods wait for it, the page keeps what it showed.
const lost = computed(() => state.hello !== null && state.link !== 'open');
const wide = useWide();
// The library stands beside the trainer once the app has spoken.
const sidebar = computed(() => wide.value && (!blocked.value || blocked.value === 'pick'));
const reload = () => location.reload();
</script>

<template>
    <!-- Notes stand above the bottom bar. -->
    <div class="flex h-dvh flex-col" :style="!wide && '--toast-offset-bottom: calc(var(--control-h-lg) + var(--unit) * 5 + 1px)'">
        <TopBar :link="state.link" @connection="dialog = 'connection'" />
        <div class="flex min-h-0 flex-1">
            <LibrarySidebar v-if="sidebar" :games="state.games" :run="state.run" :online />
            <!-- The top padding clears the pulse's dip, in this scroll and the sidebar's. -->
            <main class="min-h-0 min-w-0 flex-1 overscroll-contain pt-u-2" :class="mapping ? 'flex flex-col overflow-hidden' : 'overflow-y-auto'">
                <div v-if="lost" :class="wide ? 'px-u-6 pt-u-4' : 'px-u-4 pt-u-3'">
                    <TwCallout tone="danger" icon="icon-[lucide--wifi-off]" :description="t('panel-link-lost-body')" />
                </div>
                <Placeholder v-if="blocked" :why="blocked" />
                <template v-else-if="game && state.trainer">
                    <nav v-if="available !== undefined" class="flex shrink-0 items-center gap-u-2 px-u-4 py-u-2">
                        <TwButton icon="icon-[lucide--sliders-horizontal]" :pressed="!mapping" :label="t('panel-map-mods')" @click="mapping = false" />
                        <TwButton icon="icon-[lucide--map]" :pressed="mapping" :label="t('panel-map-title')" @click="mapping = true" />
                        <span v-if="mapping" class="type-name truncate text-fg-2">{{ game.name }}</span>
                    </nav>
                    <MapScreen v-if="mapping" :key="game.game" :game="game.game" />
                    <template v-else>
                        <GameHeader :game :run="state.run" :trainer="state.trainer" :online @library="dialog = 'library'">
                            <template #session>
                                <SessionStatus
                                    :game
                                    :run="state.run"
                                    :trainer="state.trainer"
                                    :values
                                    class="max-w-72 items-center self-stretch border-r border-stroke-1 pr-u-6 text-center" />
                            </template>
                        </GameHeader>
                        <TrainerSheet
                            :key="game.game"
                            :trainer="state.trainer"
                            :values
                            :online
                            :live="isLive(state)" />
                    </template>
                </template>
            </main>
        </div>
        <BottomBar
            v-if="!blocked && game && !wide"
            :game
            :run="state.run"
            :trainer="state.trainer"
            :values
            :online
            @library="dialog = 'library'" />
        <TwBar v-else-if="blocked === 'outdated' || (blocked === 'pick' && !wide)" edge="bottom" as="footer">
            <TwButton
                v-if="blocked === 'outdated'"
                block
                size="lg"
                tone="accent"
                icon="icon-[lucide--refresh-cw]"
                :label="t('panel-placeholder-reload')"
                @click="reload" />
            <TwButton
                v-else
                block
                size="lg"
                tone="accent"
                icon="icon-[lucide--library]"
                :label="t('panel-placeholder-browse')"
                aria-haspopup="dialog"
                @click="dialog = 'library'" />
        </TwBar>
        <ConnectionDialog v-model:open="connection" :link="state.link" :since="state.opened" />
        <LibraryDrawer v-if="!wide" v-model:open="library" :games="state.games" :run="state.run" :online />
        <TwToaster :aria-label="t('panel-notes')" :close-label="t('panel-note-dismiss')" />
    </div>
</template>

