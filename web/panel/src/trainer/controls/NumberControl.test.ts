import { mount } from '@vue/test-utils';
import { expect, it } from 'vitest';
import { nextTick } from 'vue';

import NumberControl from './NumberControl.vue';

it('takes its staged number away with it', async () => {
    const control = { kind: 'number', min: 0, max: 100, step: 1, apply: true } as const;
    const staged: boolean[] = [];
    const onStaged = (waiting: boolean) => staged.push(waiting);
    const number = mount(NumberControl, {
        props: { name: 'Gold', control, value: 0, disabled: false, onStaged },
    });
    await number.find('input').trigger('keydown', { key: 'ArrowUp' });
    await nextTick();
    number.unmount();
    expect(staged).toEqual([true, false]);
});
