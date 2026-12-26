import { about } from '../mado/library';
import type { View, Wallpaper } from '../mado/types';
import { LikeButton, SetButton } from '../shared/buttons';
import { Clock } from '../shared/Clock';
import { Moving } from '../shared/Moving';
import type { Setter } from '../shared/setter';

const WHILE_LOCKED = {
  on: 'Moves while your Mac is locked',
  notChosen: 'Shows as a still until you turn on Mado Live',
  unsupported: 'Shows as a still. A moving Lock Screen needs macOS 26 or later',
};

function describeLocked({ live, screensLeft, library }: View) {
  const { lockScreen } = library.settings;
  if (lockScreen === 'leaveAlone') return 'Mado is leaving your Lock Screen alone';
  if (lockScreen === 'still') return 'Shows as a still';
  return screensLeft.length > 0 ? 'Some screens still need Mado Live. Finish it in Settings' : WHILE_LOCKED[live];
}

export function Detail({
  view,
  wallpaper,
  isLockScreen,
  setter,
  edit,
  remove,
}: {
  view: View;
  wallpaper: Wallpaper;
  isLockScreen: boolean;
  setter: Setter;
  edit: () => void;
  remove: () => void;
}) {
  return (
    <section className={`page over-all${isLockScreen ? ' locked' : ''}`} aria-label={wallpaper.name}>
      <Moving view={view} wallpaper={wallpaper} isPlaying />
      <div className="shade" />
      <Clock isOn={isLockScreen} />
      <div className="foot">
        <h1 title={wallpaper.name}>{wallpaper.name}</h1>
        <p>{isLockScreen ? describeLocked(view) : about(wallpaper)}</p>
        <div className="row">
          <LikeButton wallpaper={wallpaper} />
          <SetButton wallpaper={wallpaper} setter={setter} />
          <button className="soft" onClick={edit}>
            Edit
          </button>
          <button className="soft" onClick={remove}>
            Remove
          </button>
        </div>
      </div>
    </section>
  );
}
