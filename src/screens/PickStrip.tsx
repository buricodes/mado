import { useEffect, useRef } from 'react';
import { link } from '../mado/bridge';
import type { View } from '../mado/types';

export function PickStrip({
  view,
  chosen,
  pick,
  close,
}: {
  view: View;
  chosen: string | null;
  pick: (wallpaper: string) => void;
  close: () => void;
}) {
  const strip = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const current =
      strip.current?.querySelector<HTMLElement>('[aria-pressed=true]') ?? strip.current?.querySelector('button');
    current?.scrollIntoView({ inline: 'center', block: 'nearest' });
    current?.focus({ preventScroll: true });
  }, []);
  return (
    <div
      ref={strip}
      className="strip"
      role="group"
      aria-label="Choose a wallpaper"
      onKeyDown={(e) => {
        if (e.key === 'Escape') close();
      }}
    >
      {view.library.wallpapers.map((w) => (
        <button key={w.id} aria-pressed={w.id === chosen} onClick={() => pick(w.id)}>
          <img src={link(view, w.thumb)} alt="" loading="lazy" />
          <b>{w.name}</b>
        </button>
      ))}
    </div>
  );
}
