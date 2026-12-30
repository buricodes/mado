import { useEffect, useRef, useState } from 'react';
import { link, mado } from '../mado/bridge';
import { hasOwnLockScreen, shownOn, spotOf } from '../mado/library';
import type { Display, Place, Side, View } from '../mado/types';
import { PickStrip } from './PickStrip';
import { PictureFrame } from './PictureFrame';
import { MIDDLE, MOST_ZOOM } from './place';
import { type Picking, ScreenSentence } from './ScreenSentence';
import './screen.css';

export function ScreenPage({
  view,
  display,
  side,
  lockScreenChanged,
  close,
}: {
  view: View;
  display: Display;
  side: Side;
  lockScreenChanged: () => void;
  close: () => void;
}) {
  const { library } = view;
  const [picking, setPicking] = useState<Picking>();
  const [moving, setMoving] = useState<Place>();
  const isHeld = useRef(false);
  const isLockScreen = side === 'lock';
  const isFollowing = isLockScreen && !hasOwnLockScreen(library, display.id);
  const spot = spotOf(library, display.id, side);
  const wallpaper = shownOn(view, display.id, side);

  useEffect(() => {
    if (!isHeld.current) setMoving(undefined);
  }, [library]);
  useEffect(() => setPicking(undefined), [side, display.id]);

  if (!wallpaper) return null;
  const place = moving ?? spot.places[wallpaper.id] ?? MIDDLE;
  const change = async (next: typeof spot, isFinal = true) => {
    await mado.adjust(display.id, side, next, isFinal);
    if (isFinal && isLockScreen) lockScreenChanged();
  };
  const move = (next: Place, isFinal: boolean) => {
    isHeld.current = !isFinal;
    setMoving(next);
    change({ ...spot, places: { ...spot.places, [wallpaper.id]: next } }, isFinal);
  };
  const pick = (id: string) => {
    setPicking(undefined);
    change(picking === 'night' ? { ...spot, night: id } : { ...spot, wallpaper: id });
  };
  const copyToAll = () =>
    Promise.all(
      view.displays
        .filter((d) => d.id !== display.id)
        .map((d) => mado.adjust(d.id, 'desktop', { ...spot, places: spotOf(library, d.id, 'desktop').places })),
    );
  const giveItsOwn = async () => {
    await change(spot);
    setPicking('day');
  };

  return (
    <section className="page over-all one-screen" aria-label={display.name}>
      <img className="cover-all backdrop" src={link(view, wallpaper.thumb)} alt="" />
      <h2>
        {display.name}, {isLockScreen ? 'Lock Screen' : 'desktop'}
      </h2>
      <PictureFrame
        key={wallpaper.id}
        view={view}
        display={display}
        wallpaper={wallpaper}
        place={place}
        isLockScreen={isLockScreen}
        move={move}
      />
      <label className="zoom">
        <span>Drag the picture to move it</span>
        <span>Zoom</span>
        <input
          className="slider"
          type="range"
          min={1}
          max={MOST_ZOOM}
          step={0.01}
          value={place.zoom}
          style={{ '--level': `${((place.zoom - 1) / (MOST_ZOOM - 1)) * 100}%` } as React.CSSProperties}
          onChange={(e) => move({ ...place, zoom: Number(e.target.value) }, false)}
          onPointerUp={() => move(place, true)}
          onKeyUp={() => move(place, true)}
        />
      </label>
      <ScreenSentence library={library} spot={spot} isFollowing={isFollowing} change={change} pick={setPicking} />
      <div className="row last">
        {picking ? (
          <PickStrip
            view={view}
            chosen={picking === 'night' ? spot.night : spot.wallpaper}
            pick={pick}
            close={() => setPicking(undefined)}
          />
        ) : (
          <>
            {isLockScreen && (
              <button className="soft" onClick={isFollowing ? giveItsOwn : () => mado.follow(display.id)}>
                {isFollowing ? 'Give it its own' : 'Use the same as the desktop'}
              </button>
            )}
            {!isLockScreen && view.displays.length > 1 && (
              <button className="soft" onClick={copyToAll}>
                Use on every display
              </button>
            )}
            <button className="main" onClick={close}>
              Done
            </button>
          </>
        )}
      </div>
    </section>
  );
}
