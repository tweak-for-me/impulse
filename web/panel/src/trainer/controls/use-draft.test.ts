import { afterEach, describe, expect, it, vi } from 'vitest';
import { type EffectScope, effectScope, nextTick, ref } from 'vue';

import { useDraft } from './use-draft';

let scope: EffectScope;
const view = ref(0);
function drafted() {
    scope = effectScope();
    const made = scope.run(() => useDraft(() => view.value));
    if (!made) throw new Error('the scope ran nothing');
    return made;
}
afterEach(() => {
    scope.stop();
    view.value = 0;
    vi.useRealTimers();
});

describe('a draft', () => {
    it('outlives an older echo and ends on the echo of itself', async () => {
        const { shown, show } = drafted();
        show(1);
        show(2);
        view.value = 1;
        await nextTick();
        expect(shown.value).toBe(2);
        show(3);
        view.value = 3;
        await nextTick();
        view.value = 5;
        await nextTick();
        expect(shown.value).toBe(5);
    });

    it('ends on its own, unless held', () => {
        vi.useFakeTimers();
        const { shown, show } = drafted();
        show(4, true);
        vi.advanceTimersByTime(5000);
        expect(shown.value).toBe(4);
        show(6);
        vi.advanceTimersByTime(1500);
        expect(shown.value).toBe(0);
    });
});
