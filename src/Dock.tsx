import { useState } from 'react';
import { Icon } from './Icon';
import { link, mado, shownOn, type View, type Wallpaper } from './mado';

const TALLEST = 50;
const WIDEST = 92;
const FLIGHT = 680;
const RESTING = { you: 'Paused', covered: 'Resting, covered by a window', battery: 'Resting to save battery' };

/** Every connected display: what it shows, and a tick for where the next wallpaper goes. */
export function Dock({ view, unticked, over, isDragging, where, toggle, next }: { view: View; unticked: string[]; over?: string; isDragging: boolean; where: string; toggle: (id: string) => void; next: () => void }) {
  const { playing } = view.library;
  return (
    <footer className={'dock' + (isDragging ? ' catching' : '')}>
      <button className="round" aria-label={playing ? 'Pause' : 'Play'} onClick={() => mado.play(!playing)}><Icon name={playing ? 'pause' : 'play'} size={18} /></button>
      <button className="round" aria-label="Next wallpaper" onClick={next}><Icon name="next" size={18} /></button>
      <Sound view={view} />
      <div className="about"><b>Your displays</b><span>{!playing ? 'Paused' : `Next one goes on ${where}`}</span></div>
      <div className="displays" role="group" aria-label="Choose which displays to change">
        {view.displays.map((d) => {
          const size = Math.min(TALLEST / d.h, WIDEST / d.w), w = shownOn(view, d.id), resting = view.resting[d.id];
          return (
            <button key={d.id} data-display={d.id} className={'display' + (over === d.id ? ' over' : '')} aria-pressed={!unticked.includes(d.id)} aria-label={`${d.name}, showing ${w?.name ?? 'nothing yet'}`} title={resting && RESTING[resting]} onClick={() => toggle(d.id)}>
              <span className="screen" style={{ width: d.w * size, height: d.h * size }}>{w && <img key={w.id} src={link(view, w.thumb)} alt="" />}<i className="tick"><Icon name="tick" size={12} /></i></span>
              <span className="words"><b>{d.name}</b><span>{w?.name ?? 'Nothing yet'}</span></span>
            </button>
          );
        })}
      </div>
    </footer>
  );
}

/** Turns the sound on or off, and up or down. Dragging to the bottom turns it off. */
function Sound({ view }: { view: View }) {
  const { sound, volume } = view.library.settings;
  const [moving, setMoving] = useState<number>();
  const level = moving ?? (sound ? volume : 0);
  const move = (to: number) => { setMoving(to); mado.setSound(to > 0, to || volume, false); };
  const settle = async () => {
    if (moving === undefined) return;
    await mado.setSound(moving > 0, moving || volume, true);
    setMoving(undefined);
  };
  return (
    <div className="sound">
      <button className="round" aria-label="Sound" aria-pressed={level > 0} title={level > 0 ? 'Turn the sound off' : 'Turn the sound on'} onClick={() => mado.setSound(!sound, volume, true)}><Icon name={level > 0 ? 'sound' : 'quiet'} size={20} /></button>
      <input type="range" aria-label="Volume" min={0} max={1} step={0.01} value={level} aria-valuetext={`${Math.round(level * 100)}%`} style={{ '--level': `${level * 100}%` } as React.CSSProperties}
        onChange={(e) => move(Number(e.target.value))} onPointerUp={settle} onPointerCancel={settle} onKeyUp={settle} onBlur={settle} />
    </div>
  );
}

/** The wallpaper flies into the displays it was set on. */
export async function fly(view: View, wallpaper: Wallpaper, displays: string[]) {
  if (matchMedia('(prefers-reduced-motion: reduce)').matches) return;
  await Promise.all(displays.map((id, n) => {
    const screen = document.querySelector(`[data-display="${CSS.escape(id)}"] .screen`)?.getBoundingClientRect();
    if (!screen) return;
    const across = document.createElement('div'), picture = document.createElement('div');
    across.className = 'flight';
    picture.style.cssText = `width:${screen.width}px;height:${screen.height}px;background:url("${link(view, wallpaper.thumb)}") center/cover`;
    across.append(picture);
    document.body.append(across);
    const timing = { duration: FLIGHT, delay: n * 90, fill: 'both' as const };
    across.animate([{ transform: `translateX(${innerWidth / 2 - screen.width / 2}px)` }, { transform: `translateX(${screen.x}px)` }], { ...timing, easing: 'cubic-bezier(.3,0,.2,1)' });
    const down = picture.animate([{ transform: `translateY(${innerHeight * 0.36}px) scale(${300 / screen.height})`, opacity: 0 }, { opacity: 1, offset: 0.16 }, { transform: `translateY(${screen.y}px) scale(1)`, opacity: 1 }], { ...timing, easing: 'cubic-bezier(.6,0,.3,1)' });
    return down.finished.then(() => setTimeout(() => across.remove(), 120));
  }));
}
