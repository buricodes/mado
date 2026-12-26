import { listen } from '@tauri-apps/api/event';
import { useEffect, useState } from 'react';
import { mado } from '../mado/bridge';
import { find } from '../mado/library';
import type { Found, View, Wallpaper } from '../mado/types';
import { store } from '../media/store';
import type { Saving } from './saving';

export function useSaving(view: View | undefined, say: (text: string) => void) {
  const [saving, setSaving] = useState<Saving>();
  useEffect(() => {
    const stop = listen<number>('fetching', ({ payload: part }) => setSaving((now) => now && { ...now, part }));
    return () => {
      stop.then((off) => off());
    };
  }, []);

  const saveFound = async (found: Found, then: (saved: Wallpaper) => Promise<void>) => {
    if (!view) return;
    if (saving) return say('One at a time. The last one is still saving');
    setSaving({ id: found.id, part: 0 });
    try {
      await then(find(view.library, found.id) ?? (await store(view, await mado.fetch(found))));
    } catch (problem) {
      console.error(problem);
      say('That one could not be saved. Please try again');
    } finally {
      setSaving(undefined);
    }
  };
  return { saving, saveFound };
}
