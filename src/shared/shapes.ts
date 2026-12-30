import type { CSSProperties } from 'react';

const SHAPES = [1.6, 1.15, 1.85, 1.3, 1.7, 1.05, 1.5, 1.95, 1.2];

export const EMPTY_TILES = Array.from({ length: 24 }, (_, n) => n);

export const tileStyle = (n: number) => ({ '--shape': SHAPES[n % SHAPES.length] }) as CSSProperties;
