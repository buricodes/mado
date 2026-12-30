import type { Kind } from '../mado/types';

export const TOPICS: Record<Kind, [string, string][]> = {
  video: [
    ['Earth', 'earth views'],
    ['Sun', 'solar flare'],
    ['Storms', 'hurricane from space'],
    ['Jupiter', 'jupiter'],
  ],
  picture: [
    ['Nature', 'mountain lake unsplash'],
    ['Winter', 'snow forest unsplash'],
    ['Space', 'milky way unsplash'],
    ['City', 'city night unsplash'],
    ['Calm', 'sunset sea unsplash'],
  ],
};
