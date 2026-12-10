import { expect, it, vi } from 'vitest';

import { VERSION } from '@/api';

import { connect, send, useSession } from './store';

class FakeSocket {
    static readonly OPEN = 1;
    static made: FakeSocket[] = [];
    readyState = 0;
    sent: string[] = [];
    onopen: (() => void) | null = null;
    onmessage: ((event: { data: string }) => void) | null = null;
    onclose: (() => void) | null = null;

    constructor() {
        FakeSocket.made.push(this);
    }

    send(data: string): void {
        this.sent.push(data);
    }

    close(): void {
        this.onclose?.();
    }

    up(): void {
        this.readyState = FakeSocket.OPEN;
        this.onopen?.();
    }

    hello(): void {
        this.onmessage?.({ data: JSON.stringify({ type: 'hello', version: VERSION }) });
    }
}

it("sends over a new code's socket only after its own hello", async () => {
    vi.stubGlobal('WebSocket', FakeSocket);
    vi.stubGlobal('fetch', async () => ({ ok: true }));
    await connect();
    const [first] = FakeSocket.made;
    first?.up();
    first?.hello();
    expect(useSession().link).toBe('open');

    location.hash = '#c0de';
    await vi.waitFor(() => expect(FakeSocket.made).toHaveLength(2));
    const second = FakeSocket.made[1];
    second?.up();
    first?.hello();
    send({ type: 'stop', game: 1 });
    expect([useSession().link, second?.sent]).toEqual(['connecting', []]);

    second?.hello();
    send({ type: 'stop', game: 1 });
    expect(second?.sent).toHaveLength(1);
});
