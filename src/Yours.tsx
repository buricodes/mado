import { useState } from 'react';
import type { Actions } from './App';
import { about, link, shownOn, type View, type Wallpaper } from './mado';

const KINDS: [string, (w: Wallpaper) => boolean, string][] = [
  ['Everything', () => true, ''],
  ['My files', (w) => w.origin === 'own', 'Drop a video or picture here to add it.'],
  ['Saved', (w) => w.origin === 'saved', 'Save something from Explore and it appears here.'],
  ['Videos', (w) => w.kind === 'video', 'Drop a video here to add it.'],
  ['Liked', (w) => w.liked, 'Like a wallpaper and it appears here.'],
];
export const SHAPES = [1.6, 1.15, 1.85, 1.3, 1.7, 1.05, 1.5, 1.95, 1.2];

export function Yours({ view, actions, add }: { view: View; actions: Actions; add: () => void }) {
  const [kind, setKind] = useState(0);
  const [, isWanted, empty] = KINDS[kind];
  const list = view.library.wallpapers.filter(isWanted);
  const sub = (w: Wallpaper) => { const on = view.displays.filter((d) => shownOn(view, d.id)?.id === w.id); return on.length ? `On ${on.map((d) => d.name).join(', ')}` : about(w); };
  return (
    <div className="scroll">
      <div className="top"><h1>Yours</h1><button className="main" onClick={add}>Add your own</button><div className="row">{KINDS.map(([name], n) => <button key={name} className={'word' + (n === kind ? ' on' : '')} aria-pressed={n === kind} onClick={() => setKind(n)}>{name}</button>)}</div></div>
      {!list.length && <p className="empty">{empty}</p>}
      <div className="wall">
        {list.map((w, n) => (
          <button key={w.id} className="tile" style={{ '--shape': SHAPES[n % SHAPES.length], '--n': Math.min(n, 9) } as React.CSSProperties} onClick={() => actions.open(w)}>
            <img src={link(view, w.thumb)} alt="" loading="lazy" /><span><b>{w.name}</b><i>{sub(w)}</i></span>
          </button>
        ))}
      </div>
    </div>
  );
}
