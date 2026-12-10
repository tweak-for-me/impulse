import { describe, expect, it } from 'vitest';

import { formatClock } from './clock';

describe('formatClock', () => {
    it('shows hours only from the first, in the language digits', () => {
        expect(formatClock('en', 59.9)).toBe('00:59');
        expect(formatClock('en', 3661)).toBe('1:01:01');
        expect(formatClock('ar-EG', 3661)).toBe('١:٠١:٠١');
    });
});
