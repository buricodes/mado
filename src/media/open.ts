const WAIT = 8000;

export function once(video: HTMLVideoElement, event: string) {
  return new Promise<void>((done, failed) => {
    const timer = setTimeout(() => failed(new Error(`Waited too long for ${event}`)), WAIT);
    video.addEventListener(
      event,
      () => {
        clearTimeout(timer);
        done();
      },
      { once: true },
    );
    video.addEventListener(
      'error',
      () => {
        clearTimeout(timer);
        failed(new Error('This video could not be read'));
      },
      { once: true },
    );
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

export function close(video: HTMLVideoElement) {
  video.removeAttribute('src');
  video.load();
}
