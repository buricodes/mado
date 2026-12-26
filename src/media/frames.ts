import { once } from './open';

const LATEST_FRAME = 250;

export async function seek(video: HTMLVideoElement, time: number) {
  if (Math.abs(video.currentTime - time) < 0.001) return;
  const drawn = new Promise<void>((done) => video.requestVideoFrameCallback(() => done()));
  const arrived = once(video, 'seeked');
  video.currentTime = time;
  await arrived;
  await Promise.race([drawn, new Promise((done) => setTimeout(done, LATEST_FRAME))]);
}

export function snap(source: HTMLVideoElement | HTMLImageElement, widest: number) {
  const [w, h] =
    source instanceof HTMLVideoElement
      ? [source.videoWidth, source.videoHeight]
      : [source.naturalWidth, source.naturalHeight];
  const size = Math.min(1, widest / w);
  const canvas = document.createElement('canvas');
  canvas.width = Math.round(w * size);
  canvas.height = Math.round(h * size);
  canvas.getContext('2d')!.drawImage(source, 0, 0, canvas.width, canvas.height);
  return new Promise<Blob>((done, failed) =>
    canvas.toBlob((blob) => (blob ? done(blob) : failed(new Error('No picture came out'))), 'image/jpeg', 0.86),
  );
}
