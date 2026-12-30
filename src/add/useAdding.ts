import { useState } from 'react';
import { mado } from '../mado/bridge';
import type { View, Wallpaper } from '../mado/types';
import { store } from '../media/store';

type Reactions = {
  say: (text: string) => void;
  edit: (w: Wallpaper) => void;
  showAdded: () => void;
  put: (w: Wallpaper, displays: string[]) => Promise<void>;
};

const cannotUse = (refused: string[]) =>
  refused.length === 1
    ? `Mado can't play ${refused[0]}. Try MP4, MOV, JPG or PNG`
    : 'Mado found no videos or pictures there';

export function useAdding(view: View | undefined, { say, edit, showAdded, put }: Reactions) {
  const [isBusy, setBusy] = useState(false);

  const whileBusy = async (failure: string, job: () => Promise<void>) => {
    setBusy(true);
    try {
      await job();
    } catch (problem) {
      console.error(problem);
      say(failure);
    } finally {
      setBusy(false);
    }
  };

  const storeAll = async (from: View, wallpapers: Wallpaper[]) => {
    const stored: Wallpaper[] = [];
    for (const wallpaper of wallpapers) stored.push(await store(from, wallpaper));
    return stored;
  };

  const bringIn = (paths: string[], display?: string) => {
    if (!view || !paths.length) return;
    return whileBusy('Mado could not read that file', async () => {
      const { wallpapers, refused } = await mado.bringIn(paths);
      if (!wallpapers.length) return say(cannotUse(refused));
      if (wallpapers.length === 1 && !display) return edit(wallpapers[0]);
      const stored = await storeAll(view, wallpapers);
      if (display) return put(stored[stored.length - 1], [display]);
      showAdded();
      say(`${stored.length} added${refused.length ? `, ${refused.length} could not be used` : ''}`);
    });
  };

  const save = (wallpaper: Wallpaper, then: (saved: Wallpaper) => Promise<void>) => {
    if (!view) return;
    return whileBusy('Mado could not save that. Please try again', async () => then(await store(view, wallpaper)));
  };

  return { isBusy, bringIn, save };
}
