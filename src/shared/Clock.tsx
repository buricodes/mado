import { useEffect, useState } from 'react';
import './clock.css';

const LOOK_AGAIN = 10_000;
const DAY = new Intl.DateTimeFormat('en-GB', { weekday: 'long', day: 'numeric', month: 'long' });
const TIME = new Intl.DateTimeFormat('en-GB', { hour: 'numeric', minute: '2-digit' });

export function useNow() {
  const [now, setNow] = useState(() => new Date());
  useEffect(() => {
    const timer = setInterval(() => setNow(new Date()), LOOK_AGAIN);
    return () => clearInterval(timer);
  }, []);
  return now;
}

export const timeText = (now: Date) => TIME.format(now);

export function Clock({ isOn }: { isOn: boolean }) {
  const now = useNow();
  return (
    <div className={`clock${isOn ? ' on' : ''}`} aria-hidden="true">
      <b>{DAY.format(now)}</b>
      <span>{timeText(now)}</span>
    </div>
  );
}
