import { mado, type Settings, type View } from './mado';

type Choice<K extends keyof Settings> = [Settings[K], string][];

const LOGIN: Choice<'openAtLogin'> = [[true, 'when I log in'], [false, 'only when I ask']];
const PICTURE: Choice<'setSystemPicture'> = [[true, 'use a still from it'], [false, 'leave it alone']];
const FADE: Choice<'fadeSeconds'> = [[1.2, 'smoothly'], [0.5, 'quickly'], [2.5, 'slowly'], [0, 'not at all']];
const SPEED: Choice<'speed'> = [[1, 'normal'], [0.5, 'half'], [2, 'double']];
const SOUND: Choice<'sound'> = [[false, 'off'], [true, 'on']];
const BATTERY: Choice<'onBattery'> = [['pauseWhenLow', 'below 20% battery'], ['pause', 'whenever unplugged'], ['keepPlaying', 'never on battery']];
const COVERED: Choice<'whenCovered'> = [['pauseThatDisplay', 'rest that display'], ['pauseAll', 'rest every display'], ['keepPlaying', 'keep playing']];

export function SettingsPage({ view }: { view: View }) {
  const { settings } = view.library;
  const word = <K extends keyof Settings>(key: K, choices: Choice<K>) => {
    const place = Math.max(0, choices.findIndex(([value]) => value === settings[key]));
    const next = choices[(place + 1) % choices.length][0];
    return <button className="value" onClick={() => mado.setSettings({ ...settings, [key]: next })}><span key={place}>{choices[place][1]}</span></button>;
  };
  return (
    <div className="settings">
      <p>Open Mado {word('openAtLogin', LOGIN)}. For the system wallpaper and Lock Screen, {word('setSystemPicture', PICTURE)}.</p>
      <p>Fade between wallpapers {word('fadeSeconds', FADE)}, at {word('speed', SPEED)} speed, with sound {word('sound', SOUND)}.</p>
      <p>When windows cover a wallpaper, {word('whenCovered', COVERED)}. Pause {word('onBattery', BATTERY)}.</p>
      <small>Click any underlined words to change them.</small>
    </div>
  );
}
