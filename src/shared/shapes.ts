import type { CSSProperties } from 'react';

const SHAPES = [1.6, 1.15, 1.85, 1.3, 1.7, 1.05, 1.5, 1.95, 1.2];
const LAST_TO_WAIT = 9;

export const EMPTY_TILES = SHAPES.map((_, n) => n);

export const tileStyle = (n: number) =>
  ({ '--shape': SHAPES[n % SHAPES.length], '--n': Math.min(n, LAST_TO_WAIT) }) as CSSProperties;
