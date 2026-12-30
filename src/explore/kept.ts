import type { Found } from '../mado/types';

const SHELF = 'found';
const KEEP_FOR = 7 * 24 * 60 * 60 * 1000;
const MOST_KEPT = 24;

type Kept = Record<string, { at: number; list: Found[] }>;

export const isFresh = (at: number, now: number) => now - at < KEEP_FOR;

export function newest(kept: Kept, now: number): Kept {
  const fresh = Object.entries(kept).filter(([, { at }]) => isFresh(at, now));
  return Object.fromEntries(fresh.sort(([, a], [, b]) => b.at - a.at).slice(0, MOST_KEPT));
}

function readShelf(): Kept {
  try {
    return newest(JSON.parse(localStorage.getItem(SHELF) ?? '{}'), Date.now());
  } catch (problem) {
    console.error(problem);
    return {};
  }
}

let shelf: Kept | undefined;

function open() {
  shelf ??= readShelf();
  return shelf;
}

export const recall = (key: string): Found[] | undefined => open()[key]?.list;

export function keep(key: string, list: Found[]) {
  shelf = newest({ ...open(), [key]: { at: Date.now(), list } }, Date.now());
  try {
    localStorage.setItem(SHELF, JSON.stringify(shelf));
  } catch (problem) {
    console.error(problem);
  }
}
