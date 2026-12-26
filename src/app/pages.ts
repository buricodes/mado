import type { Found, Wallpaper } from '../mado/types';

export const TABS = [
  ['home', 'Home'],
  ['explore', 'Explore'],
  ['yours', 'Yours'],
  ['settings', 'Settings'],
] as const;

export type Tab = (typeof TABS)[number][0] | 'add' | 'welcome';

export type Cover =
  | { page: 'wallpaper'; id: string }
  | { page: 'found'; found: Found }
  | { page: 'edit'; wallpaper: Wallpaper }
  | { page: 'screen'; display: string };
