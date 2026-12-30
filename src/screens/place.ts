import type { Place } from '../mado/types';

export type Size = { w: number; h: number };
export type Box = Size & { x: number; y: number };

export const MIDDLE: Place = { x: 0.5, y: 0.5, zoom: 1 };
export const MOST_ZOOM = 2.5;

const between = (value: number) => Math.min(1, Math.max(0, value));

export function fitInside(screen: Size, space: Size): Size {
  const scale = Math.min(space.w / screen.w, space.h / screen.h);
  return { w: screen.w * scale, h: screen.h * scale };
}

export function frameOf(place: Place, picture: Size, screen: Size): Box {
  const scale = Math.max(screen.w / picture.w, screen.h / picture.h) * place.zoom;
  const w = picture.w * scale;
  const h = picture.h * scale;
  return { x: (screen.w - w) * place.x, y: (screen.h - h) * place.y, w, h };
}

export function movedBy(from: Place, dx: number, dy: number, picture: Size, screen: Size): Place {
  const frame = frameOf(from, picture, screen);
  const along = (start: number, by: number, room: number) => (room < -1 ? between(start + by / room) : start);
  return { ...from, x: along(from.x, dx, screen.w - frame.w), y: along(from.y, dy, screen.h - frame.h) };
}
