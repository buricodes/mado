import { useEffect, useRef, useState } from 'react';
import { link } from '../mado/bridge';
import type { Display, Place, View, Wallpaper } from '../mado/types';
import { timeText, useNow } from '../shared/Clock';
import { type Box, fitInside, frameOf, movedBy, type Size } from './place';

const NUDGE = 24;
const KEYS: Record<string, [number, number]> = {
  ArrowLeft: [-NUDGE, 0],
  ArrowRight: [NUDGE, 0],
  ArrowUp: [0, -NUDGE],
  ArrowDown: [0, NUDGE],
};

const boxStyle = ({ x, y, w, h }: Box) => ({ left: x, top: y, width: w, height: h });

function useSize() {
  const area = useRef<HTMLDivElement>(null);
  const [size, setSize] = useState<Size>();
  useEffect(() => {
    const watcher = new ResizeObserver(([entry]) => {
      setSize({ w: entry.contentRect.width, h: entry.contentRect.height });
    });
    watcher.observe(area.current!);
    return () => watcher.disconnect();
  }, []);
  return { area, size };
}

export function PictureFrame({
  view,
  display,
  wallpaper,
  place,
  isLockScreen,
  move,
}: {
  view: View;
  display: Display;
  wallpaper: Wallpaper;
  place: Place;
  isLockScreen: boolean;
  move: (place: Place, isFinal: boolean) => void;
}) {
  const now = useNow();
  const { area, size } = useSize();
  const [picture, setPicture] = useState<Size>();
  const [held, setHeld] = useState<{ x: number; y: number; from: Place }>();
  const src = link(view, wallpaper.still);
  const screen = size && fitInside(display, size);
  const image = picture ?? display;

  const placeAt = (e: React.PointerEvent) =>
    held && screen && movedBy(held.from, e.clientX - held.x, e.clientY - held.y, image, screen);
  const drag = (e: React.PointerEvent) => {
    const next = placeAt(e);
    if (next) move(next, false);
  };
  const drop = (e: React.PointerEvent) => {
    const next = placeAt(e);
    if (next) move(next, true);
    setHeld(undefined);
  };
  const nudge = (e: React.KeyboardEvent) => {
    const by = KEYS[e.key];
    if (!by || !screen) return;
    e.preventDefault();
    move(movedBy(place, by[0], by[1], image, screen), true);
  };

  const left = size && screen ? (size.w - screen.w) / 2 : 0;
  const top = size && screen ? (size.h - screen.h) / 2 : 0;
  const inside = screen && frameOf(place, image, screen);
  return (
    <div ref={area} className={`frame-area${held ? ' held' : ''}`}>
      {screen && inside && (
        <>
          <img
            className="ghost"
            src={src}
            alt=""
            draggable={false}
            style={boxStyle({ ...inside, x: inside.x + left, y: inside.y + top })}
          />
          <div
            className="frame"
            style={boxStyle({ x: left, y: top, ...screen })}
            tabIndex={0}
            role="group"
            aria-label="The part you see. Drag it, or use the arrow keys."
            onKeyDown={nudge}
            onPointerDown={(e) => {
              if (e.button) return;
              e.currentTarget.setPointerCapture(e.pointerId);
              setHeld({ x: e.clientX, y: e.clientY, from: place });
            }}
            onPointerMove={drag}
            onPointerUp={drop}
            onPointerCancel={drop}
          >
            <img
              src={src}
              alt=""
              draggable={false}
              style={boxStyle(inside)}
              onLoad={({ currentTarget: { naturalWidth: w, naturalHeight: h } }) => setPicture({ w, h })}
            />
            <time className={isLockScreen ? 'on' : ''} style={{ fontSize: Math.min(screen.w * 0.3, screen.h * 0.24) }}>
              {timeText(now)}
            </time>
          </div>
        </>
      )}
    </div>
  );
}
