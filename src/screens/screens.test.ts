import { describe, expect, it } from 'vitest';
import type { Library, Spot, View, Wallpaper } from '../mado/types';
import { frameOf, MIDDLE, movedBy } from './place';
import { describeScreen, nextPlan, nextPool } from './plan';
import { describeTarget, isOnAll, type Mode } from './target';

const wallpaper = (id: string, more: Partial<Wallpaper> = {}) =>
  ({ id, name: id.toUpperCase(), origin: 'starter', liked: false, ...more }) as Wallpaper;
const spot = (id: string, more: Partial<Spot> = {}): Spot => ({
  wallpaper: id,
  plan: 'always',
  pool: 'all',
  night: null,
  turned: 0,
  places: {},
  ...more,
});
const library = {
  wallpapers: [wallpaper('a'), wallpaper('b', { liked: true }), wallpaper('c')],
  showing: { left: spot('a'), right: spot('b', { plan: 'hour' }) },
  lock: { left: spot('c') },
  latest: 'a',
} as unknown as Library;
const view = { library, isNight: false, isMakingLock: false } as View;

describe('where a wallpaper goes', () => {
  const words = (count: number, total: number) =>
    (['desktop', 'lock', 'both'] as Mode[]).map((mode) =>
      describeTarget(['Built in', 'L27i', 'XZ306C'].slice(0, count), total, mode),
    );
  it('is named the way people would say it', () => {
    expect(words(3, 3)).toEqual(['all displays', 'every Lock Screen', 'everything']);
    expect(words(2, 3)).toEqual(['2 displays', '2 Lock Screens', '2 displays and Lock Screens']);
    expect(words(1, 3)).toEqual(['Built in', 'Built in Lock Screen', 'Built in and its Lock Screen']);
    expect(words(1, 1)).toEqual(['Built in', 'your Lock Screen', 'desktop and Lock Screen']);
  });
  it('counts as on only when every chosen side shows it for good', () => {
    expect(isOnAll(view, library.wallpapers[0], ['left'], 'desktop')).toBe(true);
    expect(isOnAll(view, library.wallpapers[0], ['left'], 'both')).toBe(false);
    expect(isOnAll(view, library.wallpapers[1], ['right'], 'desktop')).toBe(false);
  });
});

describe('a screen', () => {
  it('says what it shows', () => {
    expect(describeScreen(view, 'left', 'both')).toBe('Two wallpapers');
    expect(describeScreen(view, 'right', 'lock')).toBe('As desktop');
    expect(describeScreen(view, 'right', 'desktop')).toBe('New every hour');
  });
  it('gets a night wallpaper when it starts to change with the day', () => {
    expect(nextPlan(library, spot('a', { plan: 'day' }))).toMatchObject({ plan: 'dayAndNight', night: 'b' });
  });
  it('skips empty groups and shows one from the group that was picked', () => {
    expect(nextPool(library, spot('a'))).toMatchObject({ pool: 'liked', wallpaper: 'b' });
    expect(nextPool(library, spot('b', { pool: 'liked' })).pool).toBe('all');
  });
});

describe('the part of a picture you see', () => {
  const picture = { w: 1600, h: 900 };
  const tall = { w: 450, h: 900 };
  it('follows the pointer exactly and stops at the edge', () => {
    const start = frameOf(MIDDLE, picture, tall);
    expect(frameOf(movedBy(MIDDLE, 100, 40, picture, tall), picture, tall).x - start.x).toBeCloseTo(100);
    expect(movedBy(MIDDLE, 5000, 0, picture, tall).x).toBe(0);
    expect(movedBy(MIDDLE, 0, 40, picture, tall).y).toBe(0.5);
  });
});
