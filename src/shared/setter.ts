import type { Wallpaper } from '../mado/types';

export type Setter = { target: string; isOn: (w: Wallpaper) => boolean; set: (w: Wallpaper) => void };
