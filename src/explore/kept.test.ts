import { describe, expect, it } from 'vitest';
import { isFresh, newest } from './kept';

const DAY = 24 * 60 * 60 * 1000;
const NOW = 100 * DAY;

describe('remembered searches', () => {
  it('are used for a week', () => {
    expect(isFresh(NOW - 6 * DAY, NOW)).toBe(true);
    expect(isFresh(NOW - 8 * DAY, NOW)).toBe(false);
  });

  it('drop the oldest ones and the ones past a week', () => {
    const many = Object.fromEntries(Array.from({ length: 30 }, (_, n) => [`video ${n}`, { at: NOW - n, list: [] }]));
    const kept = newest({ ...many, 'video old': { at: NOW - 8 * DAY, list: [] } }, NOW);
    expect(Object.keys(kept)).toHaveLength(24);
    expect(kept['video 0']).toBeDefined();
    expect(kept['video 29']).toBeUndefined();
    expect(kept['video old']).toBeUndefined();
  });
});
