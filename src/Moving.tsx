import { useEffect, useRef, useState } from 'react';
import { link, type Movement, type View, type Wallpaper } from './mado';

/** A wallpaper as it will look: its still at once, then the video or the movement on top while playing. */
export function Moving({ view, wallpaper, isPlaying }: { view: View; wallpaper: Wallpaper; isPlaying: boolean }) {
  const isVisible = useVisible() && isPlaying;
  const video = useRef<HTMLVideoElement>(null);
  const { start, end } = wallpaper;
  const loop = () => { const v = video.current; if (v && end > start && (v.currentTime >= end - 0.04 || v.currentTime < start - 0.3)) v.currentTime = start; };
  return (
    <>
      <img className={'cover-all' + (wallpaper.movement === 'drift' && isVisible ? ' drift' : '')} src={link(view, wallpaper.still)} alt="" draggable={false} />
      {wallpaper.kind === 'video' && isVisible && <video ref={video} className="cover-all" src={link(view, wallpaper.file)} autoPlay loop muted playsInline onLoadedMetadata={(e) => { e.currentTarget.currentTime = start; }} onTimeUpdate={loop} />}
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

const BITS: Record<Movement, number> = { still: 0, drift: 0, snow: 120, rain: 130, mist: 5, stars: 90 };

function Weather({ movement }: { movement: Movement }) {
  const canvas = useRef<HTMLCanvasElement>(null);
  useEffect(() => {
    const el = canvas.current!, c = el.getContext('2d')!, w = (el.width = el.clientWidth), h = (el.height = el.clientHeight);
    if (!BITS[movement] || matchMedia('(prefers-reduced-motion: reduce)').matches) return;
    const bits = Array.from({ length: BITS[movement] }, () => ({ x: Math.random(), y: Math.random(), z: 0.3 + Math.random() * 0.7, turn: Math.random() * 6.3 }));
    let frame = 0, last = performance.now(), time = 0;
    const circle = (x: number, y: number, r: number, alpha: number) => { c.fillStyle = `rgba(255,255,255,${alpha})`; c.beginPath(); c.arc(x, y, r, 0, 7); c.fill(); };
    const draw = (now: number) => {
      const dt = Math.min(0.05, (now - last) / 1000);
      last = now;
      time += dt;
      c.clearRect(0, 0, w, h);
      for (const b of bits) {
        if (movement === 'snow') {
          b.y = b.y > 1.02 ? -0.02 : b.y + dt * 0.075 * b.z;
          b.x += Math.sin(time * 0.7 + b.turn) * dt * 0.012;
          circle(b.x * w, b.y * h, b.z * 3, 0.35 + b.z * 0.5);
        } else if (movement === 'stars') {
          circle(b.x * w, b.y * h * 0.45, b.z * 1.6, (0.5 + 0.5 * Math.sin(time * (0.8 + b.z) + b.turn)) * 0.9);
        } else if (movement === 'rain') {
          b.y += dt * (1 + b.z * 0.7);
          if (b.y > 1.05) { b.y = -0.05; b.x = Math.random(); }
          c.strokeStyle = `rgba(215,228,245,${b.z * 0.32})`;
          c.beginPath(); c.moveTo(b.x * w, b.y * h); c.lineTo(b.x * w - 3, b.y * h + 22 * b.z); c.stroke();
        } else {
          b.x = b.x > 1.4 ? -0.4 : b.x + dt * 0.014 * b.z;
          const x = b.x * w, y = h * (0.45 + b.y * 0.35), glow = c.createRadialGradient(x, y, 0, x, y, 330);
          glow.addColorStop(0, 'rgba(255,255,255,.17)'); glow.addColorStop(1, 'rgba(255,255,255,0)');
          c.fillStyle = glow; c.fillRect(0, 0, w, h);
        }
      }
      frame = requestAnimationFrame(draw);
    };
    frame = requestAnimationFrame(draw);
    return () => cancelAnimationFrame(frame);
  }, [movement]);
  return <canvas ref={canvas} className="cover-all" />;
}
