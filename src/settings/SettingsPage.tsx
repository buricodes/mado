import { mado } from '../mado/bridge';
import { needsMadoLive } from '../mado/library';
import type { Settings, View } from '../mado/types';
import { WordButton } from '../shared/WordButton';
import './settings.css';

type Choices<K extends keyof Settings> = [Settings[K], string][];

const LOGIN: Choices<'openAtLogin'> = [
  [true, 'when I log in'],
  [false, 'only when I ask'],
];
const FADE: Choices<'fadeSeconds'> = [
  [1.2, 'smoothly'],
  [0.5, 'quickly'],
  [2.5, 'slowly'],
  [0, 'not at all'],
];
const SPEED: Choices<'speed'> = [
  [1, 'normal'],
  [0.5, 'half'],
  [2, 'double'],
];
const SOUND: Choices<'sound'> = [
  [false, 'off'],
  [true, 'on'],
];
const BATTERY: Choices<'onBattery'> = [
  ['pauseWhenLow', 'below 20% battery'],
  ['pause', 'whenever unplugged'],
  ['keepPlaying', 'never on battery'],
];
const COVERED: Choices<'whenCovered'> = [
  ['pauseThatDisplay', 'rest that display'],
  ['pauseAll', 'rest every display'],
  ['keepPlaying', 'keep playing'],
];
const UPDATES: Choices<'lookForUpdates'> = [
  [true, 'every day'],
  [false, 'only when I ask'],
];
const LOCK_MOVING: Choices<'lockScreen'> = [
  ['moving', 'wallpapers that move'],
  ['still', 'still pictures'],
  ['leaveAlone', 'whatever macOS has'],
];
const LOCK_STILL: Choices<'lockScreen'> = [
  ['still', 'still pictures'],
  ['leaveAlone', 'whatever macOS has'],
];

type Parts = { view: View; setUpLockScreen: () => void; lookForUpdate: () => void };

export function SettingsPage({ view, setUpLockScreen, lookForUpdate }: Parts) {
  const { settings } = view.library;
  const word = <K extends keyof Settings>(key: K, choices: Choices<K>) => {
    const place = choices.findIndex(([value]) => value === settings[key]);
    const [, text] = choices[Math.max(0, place)];
    const [next] = choices[(Math.max(0, place) + 1) % choices.length];
    return <WordButton text={text} onClick={() => mado.setSettings({ ...settings, [key]: next })} />;
  };
  const needsSetUp = needsMadoLive(view);
  return (
    <div className="settings">
      <p>
        Open Mado {word('openAtLogin', LOGIN)}. When windows cover a wallpaper, {word('whenCovered', COVERED)}.
      </p>
      {view.system === 'macos' && (
        <p>On the Lock Screen, show {word('lockScreen', view.live === 'unsupported' ? LOCK_STILL : LOCK_MOVING)}.</p>
      )}
      {needsSetUp && (
        <button className="main" onClick={setUpLockScreen}>
          Finish setting up the Lock Screen
        </button>
      )}
      <p>
        Fade between wallpapers {word('fadeSeconds', FADE)}, at {word('speed', SPEED)} speed, with sound{' '}
        {word('sound', SOUND)}. Pause {word('onBattery', BATTERY)}.
      </p>
      {view.system === 'macos' && (
        <p>
          Look for a new Mado {word('lookForUpdates', UPDATES)}. You have {view.version}.{' '}
          {!view.newVersion && <WordButton text="Look now" onClick={lookForUpdate} />}
        </p>
      )}
      <small>Click any underlined words to change them.</small>
    </div>
  );
}
