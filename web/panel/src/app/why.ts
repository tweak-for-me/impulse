import type { Game } from '@/api';
import { isOutdated, type State } from '@/session/state';

/** Why no trainer shows. */
export type Why = 'refused' | 'outdated' | 'offline' | 'connecting' | 'pick';

/** `null` when the trainer can show: the open game is listed and the app speaks our protocol. */
export function why(state: State, game: Game | null): Why | null {
    if (state.refused) return 'refused';
    if (isOutdated(state)) return 'outdated';
    if (!state.hello) return state.link === 'lost' ? 'offline' : 'connecting';
    return game && state.trainer ? null : 'pick';
}
