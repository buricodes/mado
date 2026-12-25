import { link, mado, type View, type Wallpaper } from './mado';
import { findGoodFrame, isDull, openPicture, openVideo, snap, withoutBlackEnds } from './media';

const STILL_WIDTH = 3840;
const THUMB_WIDTH = 640;

/** Makes the pictures that stand in for a wallpaper, then puts it in the library. */
export async function store(view: View, wallpaper: Wallpaper) {
  const url = link(view, wallpaper.file);
  const next = { ...wallpaper, name: wallpaper.name.trim() || 'My wallpaper' };
  if (wallpaper.kind === 'video') {
    const video = await openVideo(url);
    if (next.end <= next.start) Object.assign(next, await withoutBlackEnds(video));
    await findGoodFrame(video, next.start, next.end);
    next.still = await mado.saveStill(next.id, await snap(video, STILL_WIDTH));
    next.thumb = await mado.saveStill(next.id, await snap(video, THUMB_WIDTH));
    video.removeAttribute('src');
    video.load();
  } else {
    next.thumb = await mado.saveStill(next.id, await snap(await openPicture(url), THUMB_WIDTH));
  }
  await mado.keep(next);
  return next;
}

/** Gives videos added by an earlier version a proper picture, if theirs came out black. */
export async function repairPictures(view: View) {
  for (const wallpaper of view.library.wallpapers) {
    if (wallpaper.kind !== 'video') continue;
    try {
      if (!isDull(await openPicture(link(view, wallpaper.thumb)))) continue;
      const video = await openVideo(link(view, wallpaper.file));
      await findGoodFrame(video, wallpaper.start, wallpaper.end);
      const isBetter = !isDull(video);
      video.removeAttribute('src');
      video.load();
      if (isBetter) await store(view, wallpaper);
    } catch (problem) {
      console.error(problem);
    }
  }
}
