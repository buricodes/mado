import { after, find, hasOwnLockScreen, shownOn, spotOf } from '../mado/library';
import type { Library, Plan, Pool, Spot, View, Wallpaper } from '../mado/types';
import type { Mode } from './target';

export const PLAN_WORDS: Record<Plan, string> = {
  always: 'all the time',
  halfHour: 'every 30 minutes',
  hour: 'every hour',
  day: 'every day',
  dayAndNight: 'by day',
};
export const POOL_WORDS: Record<Pool, string> = {
  all: 'every wallpaper',
  liked: 'the ones I like',
  own: 'my own files',
};
const PLANS = Object.keys(PLAN_WORDS) as Plan[];
const POOLS = Object.keys(POOL_WORDS) as Pool[];

export const changesByItself = (plan: Plan) => plan === 'halfHour' || plan === 'hour' || plan === 'day';

const isIn = (pool: Pool, w: Wallpaper) => pool === 'all' || (pool === 'liked' ? w.liked : w.origin === 'own');

const following = <T>(list: T[], now: T) => list[(list.indexOf(now) + 1) % list.length];

export function nextPlan(library: Library, spot: Spot): Spot {
  const plan = following(PLANS, spot.plan);
  if (plan !== 'dayAndNight') return { ...spot, plan };
  const night = find(library, spot.night)?.id ?? after(library, spot.wallpaper).id;
  return { ...spot, plan, night };
}

export function nextPool(library: Library, spot: Spot): Spot {
  const filled = POOLS.filter((pool) => library.wallpapers.some((w) => isIn(pool, w)));
  const pool = following(filled, spot.pool);
  const current = find(library, spot.wallpaper);
  if (current && isIn(pool, current)) return { ...spot, pool };
  const first = library.wallpapers.find((w) => isIn(pool, w));
  return { ...spot, pool, wallpaper: first?.id ?? spot.wallpaper };
}

function describeSpot(view: View, display: string, side: 'desktop' | 'lock') {
  const { plan } = spotOf(view.library, display, side);
  if (plan === 'dayAndNight') return 'Day and night';
  if (changesByItself(plan)) return `New ${PLAN_WORDS[plan]}`;
  return shownOn(view, display, side)?.name ?? 'Nothing yet';
}

export function describeScreen(view: View, display: string, mode: Mode) {
  if (mode === 'desktop') return describeSpot(view, display, 'desktop');
  if (mode === 'lock' && view.isMakingLock) return 'Getting it ready';
  const hasOwn = hasOwnLockScreen(view.library, display);
  if (mode === 'lock') return hasOwn ? describeSpot(view, display, 'lock') : 'As desktop';
  const isSame = shownOn(view, display, 'desktop')?.id === shownOn(view, display, 'lock')?.id;
  return isSame ? describeSpot(view, display, 'desktop') : 'Two wallpapers';
}
