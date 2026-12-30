import { about } from '../mado/library';
import type { Wallpaper } from '../mado/types';
import { LikeButton, SetButton } from '../shared/buttons';
import type { Setter } from '../shared/setter';

const LAST_LETTER = 300;

export function Title({ wallpaper, setter, open }: { wallpaper: Wallpaper; setter: Setter; open: () => void }) {
  const delay = (n: number) => ({ animationDelay: `${Math.round(LAST_LETTER * (1 - Math.exp(-n / 8)))}ms` });
  return (
    <div className="title">
      <h1 key={wallpaper.id} aria-label={wallpaper.name} title={wallpaper.name}>
        {[...wallpaper.name].map((letter, n) => (
          <span key={n} aria-hidden="true" style={delay(n)}>
            {letter}
          </span>
        ))}
      </h1>
      <p>{about(wallpaper)}</p>
      <div className="row">
        <button className="soft" onClick={open}>
          Look closer
        </button>
        <SetButton wallpaper={wallpaper} setter={setter} />
        <LikeButton wallpaper={wallpaper} />
      </div>
    </div>
  );
}
