import type { Actions } from './App';
import { Icon } from './Icon';
import { about, type View, type Wallpaper } from './mado';
import { Moving } from './Moving';

export function Detail({ view, wallpaper, actions, edit, remove }: { view: View; wallpaper: Wallpaper; actions: Actions; edit: () => void; remove: () => void }) {
  return (
    <section className="page over-all" aria-label={wallpaper.name}>
      <Moving view={view} wallpaper={wallpaper} isPlaying />
      <div className="shade" />
      <div className="foot">
        <h1>{wallpaper.name}</h1>
        <p>{about(wallpaper)}</p>
        <div className="row">
          <button className="soft heart" aria-pressed={wallpaper.liked} onClick={() => actions.like(wallpaper)}><Icon name="heart" size={18} filled={wallpaper.liked} />{wallpaper.liked ? 'Liked' : 'Like'}</button>
          <button className={'main' + (actions.isOn(wallpaper) ? ' on' : '')} onClick={() => actions.set(wallpaper)}>{actions.label(wallpaper)}</button>
          <button className="soft" onClick={edit}>Edit</button>
          <button className="soft" onClick={remove}>Remove</button>
        </div>
      </div>
    </section>
  );
}
