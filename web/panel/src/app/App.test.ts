import { mount } from '@vue/test-utils';
import { afterEach, expect, it } from 'vitest';
import { nextTick } from 'vue';

import { play } from '@/session/demo';
import { receive } from '@/session/store';

import App from './App.vue';

afterEach(() => {
    document.body.innerHTML = '';
});

it('shows the open game and its mods as the app sends them', async () => {
    const app = mount(App, { attachTo: document.body });
    play();
    await nextTick();
    expect(app.text()).toContain('Ashfall Frontier');
    expect(app.text()).toContain('Unlimited Health');
    expect(app.find('[aria-label="Unlimited Health"]').exists()).toBe(true);
    app.unmount();
});

it('speaks the language the app names, over its own layer', async () => {
    const app = mount(App, { attachTo: document.body });
    receive({ type: 'locale', tag: 'ja', layers: ['panel-run-start = 開始！\n'], script: 'ja' });
    await nextTick();
    expect(document.documentElement.lang).toBe('ja');
    expect(app.text()).toContain('開始！');
    app.unmount();
});
