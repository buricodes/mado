import { mado } from '../mado/bridge';
import type { View } from '../mado/types';
import { Icon } from '../shared/Icon';
import './dock.css';
import { ModeSwitch } from './ModeSwitch';
import { ScreenTile } from './ScreenTile';
import { Sound } from './Sound';
import type { Choice } from './useChoice';

export function Dock({
  view,
  choice,
  openDisplay,
  under,
  isDragging,
  openScreen,
  next,
}: {
  view: View;
  choice: Choice;
  openDisplay?: string;
  under?: string;
  isDragging: boolean;
  openScreen: (display: string) => void;
  next: () => void;
}) {
  const { playing } = view.library;
  const isPickingScreens = !openDisplay;
  return (
    <footer className={`dock${isDragging ? ' catching' : ''}${openDisplay ? ' on-one-screen' : ''}`}>
      <button className="round" aria-label={playing ? 'Pause' : 'Play'} onClick={() => mado.play(!playing)}>
        <Icon name={playing ? 'pause' : 'play'} size={18} />
      </button>
      <button className="round" aria-label="Next wallpaper" onClick={next}>
        <Icon name="next" size={18} />
      </button>
      <Sound view={view} />
      {view.system === 'macos' && <ModeSwitch mode={choice.mode} hasBoth={isPickingScreens} pick={choice.setMode} />}
      <div className="displays" role="group" aria-label="Your screens">
        {isPickingScreens && choice.ticked.length < view.displays.length && (
          <button className="all" onClick={choice.tickAll}>
            Tick all
          </button>
        )}
        {view.displays.map((display) => (
          <ScreenTile
            key={display.id}
            view={view}
            display={display}
            mode={choice.mode}
            isTicked={choice.ticked.includes(display.id)}
            isOpen={openDisplay === display.id}
            isUnderFile={under === display.id}
            toggle={() => (openDisplay ? openScreen(display.id) : choice.toggle(display.id))}
            open={() => openScreen(display.id)}
          />
        ))}
      </div>
    </footer>
  );
}
