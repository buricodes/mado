import { useEffect, useLayoutEffect, useRef, useState } from 'react';
import type { Actions } from './App';
import { Icon } from './Icon';
import { about, link, type View, type Wallpaper } from './mado';
import { Moving } from './Moving';

const SHELF_STEP = 142;
const BIG_STEP = 0.714;
const STIFFNESS = 105;
const DAMPING = 18;
const FLICK = 0.22;
const ENOUGH_TO_LOOP = 4;
const ROOM = 22;

const spread = (d: number) => ROOM * Math.tanh(d * 1.6);

/** Moves covers aside for the large one. Between the last and the first it blends, so nothing jumps or overlaps. */
function makeRoom(place: number, pos: number, count: number) {
  const at = ((pos % count) + count) % count, past = at - (count - 1);
  return past <= 0 ? spread(place - at) : spread(place - count + 1) * (1 - past) + spread(place) * past;
}

/** Your wallpapers in a row you can drag, scroll or step through, with a smaller shelf below. */
export function Home({ view, current, isActive, choose, actions }: { view: View; current: Wallpaper; isActive: boolean; choose: (w: Wallpaper) => void; actions: Actions }) {
  const list = view.library.wallpapers;
  const target = Math.max(0, list.findIndex((w) => w.id === current.id));
  const [near, setNear] = useState(target);
  const [width, setWidth] = useState(innerWidth);
  const stage = useRef<HTMLDivElement>(null);
  const move = useRef({ pos: target, speed: 0, target, frame: 0, last: 0, drag: null as null | { x: number; from: number; step: number; moved: number; lastX: number; lastT: number; speed: number } });
  const loops = list.length >= ENOUGH_TO_LOOP;
  const fits = list.length * SHELF_STEP <= width + 2 * SHELF_STEP;

  const offset = (place: number, pos: number) => {
    const n = list.length;
    return loops ? ((((place - pos + n / 2) % n) + n) % n) - n / 2 : place - pos;
  };

  const paint = () => {
    const { pos } = move.current;
    stage.current?.querySelectorAll<HTMLElement>('[data-big]').forEach((el) => {
      const d = offset(Number(el.dataset.big), pos), far = Math.min(Math.abs(d), 1.4);
      el.style.transform = `perspective(1500px) translate3d(${d * BIG_STEP * width}px,0,${-far * 60}px) rotateY(${-Math.max(-1.4, Math.min(1.4, d)) * 9}deg)`;
      el.style.opacity = String(1 - far * 0.3);
      el.style.zIndex = String(10 - Math.round(far * 4));
    });
    stage.current?.querySelectorAll<HTMLElement>('[data-small]').forEach((el) => {
      const place = Number(el.dataset.small), d = offset(place, pos), close = Math.exp(-d * d * 1.3);
      // A short shelf stays centred; a long one travels.
      const x = fits ? (place - (list.length - 1) / 2) * SHELF_STEP + makeRoom(place, pos, list.length) : d * SHELF_STEP + spread(d);
      el.style.transform = `translate3d(${width / 2 - 84 + x}px,0,0)`;
      (el.firstElementChild as HTMLElement).style.transform = `scale(${0.76 + 0.24 * close})`;
    });
  };

  const run = () => {
    const m = move.current;
    if (m.frame) return;
    m.last = performance.now();
    const tick = (now: number) => {
      const dt = Math.min(0.05, (now - m.last) / 1000);
      m.last = now;
      if (!m.drag) {
        if (matchMedia('(prefers-reduced-motion: reduce)').matches) { m.pos = m.target; m.speed = 0; }
        for (let n = 0; n < 6; n += 1) { m.speed += (STIFFNESS * (m.target - m.pos) - DAMPING * m.speed) * (dt / 6); m.pos += m.speed * (dt / 6); }
      }
      const settled = !m.drag && Math.abs(m.target - m.pos) < 0.0006 && Math.abs(m.speed) < 0.01;
      if (settled) { m.pos = m.target; m.speed = 0; }
      const place = ((Math.round(m.pos) % list.length) + list.length) % list.length;
      setNear(place);
      paint();
      m.frame = settled || m.drag ? 0 : requestAnimationFrame(tick);
    };
    m.frame = requestAnimationFrame(tick);
  };

  useLayoutEffect(paint);
  useEffect(() => {
    const m = move.current, n = list.length;
    m.target = target;
    // Take the short way round when the row loops.
    if (loops) m.pos = target - offset(target, m.pos);
    if (n) run();
  }, [target, list.length, loops]);
  useEffect(() => {
    const resize = () => setWidth(innerWidth);
    addEventListener('resize', resize);
    return () => { removeEventListener('resize', resize); cancelAnimationFrame(move.current.frame); };
  }, []);

  const goTo = (place: number) => { const n = list.length; choose(list[loops ? ((place % n) + n) % n : Math.max(0, Math.min(n - 1, place))]); run(); };
  const step = (by: number) => goTo(loops ? target + by : (target + by + list.length) % list.length);
  const steps = useRef(step);
  steps.current = step;
  useEffect(() => {
    const el = stage.current!;
    let sum = 0, last = 0, stepped = 0;
    const wheel = (e: WheelEvent) => {
      e.preventDefault();
      if (e.timeStamp - last > 160) sum = 0;
      last = e.timeStamp;
      sum += Math.abs(e.deltaY) > Math.abs(e.deltaX) ? e.deltaY : e.deltaX;
      if (Math.abs(sum) < 40 || e.timeStamp - stepped < 260) return;
      steps.current(Math.sign(sum));
      sum = 0;
      stepped = e.timeStamp;
    };
    el.addEventListener('wheel', wheel, { passive: false });
    return () => el.removeEventListener('wheel', wheel);
  }, []);

  const grab = (unit: number) => (e: React.PointerEvent) => {
    if (e.button) return;
    e.currentTarget.setPointerCapture(e.pointerId);
    move.current.drag = { x: e.clientX, from: move.current.pos, step: unit, moved: 0, lastX: e.clientX, lastT: e.timeStamp, speed: 0 };
  };
  const drag = (e: React.PointerEvent) => {
    const m = move.current, d = m.drag;
    if (!d) return;
    d.moved = Math.max(d.moved, Math.abs(e.clientX - d.x));
    d.speed = 0.6 * ((e.clientX - d.lastX) / Math.max(1, e.timeStamp - d.lastT)) + 0.4 * d.speed;
    d.lastX = e.clientX;
    d.lastT = e.timeStamp;
    m.pos = d.from - (e.clientX - d.x) / d.step;
    run();
  };
  const drop = (e: React.PointerEvent) => {
    const m = move.current, d = m.drag;
    if (!d) return;
    m.drag = null;
    if (d.moved >= 6) {
      m.speed = Math.max(-9, Math.min(9, (-d.speed * 1000) / d.step));
      goTo(Math.round(m.pos + m.speed * FLICK));
      return;
    }
    const place = document.elementsFromPoint(e.clientX, e.clientY).map((el) => el.closest<HTMLElement>('[data-small],[data-big]')).find(Boolean);
    const clicked = Number(place?.dataset.small ?? place?.dataset.big ?? target);
    if (clicked === target && place?.dataset.big) actions.open(current); else goTo(clicked);
  };
  const keys = (e: React.KeyboardEvent) => {
    if (e.key === 'ArrowRight') step(1); else if (e.key === 'ArrowLeft') step(-1); else if (e.key === 'Enter') actions.open(current); else return;
    e.preventDefault();
  };

  const reach = Math.ceil(width / SHELF_STEP / 2) + 2;
  const within = (far: number) => list.map((w, place) => ({ w, place })).filter(({ place }) => Math.abs(offset(place, near)) <= far);

  return (
    <div ref={stage} className="fill">
      <div className="stage" tabIndex={0} role="group" aria-label="Your wallpapers. Use the left and right arrow keys." onKeyDown={keys} onPointerDown={grab(BIG_STEP * width)} onPointerMove={drag} onPointerUp={drop} onPointerCancel={drop}>
        {within(2).map(({ w, place }) => (
          <div key={w.id} className="slice" data-big={place}>
            <Moving view={view} wallpaper={w} isPlaying={isActive && w.id === current.id && near === target} />
          </div>
        ))}
      </div>
      <div className="title">
        <h1 key={current.id} aria-label={current.name}>{[...current.name].map((letter, n) => <span key={n} aria-hidden="true" style={{ animationDelay: `${Math.round(300 * (1 - Math.exp(-n / 8)))}ms` }}>{letter}</span>)}</h1>
        <p>{about(current)}</p>
        <div className="row">
          <button className="soft" onClick={() => actions.open(current)}>Look closer</button>
          <button className={'main' + (actions.isOn(current) ? ' on' : '')} onClick={() => actions.set(current)}>{actions.label(current)}</button>
          <button className="soft heart" aria-pressed={current.liked} onClick={() => actions.like(current)}><Icon name="heart" size={18} filled={current.liked} />{current.liked ? 'Liked' : 'Like'}</button>
        </div>
      </div>
      <button className="arrow left" aria-label="Previous wallpaper" onClick={() => step(-1)}><Icon name="back" size={22} /></button>
      <button className="arrow right" aria-label="Following wallpaper" onClick={() => step(1)}><Icon name="forward" size={22} /></button>
      <div className="shelf" onPointerDown={grab(SHELF_STEP)} onPointerMove={drag} onPointerUp={drop} onPointerCancel={drop}>
        {within(fits ? Infinity : reach).map(({ w, place }) => (
          <div key={w.id} className="book" data-small={place}><div className="cover"><img src={link(view, w.thumb)} alt="" draggable={false} /></div><span>{w.name}</span></div>
        ))}
      </div>
    </div>
  );
}
