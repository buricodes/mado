import { shownOn, spotOf } from '../mado/library';
import type { Side, View, Wallpaper } from '../mado/types';

export type Mode = Side | 'both';

export const sidesOf = (mode: Mode): Side[] => (mode === 'both' ? ['desktop', 'lock'] : [mode]);

function describeOnlyScreen(name: string, mode: Mode) {
  return { desktop: name, lock: 'your Lock Screen', both: 'desktop and Lock Screen' }[mode];
}

export function describeTarget(ticked: string[], total: number, mode: Mode) {
  if (total === 1) return describeOnlyScreen(ticked[0], mode);
  const count = ticked.length;
  if (count === 1)
    return { desktop: ticked[0], lock: `${ticked[0]} Lock Screen`, both: `${ticked[0]} and its Lock Screen` }[mode];
  if (count === total) return { desktop: 'all displays', lock: 'every Lock Screen', both: 'everything' }[mode];
  return { desktop: `${count} displays`, lock: `${count} Lock Screens`, both: `${count} displays and Lock Screens` }[
    mode
  ];
}

export const isOnAll = (view: View, wallpaper: Wallpaper, displays: string[], mode: Mode) =>
  displays.every((display) =>
    sidesOf(mode).every(
      (side) =>
        shownOn(view, display, side)?.id === wallpaper.id && spotOf(view.library, display, side).plan === 'always',
    ),
  );
