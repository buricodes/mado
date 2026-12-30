import { convertFileSrc, invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { useEffect, useState } from 'react';
import type { Found, Kind, Settings, Side, Spot, View, Wallpaper } from './types';

export const mado = {
  state: () => invoke<View>('state'),
  put: (displays: string[], sides: Side[], wallpaper: string) => invoke('put', { displays, sides, wallpaper }),
  adjust: (display: string, side: Side, spot: Spot, isFinal = true) =>
    invoke('adjust', { display, side, spot, isFinal }),
  follow: (display: string) => invoke('follow', { display }),
  setUpLive: (wanted: boolean) => invoke('set_up_live', { wanted }),
  lockNow: () => invoke('lock_now'),
  lookForUpdate: () => invoke<boolean>('look_for_update'),
  installUpdate: () => invoke('install_update'),
  openDownloadPage: () => invoke('open_download_page'),
  play: (playing: boolean) => invoke('play', { playing }),
  like: (id: string, liked: boolean) => invoke('like', { id, liked }),
  keep: (wallpaper: Wallpaper) => invoke('keep', { wallpaper }),
  remove: (id: string) => invoke('remove', { id }),
  setSettings: (settings: Settings) => invoke('set_settings', { settings }),
  search: (words: string, kind: Kind) => invoke<Found[]>('search', { words, kind }),
  videoOf: (found: Found) => invoke<string>('video_of', { found }),
  fetch: (found: Found) => invoke<Wallpaper>('fetch', { found }),
  setSound: (sound: boolean, volume: number, isFinal: boolean) => invoke('set_sound', { sound, volume, isFinal }),
  bringIn: (paths: string[]) => invoke<{ wallpapers: Wallpaper[]; refused: string[] }>('bring_in', { paths }),
  saveStill: async (id: string, picture: Blob) =>
    invoke<string>('save_still', new Uint8Array(await picture.arrayBuffer()), { headers: { wallpaper: id } }),
};

export function useMado() {
  const [view, setView] = useState<View>();
  useEffect(() => {
    mado.state().then(setView);
    const stop = listen<View>('changed', (event) => setView(event.payload));
    return () => {
      stop.then((off) => off());
    };
  }, []);
  return view;
}

export const link = (view: View, file: string) => convertFileSrc(`${view.folder}/${file}`);
