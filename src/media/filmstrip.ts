import { seek, snap } from './frames';
import { withoutBlackEnds } from './light';
import { close, openVideo } from './open';

export async function filmstrip(url: string, frames: number) {
  const video = await openVideo(url);
  const strip: string[] = [];
  for (let n = 0; n < frames; n += 1) {
    await seek(video, ((n + 0.5) / frames) * video.duration);
    strip.push(URL.createObjectURL(await snap(video, 200)));
  }
  const length = video.duration,
    part = await withoutBlackEnds(video);
  close(video);
  return { strip, length, part };
}
