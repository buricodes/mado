import { type RefObject, useEffect, useRef } from 'react';

const PAUSE = 160;
const ENOUGH = 40;
const REST = 260;

export function useWheel(area: RefObject<HTMLElement | null>, step: (by: number) => void) {
  const latest = useRef(step);
  latest.current = step;
  useEffect(() => {
    const el = area.current!;
    let sum = 0;
    let last = 0;
    let stepped = 0;
    const wheel = (e: WheelEvent) => {
      e.preventDefault();
      if (e.timeStamp - last > PAUSE) sum = 0;
      last = e.timeStamp;
      sum += Math.abs(e.deltaY) > Math.abs(e.deltaX) ? e.deltaY : e.deltaX;
      if (Math.abs(sum) < ENOUGH || e.timeStamp - stepped < REST) return;
      latest.current(Math.sign(sum));
      sum = 0;
      stepped = e.timeStamp;
    };
    el.addEventListener('wheel', wheel, { passive: false });
    return () => el.removeEventListener('wheel', wheel);
  }, [area]);
}
