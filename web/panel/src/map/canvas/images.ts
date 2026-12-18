import type { Fetch } from './types';

const BACKOFF = 1000;
const BACKOFF_MOST = 60_000;
const FORGET = 2048;

interface Entry {
    key: string;
    state: 'queued' | 'loading' | 'ready' | 'failed';
    bitmap?: ImageBitmap;
    bytes: number;
    tries: number;
    due: number;
    /** The frame that last drew it. */
    used: number;
    /** The frame that last asked for it. */
    asked: number;
    priority: number;
    attempt?: Attempt;
}

interface Attempt {
    control: AbortController;
    live: boolean;
}

export interface ImagesOptions {
    fetch: Fetch;
    /** Decoded bytes kept. */
    limit: number;
    /** Requests in flight. */
    concurrent: number;
    /** An image arrived, or a failed one may be asked for again. */
    changed(): void;
    decode?(blob: Blob): Promise<ImageBitmap>;
    now?(): number;
}

/**
 * Images by path: only those a frame asks for are fetched, nearest first and a few at once; what no frame asks
 * for any more is cancelled; decoded bitmaps are kept within a byte budget, the least recently drawn dropped;
 * a failure waits, doubling, before it is asked for again.
 */
export class Images {
    private entries = new Map<string, Entry>();
    private frame = 0;
    private active = 0;
    private total = 0;
    private timer: ReturnType<typeof setTimeout> | undefined;
    private dead = false;
    private fetch: Fetch;
    private limit: number;
    private concurrent: number;
    private changed: () => void;
    private decode: (blob: Blob) => Promise<ImageBitmap>;
    private now: () => number;

    constructor(options: ImagesOptions) {
        this.fetch = options.fetch;
        this.limit = options.limit;
        this.concurrent = options.concurrent;
        this.changed = options.changed;
        this.decode = options.decode ?? ((blob) => createImageBitmap(blob));
        this.now = options.now ?? (() => performance.now());
    }

    /** Starts a frame: what it does not ask for by `end` is no longer wanted. */
    begin() {
        this.frame++;
    }

    /** The image if it is here; else asks for it, lower `priority` first. */
    get(key: string, priority: number): ImageBitmap | undefined {
        if (this.dead) return undefined;
        let entry = this.entries.get(key);
        if (!entry) {
            entry = {
                key,
                state: 'queued',
                bytes: 0,
                tries: 0,
                due: 0,
                used: 0,
                asked: 0,
                priority,
            };
            this.entries.set(key, entry);
        }
        entry.priority = entry.asked === this.frame ? Math.min(entry.priority, priority) : priority;
        entry.asked = this.frame;
        if (entry.state === 'ready') {
            entry.used = this.frame;
            return entry.bitmap;
        }
        if (entry.state === 'failed' && this.now() >= entry.due) entry.state = 'queued';
        return undefined;
    }

    /** The image if it is here, without asking for it: a stand-in. */
    peek(key: string): ImageBitmap | undefined {
        const entry = this.entries.get(key);
        if (entry?.state !== 'ready') return undefined;
        entry.used = this.frame;
        return entry.bitmap;
    }

    /** Ends a frame: cancels what it did not ask for, starts what it did, trims the cache. */
    end() {
        if (this.dead) return;
        const queued: Entry[] = [];
        let retry = Number.POSITIVE_INFINITY;
        for (const entry of this.entries.values()) {
            const wanted = entry.asked === this.frame;
            if (
                !wanted &&
                (entry.state === 'loading' ||
                    entry.state === 'queued' ||
                    !Number.isFinite(entry.due))
            ) {
                this.drop(entry);
            } else if (wanted && entry.state === 'queued') {
                queued.push(entry);
            } else if (wanted && entry.state === 'failed') {
                retry = Math.min(retry, entry.due);
            }
        }
        queued.sort((a, b) => a.priority - b.priority);
        for (const entry of queued) {
            if (this.active >= this.concurrent) break;
            this.start(entry);
        }
        this.trim();
        this.wake(retry);
    }

