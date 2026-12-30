import { link } from '../mado/bridge';
import type { View, Wallpaper } from '../mado/types';

const FLIGHT = 680;
const LANDED = 120;

export async function fly(view: View, wallpaper: Wallpaper, displays: string[]) {
  if (matchMedia('(prefers-reduced-motion: reduce)').matches) return;
  await Promise.all(
    displays.map((id, n) => {
      const screen = document.querySelector(`[data-display="${CSS.escape(id)}"] .screen`)?.getBoundingClientRect();
      if (!screen) return undefined;
      const across = document.createElement('div'),
        picture = document.createElement('div');
      across.className = 'flight';
      picture.style.cssText = `width:${screen.width}px;height:${screen.height}px;background:url("${link(view, wallpaper.thumb)}") center/cover`;
      across.append(picture);
      document.body.append(across);
      const timing = { duration: FLIGHT, delay: n * 90, fill: 'both' as const };
      across.animate(
        [
          { transform: `translateX(${innerWidth / 2 - screen.width / 2}px)` },
          { transform: `translateX(${screen.x}px)` },
        ],
        { ...timing, easing: 'cubic-bezier(.3,0,.2,1)' },
      );
      const down = picture.animate(
        [
          { transform: `translateY(${innerHeight * 0.36}px) scale(${300 / screen.height})`, opacity: 0 },
          { opacity: 1, offset: 0.16 },
          { transform: `translateY(${screen.y}px) scale(1)`, opacity: 1 },
        ],
        { ...timing, easing: 'cubic-bezier(.6,0,.3,1)' },
      );
      return down.finished.then(() => setTimeout(() => across.remove(), LANDED));
    }),
  );
}
