import type { Library, Movement, Side, Spot, View, Wallpaper } from './types';

const MOVEMENT_NAMES: Record<Movement, string> = {
  still: 'Still',
  drift: 'Drift',
  snow: 'Snow',
  rain: 'Rain',
  mist: 'Mist',
  stars: 'Stars',
};
export const MOVEMENTS = Object.entries(MOVEMENT_NAMES) as [Movement, string][];

export const find = (library: Library, id: string | null | undefined) => library.wallpapers.find((w) => w.id === id);

export const needsMadoLive = ({ live, screensLeft, library }: View) =>
  library.settings.lockScreen === 'moving' && (live === 'notChosen' || screensLeft.length > 0);

export const hasOwnLockScreen = (library: Library, display: string) => display in library.lock;

export function spotOf(library: Library, display: string, side: Side): Spot {
  const own = side === 'lock' ? library.lock[display] : undefined;
  const nothingYet: Spot = {
    wallpaper: library.latest ?? '',
    plan: 'always',
    pool: 'all',
    night: null,
    turned: 0,
    places: {},
  };
  return own ?? library.showing[display] ?? nothingYet;
}

export function shownOn({ library, isNight }: View, display: string, side: Side = 'desktop'): Wallpaper | undefined {
  const spot = spotOf(library, display, side);
  const wanted = isNight && spot.plan === 'dayAndNight' && spot.night ? spot.night : spot.wallpaper;
  return find(library, wanted) ?? find(library, library.latest);
}

export function about(w: Wallpaper) {
  const what = w.kind === 'video' ? 'Video' : MOVEMENT_NAMES[w.movement];
  if (w.origin !== 'own') return `${what}  ·  ${w.credit}`;
  return w.kind === 'video' ? 'Your video' : `Your picture  ·  ${what}`;
}

export function after(library: Library, id: string | undefined) {
  const place = library.wallpapers.findIndex((w) => w.id === id);
  return library.wallpapers[(place + 1) % library.wallpapers.length];
}
