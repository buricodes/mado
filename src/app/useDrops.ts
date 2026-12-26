import { getCurrentWebview } from '@tauri-apps/api/webview';
import { useEffect, useRef, useState } from 'react';

type Point = { x: number; y: number };

const displayUnder = ({ x, y }: Point) =>
  document.elementFromPoint(x / devicePixelRatio, y / devicePixelRatio)?.closest<HTMLElement>('[data-display]')?.dataset
    .display;

export function useDrops(bringIn: (paths: string[], display?: string) => void) {
  const [isDragging, setDragging] = useState(false);
  const [under, setUnder] = useState<string>();
  const latest = useRef(bringIn);
  latest.current = bringIn;
  useEffect(() => {
    const stop = getCurrentWebview().onDragDropEvent(({ payload }) => {
      const isOver = payload.type === 'enter' || payload.type === 'over';
      setDragging(isOver);
      setUnder(isOver ? displayUnder(payload.position) : undefined);
      if (payload.type === 'drop') latest.current(payload.paths, displayUnder(payload.position));
    });
    return () => {
      stop.then((off) => off());
    };
  }, []);
  return { isDragging, under };
}
