import { type RefObject, useRef } from 'react';

const FLICK = 0.22;
const FASTEST = 9;
const ENOUGH_TO_DRAG = 6;

type Motion = { pos: number; speed: number; isHeld: boolean };
type Drag = { x: number; from: number; step: number; moved: number; lastX: number; lastT: number; speed: number };

export function useDrag(motion: RefObject<Motion>, run: () => void, goTo: (place: number) => void, click: Click) {
  const held = useRef<Drag>(null);

  const grab = (step: number) => (e: React.PointerEvent) => {
    if (e.button) return;
    e.currentTarget.setPointerCapture(e.pointerId);
    const from = motion.current.pos;
    held.current = { x: e.clientX, from, step, moved: 0, lastX: e.clientX, lastT: e.timeStamp, speed: 0 };
    motion.current.isHeld = true;
  };
  const drag = (e: React.PointerEvent) => {
    const d = held.current;
    if (!d) return;
    d.moved = Math.max(d.moved, Math.abs(e.clientX - d.x));
    d.speed = 0.6 * ((e.clientX - d.lastX) / Math.max(1, e.timeStamp - d.lastT)) + 0.4 * d.speed;
    d.lastX = e.clientX;
    d.lastT = e.timeStamp;
    motion.current.pos = d.from - (e.clientX - d.x) / d.step;
    run();
  };
  const drop = (e: React.PointerEvent) => {
    const d = held.current;
    if (!d) return;
    held.current = null;
    motion.current.isHeld = false;
    if (d.moved < ENOUGH_TO_DRAG) {
      click(e.clientX, e.clientY);
      return;
    }
    motion.current.speed = Math.max(-FASTEST, Math.min(FASTEST, (-d.speed * 1000) / d.step));
    goTo(Math.round(motion.current.pos + motion.current.speed * FLICK));
  };
  return (step: number) => ({
    onPointerDown: grab(step),
    onPointerMove: drag,
    onPointerUp: drop,
    onPointerCancel: drop,
  });
}

type Click = (x: number, y: number) => void;
