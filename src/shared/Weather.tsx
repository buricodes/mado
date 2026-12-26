import { useEffect, useRef } from 'react';
import type { Movement } from '../mado/types';

type Bit = { x: number; y: number; z: number; turn: number };
type Scene = { pen: CanvasRenderingContext2D; w: number; h: number; time: number; dt: number };
type Draw = (bit: Bit, scene: Scene) => void;

const MIST_SIZE = 330;

function dot({ pen }: Scene, x: number, y: number, radius: number, alpha: number) {
  pen.fillStyle = `rgba(255,255,255,${alpha})`;
  pen.beginPath();
  pen.arc(x, y, radius, 0, 7);
  pen.fill();
}

const snow: Draw = (bit, scene) => {
  bit.y = bit.y > 1.02 ? -0.02 : bit.y + scene.dt * 0.075 * bit.z;
  bit.x += Math.sin(scene.time * 0.7 + bit.turn) * scene.dt * 0.012;
  dot(scene, bit.x * scene.w, bit.y * scene.h, bit.z * 3, 0.35 + bit.z * 0.5);
};

const stars: Draw = (bit, scene) => {
  const glow = 0.5 + 0.5 * Math.sin(scene.time * (0.8 + bit.z) + bit.turn);
  dot(scene, bit.x * scene.w, bit.y * scene.h * 0.45, bit.z * 1.6, glow * 0.9);
};

const rain: Draw = (bit, { pen, w, h, dt }) => {
  bit.y += dt * (1 + bit.z * 0.7);
  if (bit.y > 1.05) {
    bit.y = -0.05;
    bit.x = Math.random();
  }
  pen.strokeStyle = `rgba(215,228,245,${bit.z * 0.32})`;
  pen.beginPath();
  pen.moveTo(bit.x * w, bit.y * h);
  pen.lineTo(bit.x * w - 3, bit.y * h + 22 * bit.z);
  pen.stroke();
};

const mist: Draw = (bit, { pen, w, h, dt }) => {
  bit.x = bit.x > 1.4 ? -0.4 : bit.x + dt * 0.014 * bit.z;
  const x = bit.x * w;
  const y = h * (0.45 + bit.y * 0.35);
  const glow = pen.createRadialGradient(x, y, 0, x, y, MIST_SIZE);
  glow.addColorStop(0, 'rgba(255,255,255,.17)');
  glow.addColorStop(1, 'rgba(255,255,255,0)');
  pen.fillStyle = glow;
  pen.fillRect(0, 0, w, h);
};

const WEATHER: Partial<Record<Movement, { count: number; draw: Draw }>> = {
  snow: { count: 120, draw: snow },
  rain: { count: 130, draw: rain },
  mist: { count: 5, draw: mist },
  stars: { count: 90, draw: stars },
};

const newBit = (): Bit => ({
  x: Math.random(),
  y: Math.random(),
  z: 0.3 + Math.random() * 0.7,
  turn: Math.random() * 6.3,
});

function play(canvas: HTMLCanvasElement, count: number, draw: Draw) {
  canvas.width = canvas.clientWidth;
  canvas.height = canvas.clientHeight;
  const scene: Scene = { pen: canvas.getContext('2d')!, w: canvas.width, h: canvas.height, time: 0, dt: 0 };
  const bits = Array.from({ length: count }, newBit);
  let last = performance.now();
  let frame = 0;
  const tick = (now: number) => {
    scene.dt = Math.min(0.05, (now - last) / 1000);
    scene.time += scene.dt;
    last = now;
    scene.pen.clearRect(0, 0, scene.w, scene.h);
    for (const bit of bits) draw(bit, scene);
    frame = requestAnimationFrame(tick);
  };
  frame = requestAnimationFrame(tick);
  return () => cancelAnimationFrame(frame);
}

export function Weather({ movement }: { movement: Movement }) {
  const canvas = useRef<HTMLCanvasElement>(null);
  useEffect(() => {
    const weather = WEATHER[movement];
    if (!weather || matchMedia('(prefers-reduced-motion: reduce)').matches) return;
    return play(canvas.current!, weather.count, weather.draw);
  }, [movement]);
  return <canvas ref={canvas} className="cover-all" />;
}
