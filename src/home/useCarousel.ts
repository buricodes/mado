import { useEffect, useLayoutEffect, useRef, useState } from 'react';
import { distance, paintBig, paintSmall, shelfOf, wrap } from './spacing';

const STIFFNESS = 105;
const DAMPING = 18;
const STEPS_PER_FRAME = 6;

export function useCarousel(count: number, target: number) {
  const [near, setNear] = useState(target);
  const [width, setWidth] = useState(innerWidth);
  const stage = useRef<HTMLDivElement>(null);
  const motion = useRef({ pos: target, speed: 0, target, frame: 0, last: 0, isHeld: false });
  const shelf = shelfOf(count, width);

  const paint = () => {
    const { pos } = motion.current;
    stage.current?.querySelectorAll<HTMLElement>('[data-big]').forEach((el) => {
      paintBig(el, distance(shelf, Number(el.dataset.big), pos), width);
    });
    stage.current?.querySelectorAll<HTMLElement>('[data-small]').forEach((el) => {
      paintSmall(el, shelf, Number(el.dataset.small), pos);
    });
  };
  const latestPaint = useRef(paint);
  latestPaint.current = paint;

  const run = () => {
    const m = motion.current;
    if (m.frame) return;
    m.last = performance.now();
    const isCalm = matchMedia('(prefers-reduced-motion: reduce)').matches;
    const spring = (seconds: number) => {
      for (let n = 0; n < STEPS_PER_FRAME; n += 1) {
        m.speed += (STIFFNESS * (m.target - m.pos) - DAMPING * m.speed) * (seconds / STEPS_PER_FRAME);
        m.pos += m.speed * (seconds / STEPS_PER_FRAME);
      }
    };
    const tick = (now: number) => {
      if (!m.isHeld && !isCalm) spring(Math.min(0.05, (now - m.last) / 1000));
      m.last = now;
      const isClose = Math.abs(m.target - m.pos) < 0.0006 && Math.abs(m.speed) < 0.01;
      const hasSettled = !m.isHeld && (isCalm || isClose);
      if (hasSettled) {
        m.pos = m.target;
        m.speed = 0;
      }
      setNear(wrap(Math.round(m.pos), count));
      latestPaint.current();
      m.frame = hasSettled || m.isHeld ? 0 : requestAnimationFrame(tick);
    };
    m.frame = requestAnimationFrame(tick);
  };

  useLayoutEffect(paint);
  useEffect(() => {
    const m = motion.current;
    m.target = target;
    if (shelf.loops) m.pos = target - distance(shelf, target, m.pos);
    if (count) run();
  }, [target, count, shelf.loops]);
  useEffect(() => {
    const resize = () => setWidth(innerWidth);
    addEventListener('resize', resize);
    return () => {
      removeEventListener('resize', resize);
      cancelAnimationFrame(motion.current.frame);
    };
  }, []);

  return { stage, motion, shelf, near, run };
}
