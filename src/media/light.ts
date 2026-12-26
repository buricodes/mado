import { seek } from './frames';

const LOOK_AT = [0, 0.5, 1, 2, 4, 8];
const DULL = 12;

function brightness(source: HTMLVideoElement | HTMLImageElement) {
  const canvas = document.createElement('canvas');
  canvas.width = 32;
  canvas.height = 18;
  const pen = canvas.getContext('2d', { willReadFrequently: true })!;
  pen.drawImage(source, 0, 0, 32, 18);
  const { data } = pen.getImageData(0, 0, 32, 18);
  return Array.from({ length: data.length / 4 }, (_, n) => (data[n * 4] + data[n * 4 + 1] + data[n * 4 + 2]) / 3);
}

function detail(source: HTMLVideoElement | HTMLImageElement) {
  const light = brightness(source),
    middle = light.reduce((sum, l) => sum + l, 0) / light.length;
  return Math.sqrt(light.reduce((sum, l) => sum + (l - middle) ** 2, 0) / light.length);
}

const BLACK = 26;
const MOST_OF_IT = 0.98;
const LONGEST_BLACK = 12;

export async function withoutBlackEnds(video: HTMLVideoElement) {
  const length = video.duration,
    isBlack = async (time: number) => {
      await seek(video, time);
      const light = brightness(video);
      return light.filter((l) => l < BLACK).length >= light.length * MOST_OF_IT;
    };
  let start = 0,
    end = length;
  while (start < Math.min(LONGEST_BLACK, length / 2) && (await isBlack(start + 0.02))) start += 0.1;
  while (end > Math.max(length - LONGEST_BLACK, length / 2) && (await isBlack(end - 0.05))) end -= 0.1;
  const isAllBlack = start >= length / 2 || end <= length / 2;
  if (isAllBlack || (start === 0 && end === length)) return { start: 0, end: 0 };
  return { start: Math.round(start * 10) / 10, end: Math.min(length, Math.floor(end * 10) / 10) };
}

export const isDull = (source: HTMLVideoElement | HTMLImageElement) => detail(source) < DULL;

export async function findGoodFrame(video: HTMLVideoElement, start: number, end: number) {
  const last = end > start ? end : video.duration;
  const times = [...LOOK_AT.map((t) => start + t), start + (last - start) * 0.25, start + (last - start) * 0.5].filter(
    (t) => t < last,
  );
  let best = { time: start, score: -1 };
  for (const time of times) {
    await seek(video, time);
    const score = detail(video);
    if (score > best.score) best = { time, score };
    if (score >= DULL) return;
  }
  await seek(video, best.time);
}
