import { open } from '@tauri-apps/plugin-dialog';
import { Icon } from '../shared/Icon';
import './add.css';

const ENDINGS = ['mp4', 'mov', 'm4v', 'jpg', 'jpeg', 'png', 'webp'];

function Screens() {
  return (
    <div className="screens" aria-hidden="true">
      <i style={{ width: 178, height: 114 }} />
      <i style={{ width: 228, height: 130 }}>
        <Icon name="down" size={44} />
      </i>
      <i style={{ width: 82, height: 142 }} />
    </div>
  );
}

export function Add({ bringIn, isBusy }: { bringIn: (paths: string[]) => void; isBusy: boolean }) {
  const pick = async (directory: boolean) => {
    const picked = await open(
      directory
        ? { directory: true }
        : { multiple: true, filters: [{ name: 'Videos and pictures', extensions: ENDINGS }] },
    );
    if (picked) bringIn([picked].flat());
  };
  return (
    <div className="add">
      <Screens />
      <h1>Drop it anywhere</h1>
      <p>A video or a picture. It stays on this computer and is never uploaded.</p>
      <div className="row">
        <button className="main" disabled={isBusy} onClick={() => pick(false)}>
          {isBusy ? 'Adding' : 'Choose files'}
        </button>
        <button className="soft" disabled={isBusy} onClick={() => pick(true)}>
          Choose a folder
        </button>
      </div>
    </div>
  );
}

export function DropHint({ isOn, display }: { isOn: boolean; display?: string }) {
  return (
    <div className={`drop${isOn ? ' on' : ''}`} aria-hidden="true">
      <Screens />
      <h1>{display ? `Put it on ${display}` : 'Let go to add it'}</h1>
      <p>{display ? 'It starts playing straight away' : 'Or drop it on one of your displays below'}</p>
    </div>
  );
}
