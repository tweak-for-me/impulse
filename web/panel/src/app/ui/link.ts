import type { Tone } from '@tweak/ui';
import { computed } from 'vue';

import { useT } from '@/i18n/texts';
import type { Link } from '@/session/state';

/** The link's tone: the word carries the state, the color repeats it. */
export const TONES: Record<Link, Tone> = { open: 'success', connecting: 'warning', lost: 'danger' };

export function useLinkWord(link: () => Link) {
    const t = useT();
    return computed(() => {
        switch (link()) {
            case 'open':
                return t('panel-link-open');
            case 'connecting':
                return t('panel-link-connecting');
            case 'lost':
                return t('panel-link-lost');
        }
    });
}
