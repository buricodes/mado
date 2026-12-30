export const SHELF_STEP = 142;
export const BIG_STEP = 0.714;
const ROOM = 22;
const HALF_COVER = 84;
const ENOUGH_TO_LOOP = 4;

export const wrap = (place: number, count: number) => ((place % count) + count) % count;

const spread = (distance: number) => ROOM * Math.tanh(distance * 1.6);

function makeRoom(place: number, pos: number, count: number) {
  const at = wrap(pos, count);
  const past = at - (count - 1);
  return past <= 0 ? spread(place - at) : spread(place - count + 1) * (1 - past) + spread(place) * past;
}

export type Shelf = { count: number; width: number; loops: boolean; fits: boolean };

export const shelfOf = (count: number, width: number): Shelf => ({
  count,
  width,
  loops: count >= ENOUGH_TO_LOOP,
  fits: count * SHELF_STEP <= width + 2 * SHELF_STEP,
});

export function distance({ count, loops }: Shelf, place: number, pos: number) {
  return loops ? wrap(place - pos + count / 2, count) - count / 2 : place - pos;
}

export function paintBig(el: HTMLElement, away: number, width: number) {
  const far = Math.min(Math.abs(away), 1.4);
  const turn = -Math.max(-1.4, Math.min(1.4, away)) * 9;
  el.style.transform = `perspective(1500px) translate3d(${away * BIG_STEP * width}px,0,${-far * 60}px) rotateY(${turn}deg)`;
  el.style.opacity = String(1 - far * 0.3);
  el.style.zIndex = String(10 - Math.round(far * 4));
}

export function paintSmall(el: HTMLElement, shelf: Shelf, place: number, pos: number) {
  const away = distance(shelf, place, pos);
  const x = shelf.fits
    ? (place - (shelf.count - 1) / 2) * SHELF_STEP + makeRoom(place, pos, shelf.count)
    : away * SHELF_STEP + spread(away);
  el.style.transform = `translate3d(${shelf.width / 2 - HALF_COVER + x}px,0,0)`;
  (el.firstElementChild as HTMLElement).style.transform = `scale(${0.76 + 0.24 * Math.exp(-away * away * 1.3)})`;
}
