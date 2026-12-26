import { find } from '../mado/library';
import type { Library, Spot } from '../mado/types';
import { WordButton } from '../shared/WordButton';
import { changesByItself, nextPlan, nextPool, PLAN_WORDS, POOL_WORDS } from './plan';

export type Picking = 'day' | 'night';

export function ScreenSentence({
  library,
  spot,
  isFollowing,
  change,
  pick,
}: {
  library: Library;
  spot: Spot;
  isFollowing: boolean;
  change: (spot: Spot) => void;
  pick: (which: Picking) => void;
}) {
  const nameOf = (id: string | null) => find(library, id)?.name ?? 'nothing yet';
  if (isFollowing)
    return (
      <p className="sentence">
        Show <WordButton text="the same as the desktop" onClick={() => pick('day')} />.
      </p>
    );
  const plan = <WordButton text={PLAN_WORDS[spot.plan]} onClick={() => change(nextPlan(library, spot))} />;
  if (changesByItself(spot.plan))
    return (
      <p className="sentence">
        Show <WordButton text={POOL_WORDS[spot.pool]} onClick={() => change(nextPool(library, spot))} />, a new one{' '}
        {plan}.
      </p>
    );
  return (
    <p className="sentence">
      Show <WordButton text={nameOf(spot.wallpaper)} onClick={() => pick('day')} /> {plan}
      {spot.plan === 'dayAndNight' && (
        <>
          , then <WordButton text={nameOf(spot.night)} onClick={() => pick('night')} /> at night
        </>
      )}
      .
    </p>
  );
}
