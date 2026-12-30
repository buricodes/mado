import { link } from '../mado/bridge';
import type { View, Wallpaper } from '../mado/types';
import { Icon } from '../shared/Icon';
import { Moving } from '../shared/Moving';
import type { Setter } from '../shared/setter';
import './home.css';
import { BIG_STEP, distance, SHELF_STEP, wrap } from './spacing';
import { Title } from './Title';
import { useCarousel } from './useCarousel';
import { useDrag } from './useDrag';
import { useWheel } from './useWheel';

export function Home({
  view,
  current,
  isActive,
  choose,
  open,
  setter,
}: {
  view: View;
  current: Wallpaper;
  isActive: boolean;
  choose: (w: Wallpaper) => void;
  open: (w: Wallpaper) => void;
  setter: Setter;
}) {
  const list = view.library.wallpapers;
  const count = list.length;
  const place = list.findIndex((w) => w.id === current.id);
  const target = Math.max(0, place);
  const { stage, motion, shelf, near, run } = useCarousel(count, target);

  const goTo = (to: number) => {
    choose(list[shelf.loops ? wrap(to, count) : Math.max(0, Math.min(count - 1, to))]);
    run();
  };
  const step = (by: number) => goTo(shelf.loops ? target + by : wrap(target + by, count));
  useWheel(stage, step);

  const click = (x: number, y: number) => {
    const under = document
      .elementsFromPoint(x, y)
      .map((el) => el.closest<HTMLElement>('[data-small],[data-big]'))
      .find(Boolean);
    const clicked = Number(under?.dataset.small ?? under?.dataset.big ?? target);
    if (clicked === target && under?.dataset.big) open(current);
    else goTo(clicked);
  };
  const handlers = useDrag(motion, run, goTo, click);
  const keys = (e: React.KeyboardEvent) => {
    if (e.key === 'ArrowRight') step(1);
    else if (e.key === 'ArrowLeft') step(-1);
    else if (e.key === 'Enter') open(current);
    else return;
    e.preventDefault();
  };

  const reach = shelf.fits ? Number.POSITIVE_INFINITY : Math.ceil(shelf.width / SHELF_STEP / 2) + 2;
  const within = (far: number) =>
    list.map((w, at) => ({ w, at })).filter(({ at }) => Math.abs(distance(shelf, at, near)) <= far);

  return (
    <div ref={stage} className="fill">
      <div
        className="stage"
        tabIndex={0}
        role="group"
        aria-label="Your wallpapers. Use the left and right arrow keys."
        onKeyDown={keys}
        {...handlers(BIG_STEP * shelf.width)}
      >
        {within(2).map(({ w, at }) => (
          <div key={w.id} className="slice" data-big={at}>
            <Moving
              view={view}
              wallpaper={w}
              isReady={w.id === current.id && near === target}
              isPlaying={isActive && w.id === current.id && near === target}
            />
          </div>
        ))}
      </div>
      <Title wallpaper={current} setter={setter} open={() => open(current)} />
      <button className="arrow left" aria-label="Previous wallpaper" onClick={() => step(-1)}>
        <Icon name="back" size={22} />
      </button>
      <button className="arrow right" aria-label="Following wallpaper" onClick={() => step(1)}>
        <Icon name="forward" size={22} />
      </button>
      <div className="shelf" {...handlers(SHELF_STEP)}>
        {within(reach).map(({ w, at }) => (
          <div key={w.id} className="book" data-small={at}>
            <div className="cover">
              <img src={link(view, w.thumb)} alt="" draggable={false} />
            </div>
            <span>{w.name}</span>
          </div>
        ))}
      </div>
    </div>
  );
}
