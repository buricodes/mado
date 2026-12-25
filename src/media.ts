/** Reads stills out of videos and pictures. The files never leave this computer. */

const WAIT = 8000;

function once(video: HTMLVideoElement, event: string) {
  return new Promise<void>((done, failed) => {
    const timer = setTimeout(() => failed(new Error(`Waited too long for ${event}`)), WAIT);
    video.addEventListener(event, () => { clearTimeout(timer); done(); }, { once: true });
    video.addEventListener('error', () => { clearTimeout(timer); failed(new Error('This video could not be read')); }, { once: true });
  });
}

export async function openVideo(url: string) {
  const video = document.createElement('video');
  video.crossOrigin = 'anonymous';
  video.muted = true;
  video.playsInline = true;
  video.preload = 'auto';
  const ready = once(video, 'loadeddata');
  video.src = url;
  video.load();
  await ready;
  return video;
}

export async function openPicture(url: string) {
  const picture = new Image();
  picture.crossOrigin = 'anonymous';
  picture.src = url;
  await picture.decode();
  return picture;
}

const LATEST_FRAME = 250;

/** Jumps to a moment and waits until its frame is really drawn. "seeked" alone arrives a little too early. */
export async function seek(video: HTMLVideoElement, time: number) {
  if (Math.abs(video.currentTime - time) < 0.001) return;
  const drawn = new Promise<void>((done) => video.requestVideoFrameCallback(() => done()));
  const arrived = once(video, 'seeked');
  video.currentTime = time;
  await arrived;
  await Promise.race([drawn, new Promise((done) => setTimeout(done, LATEST_FRAME))]);
}

/** Draws what is showing now, no wider than `widest`. */
export function snap(source: HTMLVideoElement | HTMLImageElement, widest: number) {
  const [w, h] = source instanceof HTMLVideoElement ? [source.videoWidth, source.videoHeight] : [source.naturalWidth, source.naturalHeight];
  const size = Math.min(1, widest / w);
  const canvas = document.createElement('canvas');
  canvas.width = Math.round(w * size);
  canvas.height = Math.round(h * size);
  canvas.getContext('2d')!.drawImage(source, 0, 0, canvas.width, canvas.height);
  return new Promise<Blob>((done, failed) => canvas.toBlob((blob) => (blob ? done(blob) : failed(new Error('No picture came out'))), 'image/jpeg', 0.86));
}

const LOOK_AT = [0, 0.5, 1, 2, 4, 8];
const DULL = 12;

/** The brightness of a small copy, point by point, from 0 to 255. */
function brightness(source: HTMLVideoElement | HTMLImageElement) {
  const canvas = document.createElement('canvas');
  canvas.width = 32;
  canvas.height = 18;
  const pen = canvas.getContext('2d', { willReadFrequently: true })!;
  pen.drawImage(source, 0, 0, 32, 18);
  const { data } = pen.getImageData(0, 0, 32, 18);
  return Array.from({ length: data.length / 4 }, (_, n) => (data[n * 4] + data[n * 4 + 1] + data[n * 4 + 2]) / 3);
}

/** How much there is to see: the spread between dark and light. A black or plain frame scores close to 0. */
function detail(source: HTMLVideoElement | HTMLImageElement) {
  const light = brightness(source), middle = light.reduce((sum, l) => sum + l, 0) / light.length;
  return Math.sqrt(light.reduce((sum, l) => sum + (l - middle) ** 2, 0) / light.length);
}

const BLACK = 26;
const MOST_OF_IT = 0.98;
const LONGEST_BLACK = 12;

/** Where a video starts and ends once black at either end is left out, so it doesn't blink each time it repeats. */
export async function withoutBlackEnds(video: HTMLVideoElement) {
  const length = video.duration, isBlack = async (time: number) => { await seek(video, time); const light = brightness(video); return light.filter((l) => l < BLACK).length >= light.length * MOST_OF_IT; };
  let start = 0, end = length;
  while (start < Math.min(LONGEST_BLACK, length / 2) && await isBlack(start + 0.02)) start += 0.1;
  while (end > Math.max(length - LONGEST_BLACK, length / 2) && await isBlack(end - 0.05)) end -= 0.1;
  const isAllBlack = start >= length / 2 || end <= length / 2;
  if (isAllBlack || (start === 0 && end === length)) return { start: 0, end: 0 };
  return { start: Math.round(start * 10) / 10, end: Math.min(length, Math.floor(end * 10) / 10) };
}

export const isDull = (source: HTMLVideoElement | HTMLImageElement) => detail(source) < DULL;

/** Many videos fade in from black, so the first frame is often no use as a picture. Stops at the first good one. */
export async function findGoodFrame(video: HTMLVideoElement, start: number, end: number) {
  const last = end > start ? end : video.duration;
  const times = [...LOOK_AT.map((t) => start + t), start + (last - start) * 0.25, start + (last - start) * 0.5].filter((t) => t < last);
  let best = { time: start, score: -1 };
  for (const time of times) {
    await seek(video, time);
    const score = detail(video);
    if (score > best.score) best = { time, score };
    if (score >= DULL) return;
  }
  await seek(video, best.time);
}

export async function filmstrip(url: string, frames: number) {
  const video = await openVideo(url);
  const strip: string[] = [];
  for (let n = 0; n < frames; n += 1) {
    await seek(video, ((n + 0.5) / frames) * video.duration);
    strip.push(URL.createObjectURL(await snap(video, 200)));
  }
  const length = video.duration, part = await withoutBlackEnds(video);
  video.removeAttribute('src');
  video.load();
  return { strip, length, part };
}
