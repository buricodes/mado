import { useState } from 'react';
import { link } from '../mado/bridge';
import { about, shownOn } from '../mado/library';
import type { View, Wallpaper } from '../mado/types';
import { Picture } from '../shared/Picture';
import { tileStyle } from '../shared/shapes';
import '../shared/wall.css';
import './yours.css';

const KINDS: [string, (w: Wallpaper) => boolean, string][] = [
  ['Everything', () => true, ''],
  ['My files', (w) => w.origin === 'own', 'Drop a video or picture here to add it.'],
  ['Saved', (w) => w.origin === 'saved', 'Save something from Explore and it appears here.'],
  ['Videos', (w) => w.kind === 'video', 'Drop a video here to add it.'],
  ['Liked', (w) => w.liked, 'Like a wallpaper and it appears here.'],
];

export function Yours({ view, open, add }: { view: View; open: (w: Wallpaper) => void; add: () => void }) {
  const [kind, setKind] = useState(0);
  const [, isWanted, empty] = KINDS[kind];
  const list = view.library.wallpapers.filter(isWanted);
  const sub = (w: Wallpaper) => {
    const on = view.displays.filter((d) => shownOn(view, d.id)?.id === w.id);
    return on.length ? `On ${on.map((d) => d.name).join(', ')}` : about(w);
  };
  return (
    <div className="scroll">
      <div className="top">
        <h1>Yours</h1>
        <button className="main" onClick={add}>
          Add your own
        </button>
        <div className="row">
          {KINDS.map(([name], n) => (
            <button
              key={name}
              className={`word${n === kind ? ' on' : ''}`}
              aria-pressed={n === kind}
              onClick={() => setKind(n)}
            >
              {name}
            </button>
          ))}
        </div>
      </div>
      {!list.length && <p className="empty">{empty}</p>}
      <div className="wall">
        {list.map((w, n) => (
          <button key={w.id} className="tile" style={tileStyle(n)} onClick={() => open(w)}>
            <Picture src={link(view, w.thumb)} />
            <span>
              <b>{w.name}</b>
              <i>{sub(w)}</i>
            </span>
          </button>
        ))}
      </div>
    </div>
  );
}
