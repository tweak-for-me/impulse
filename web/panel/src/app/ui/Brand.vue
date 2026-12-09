<script setup lang="ts">
import { BEAT } from './beat';

/** The name on the pulse, as the desktop's title bar draws them: a short tail fading in on the bar's hairline, the
 *  beat, a long tail fading out under the name. The bar is the positioned parent; the dip shows over the page. */
const SCALE = [3, 2.5] as const;
const LEAD = 14;
const TAIL = 160;
// Room for the miters past the beat's peaks.
const UP = 13;
const DOWN = 14;
const WIDE = BEAT[3][0] * SCALE[0];
const at = (x: number, y: number) => `${x},${UP + 0.5 + y}`;
const points = [
    at(LEAD - 1, 0),
    ...BEAT.map(([x, y]) => at(LEAD + x * SCALE[0], y * SCALE[1])),
    at(LEAD + WIDE + 1, 0),
].join(' ');
// The bar's content starts four units in: the name starts where the long tail does.
const name = { marginLeft: `calc(${LEAD + WIDE}px - var(--unit) * 4)` };
const pulse = { left: 'env(safe-area-inset-left, 0px)', top: `calc(100% - ${UP}px)` };
</script>

<template>
    <svg
        class="pointer-events-none absolute text-accent"
        :style="pulse"
        :width="LEAD + WIDE + TAIL"
        :height="UP + 1 + DOWN"
        aria-hidden="true">
        <defs>
            <linearGradient id="pulse-in">
                <stop offset="0" stop-color="currentColor" stop-opacity="0" />
                <stop offset="1" stop-color="currentColor" />
            </linearGradient>
            <linearGradient id="pulse-out">
                <stop offset="0" stop-color="currentColor" />
                <stop offset="1" stop-color="currentColor" stop-opacity="0" />
            </linearGradient>
        </defs>
        <rect :y="UP" :width="LEAD" height="1" fill="url(#pulse-in)" />
        <!-- The hairline stops where the beat leaves it. -->
        <rect :x="LEAD" :y="UP" :width="WIDE" height="1" style="fill: var(--bar-fill)" />
        <rect :x="LEAD + WIDE" :y="UP" :width="TAIL" height="1" fill="url(#pulse-out)" />
        <polyline
            :points
            fill="none"
            stroke="currentColor"
            stroke-width="1.5"
            stroke-linejoin="miter"
            stroke-miterlimit="4" />
    </svg>
    <span class="type-heading truncate text-fg-1" :style="name">Impulse</span>
</template>
