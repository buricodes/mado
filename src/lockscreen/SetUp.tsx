import { useEffect, useState } from 'react';
import { link, mado } from '../mado/bridge';
import type { View, Wallpaper } from '../mado/types';
import { timeText, useNow } from '../shared/Clock';
import { Icon } from '../shared/Icon';
import './setup.css';

const TIME_TO_SEE_IT = 1500;
const NEIGHBOURS = ['one', 'two', 'three', 'four'];

function Lesson({ picture, open }: { picture: string; open: () => void }) {
  const now = useNow();
  return (
    <button className="lesson" aria-label="Open Wallpaper settings" tabIndex={-1} onClick={open}>
      {NEIGHBOURS.map((name) => (
        <i key={name} className={name} />
      ))}
      <div className="example">
        <div>
          <img src={picture} alt="" />
          <time>{timeText(now)}</time>
        </div>
        <u />
        <svg width="54" height="62" viewBox="0 0 27 31" aria-hidden="true">
          <path
            d="M3 2v23l5.8-5.2 3.7 8.7 4.300-1.800-3.700-8.500h8z"
            fill="#111"
            stroke="#fff"
            strokeWidth="2"
            strokeLinejoin="round"
          />
        </svg>
      </div>
      <b>Mado Live</b>
    </button>
  );
}

function Waiting({
  picture,
  screen,
  showSettings,
  cancel,
}: {
  picture: string;
  screen: string | undefined;
  showSettings: () => void;
  cancel: () => void;
}) {
  return (
    <div className="waiting" role="status">
      <h2>
        {screen ? (
          <>
            Choose{' '}
            <em className="named" title={screen}>
              {screen}
            </em>{' '}
            at the top, then click <em>Mado Live</em>
          </>
        ) : (
          <>
            Scroll to <em>Mado</em>, then click <em>Mado Live</em>
          </>
        )}
      </h2>
      <div className="in-the-list" aria-hidden="true">
        <b>Mado</b>
        <img src={picture} alt="" />
        <span>Mado Live</span>
      </div>
      <p>It looks like this in the Wallpaper window.</p>
      <div className="row">
        <button className="soft" onClick={showSettings}>
          Show the window
        </button>
        <button className="soft" onClick={cancel}>
          Cancel
        </button>
      </div>
    </div>
  );
}

function Ready() {
  return (
    <div className="waiting" role="status">
      <span className="done">
        <Icon name="tick" size={34} />
      </span>
      <h2>Mado Live is on</h2>
      <p>Your Lock Screen moves now.</p>
    </div>
  );
}

export function SetUp({
  view,
  wallpaper,
  close,
  finish,
}: {
  view: View;
  wallpaper: Wallpaper;
  close: () => void;
  finish: () => void;
}) {
  const [isWaiting, setWaiting] = useState(false);
  const isOn = view.live === 'on' && view.screensLeft.length === 0;
  const screen = view.displays.find((display) => view.screensLeft.includes(display.id))?.name;
  const picture = link(view, wallpaper.still);
  const wait = (wanted: boolean) => {
    setWaiting(wanted);
    mado.setUpLive(wanted);
  };
  useEffect(() => {
    if (!isOn) return;
    const timer = setTimeout(() => {
      mado.setUpLive(false);
      finish();
    }, TIME_TO_SEE_IT);
    return () => clearTimeout(timer);
  }, [isOn]);
  const keepStill = async () => {
    await mado.setSettings({ ...view.library.settings, lockScreen: 'still' });
    close();
  };
  return (
    <section className="page over-all set-up" aria-label="Set up the Lock Screen">
      <img className="cover-all" src={link(view, wallpaper.thumb)} alt="" />
      {isOn && <Ready />}
      {!isOn && isWaiting && (
        <Waiting picture={picture} screen={screen} showSettings={() => wait(true)} cancel={() => wait(false)} />
      )}
      {!isOn && !isWaiting && (
        <div className="ask-once">
          <h2>One click in Settings</h2>
          <p>
            macOS opens its Wallpaper window next. Click Mado Live there, once for each screen, and Mado does the rest.
          </p>
          <Lesson picture={picture} open={() => wait(true)} />
          <div className="row">
            <button className="soft" onClick={keepStill}>
              Use a still instead
            </button>
            <button className="main" onClick={() => wait(true)}>
              Open Wallpaper settings
            </button>
            <button className="soft" onClick={close}>
              Not now
            </button>
          </div>
        </div>
      )}
    </section>
  );
}
