import { useEffect, useRef, useState } from 'react';
import { link } from '../mado/bridge';
import type { View, Wallpaper } from '../mado/types';
import { Weather } from './Weather';
import './moving.css';

const PAGE_SETTLES = 400;

export function Moving({
  view,
  wallpaper,
  isPlaying,
  isReady = isPlaying,
}: {
  view: View;
  wallpaper: Wallpaper;
  isPlaying: boolean;
  isReady?: boolean;
}) {
  const isWindowOpen = useVisible();
  const isVisible = isWindowOpen && isPlaying;
  const hasVideo = wallpaper.kind === 'video' && isWindowOpen && isReady;
  const video = useRef<HTMLVideoElement>(null);
  useEffect(() => {
    if (!hasVideo) return;
    const timer = setTimeout(() => {
      if (isPlaying) video.current?.play().catch(console.error);
      else video.current?.pause();
    }, PAGE_SETTLES);
    return () => clearTimeout(timer);
  }, [hasVideo, isPlaying]);
  const { start, end } = wallpaper;
  const loop = () => {
    const v = video.current;
    if (v && end > start && (v.currentTime >= end - 0.04 || v.currentTime < start - 0.3)) v.currentTime = start;
  };
  return (
    <>
      <img
        className={`cover-all${wallpaper.movement === 'drift' && isVisible ? ' drift' : ''}`}
        src={link(view, wallpaper.still)}
        alt=""
        draggable={false}
      />
      {hasVideo && (
        <video
          ref={video}
          className="cover-all"
          src={link(view, wallpaper.file)}
          loop
          muted
          playsInline
          onLoadedMetadata={(e) => {
            e.currentTarget.currentTime = start;
          }}
          onTimeUpdate={loop}
        />
      )}
      {wallpaper.kind === 'picture' && isVisible && <Weather movement={wallpaper.movement} />}
    </>
  );
}

function useVisible() {
  const [isVisible, setVisible] = useState(!document.hidden);
  useEffect(() => {
    const look = () => setVisible(!document.hidden);
    document.addEventListener('visibilitychange', look);
    return () => document.removeEventListener('visibilitychange', look);
  }, []);
  return isVisible;
}
