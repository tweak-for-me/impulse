import type { Game } from '@/api';
import { spot } from '@/shared/spot';

/** The games whose name has `query`: the one playing, the favorites, then all of them in the app's order. */
export function arranged(
    games: Game[],
    query: string,
): { playing: Game[]; favorites: Game[]; all: Game[] } {
    const all = games.filter((game) => spot(game.name, query) !== null);
    return {
        playing: all.filter((game) => game.live),
        favorites: all.filter((game) => game.favorite),
        all,
    };
}
