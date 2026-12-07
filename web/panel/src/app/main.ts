import { createApp } from 'vue';

import { connect } from '@/session/store';

import App from './App.vue';
import '../index.css';

if (import.meta.env.DEV && new URLSearchParams(location.search).has('demo')) {
    import('@/session/demo').then(({ play }) => play());
} else {
    void connect();
}

createApp(App).mount('#app');
