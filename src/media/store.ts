import { link, mado } from '../mado/bridge';
import type { View, Wallpaper } from '../mado/types';
import { snap } from './frames';
import { findGoodFrame, isDull, withoutBlackEnds } from './light';
import { close, openPicture, openVideo } from './open';

const STILL_WIDTH = 3840;
const THUMB_WIDTH = 640;

export async function store(view: View, wallpaper: Wallpaper) {
  const url = link(view, wallpaper.file);
  const next = { ...wallpaper, name: wallpaper.name.trim() || 'My wallpaper' };
  if (wallpaper.kind === 'video') {
    const video = await openVideo(url);
    if (next.end <= next.start) Object.assign(next, await withoutBlackEnds(video));
    await findGoodFrame(video, next.start, next.end);
    next.still = await mado.saveStill(next.id, await snap(video, STILL_WIDTH));
    next.thumb = await mado.saveStill(next.id, await snap(video, THUMB_WIDTH));
    close(video);
  } else {
    next.thumb = await mado.saveStill(next.id, await snap(await openPicture(url), THUMB_WIDTH));
  }
  await mado.keep(next);
  return next;
}

export async function repairPictures(view: View) {
  for (const wallpaper of view.library.wallpapers) {
    if (wallpaper.kind !== 'video') continue;
    try {
      if (!isDull(await openPicture(link(view, wallpaper.thumb)))) continue;
      const video = await openVideo(link(view, wallpaper.file));
      await findGoodFrame(video, wallpaper.start, wallpaper.end);
      const isBetter = !isDull(video);
      close(video);
      if (isBetter) await store(view, wallpaper);
    } catch (problem) {
      console.error(problem);
    }
  }
}
