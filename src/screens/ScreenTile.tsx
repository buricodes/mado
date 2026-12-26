import { link } from '../mado/bridge';
import { shownOn } from '../mado/library';
import type { Display, View, Wallpaper } from '../mado/types';
import { timeText, useNow } from '../shared/Clock';
import { Icon } from '../shared/Icon';
import { describeScreen } from './plan';
import type { Mode } from './target';

const TALLEST = 50;
const WIDEST = 92;
const ROOM_FOR_TIME = 40;
const RESTING = { you: 'Paused', covered: 'Resting, covered by a window', battery: 'Resting to save battery' };

function Picture({ view, wallpaper }: { view: View; wallpaper?: Wallpaper }) {
  return wallpaper ? <img key={wallpaper.id} src={link(view, wallpaper.thumb)} alt="" /> : null;
}

export function ScreenTile({
  view,
  display,
  mode,
  isTicked,
  isOpen,
  isUnderFile,
  toggle,
  open,
}: {
  view: View;
  display: Display;
  mode: Mode;
  isTicked: boolean;
  isOpen: boolean;
  isUnderFile: boolean;
  toggle: () => void;
  open: () => void;
}) {
  const now = useNow();
  const size = Math.min(TALLEST / display.h, WIDEST / display.w);
  const resting = view.resting[display.id];
  const what = describeScreen(view, display.id, mode);
  return (
    <div
      className={`display${isUnderFile ? ' over' : ''}`}
      data-display={display.id}
      title={[display.name, what, resting && RESTING[resting]].filter(Boolean).join(', ')}
    >
      <button className="pick" aria-pressed={isTicked} aria-label={`Include ${display.name}`} onClick={toggle}>
        <span className="screen" style={{ width: display.w * size, height: display.h * size }}>
          <Picture view={view} wallpaper={shownOn(view, display.id, 'desktop')} />
          <span className={`half ${mode}`}>
            <Picture view={view} wallpaper={shownOn(view, display.id, 'lock')} />
            {display.w * size > ROOM_FOR_TIME && <time>{timeText(now)}</time>}
          </span>
          <i className="tick">
            <Icon name="tick" size={12} />
          </i>
        </span>
      </button>
      <button className="words" aria-current={isOpen} aria-label={`Adjust ${display.name}, ${what}`} onClick={open}>
        <b>{display.name}</b>
        <span>{what}</span>
      </button>
    </div>
  );
}