    /** Cancels and closes what is under `prefix`: another set's. */
    forget(prefix: string) {
        for (const entry of [...this.entries.values()]) {
            if (entry.key.startsWith(prefix)) this.drop(entry);
        }
    }

    /** Aborts everything, closes every bitmap; the cache takes no more. */
    destroy() {
        this.dead = true;
        clearTimeout(this.timer);
        for (const entry of [...this.entries.values()]) this.drop(entry);
        this.entries.clear();
    }

    /** Requests in flight. */
    get loading() {
        return this.active;
    }

    /** Decoded bytes held. */
    get bytes() {
        return this.total;
    }

    private drop(entry: Entry) {
        this.release(entry.attempt, true);
        if (entry.bitmap) {
            this.total -= entry.bytes;
            entry.bitmap.close();
        }
        this.entries.delete(entry.key);
    }

    private release(attempt: Attempt | undefined, abort: boolean) {
        if (!attempt?.live) return;
        attempt.live = false;
        this.active--;
        if (abort) attempt.control.abort();
    }

    private start(entry: Entry) {
        const attempt: Attempt = { control: new AbortController(), live: true };
        entry.state = 'loading';
        entry.attempt = attempt;
        this.active++;
        this.fetch(entry.key, attempt.control.signal)
            .then((blob) => this.decode(blob))
            .then(
                (bitmap) => this.arrived(entry, attempt, bitmap),
                () => this.failed(entry, attempt),
            );
    }

    private arrived(entry: Entry, attempt: Attempt, bitmap: ImageBitmap) {
        const current = !this.dead && entry.attempt === attempt && attempt.live;
        if (!current) {
            bitmap.close();
            return;
        }
        this.release(attempt, false);
        entry.attempt = undefined;
        entry.bitmap = bitmap;
        entry.bytes = bitmap.width * bitmap.height * 4;
        entry.state = 'ready';
        entry.used = this.frame;
        this.total += entry.bytes;
        this.trim();
        this.changed();
        this.refill();
    }

    private failed(entry: Entry, attempt: Attempt) {
        // Cancelled, or the cache is gone: not a failure of the image.
        if (this.dead || entry.attempt !== attempt || !attempt.live) return;
        this.release(attempt, false);
        entry.attempt = undefined;
        entry.tries++;
        entry.state = 'failed';
        entry.due = this.now() + Math.min(BACKOFF * 2 ** (entry.tries - 1), BACKOFF_MOST);
        if (entry.asked === this.frame) this.wake(entry.due);
        this.prune();
        this.refill();
    }

    /** A request ended: the next one of this frame's wanted starts. */
    private refill() {
        const queued = [...this.entries.values()]
            .filter((entry) => entry.state === 'queued' && entry.asked === this.frame)
            .sort((a, b) => a.priority - b.priority);
        for (const entry of queued) {
            if (this.active >= this.concurrent) break;
            this.start(entry);
        }
    }

    private trim() {
        if (this.total <= this.limit) return;
        const ready = [...this.entries.values()]
            .filter((entry) => entry.state === 'ready')
            .sort((a, b) => a.asked - b.asked || a.used - b.used);
        for (const entry of ready) {
            if (this.total <= this.limit) break;
            this.drop(entry);
            // A viewport larger than the cache must not reload its evictions every frame.
            if (entry.asked === this.frame) {
                entry.bitmap = undefined;
                entry.state = 'failed';
                entry.due = Number.POSITIVE_INFINITY;
                this.entries.set(entry.key, entry);
            }
        }
    }

    // Failures nobody asks for any more are not kept without bound.
    private prune() {
        if (this.entries.size <= FORGET) return;
        for (const entry of [...this.entries.values()]) {
            if (entry.state === 'failed' && entry.asked !== this.frame) this.drop(entry);
        }
    }

    private wake(due: number) {
        clearTimeout(this.timer);
        this.timer = undefined;
        if (!Number.isFinite(due)) return;
        this.timer = setTimeout(
            () => {
                this.timer = undefined;
                if (!this.dead) this.changed();
            },
            Math.max(0, due - this.now()),
        );
    }
}
