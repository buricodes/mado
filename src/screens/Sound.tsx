import { useState } from 'react';
import { mado } from '../mado/bridge';
import type { View } from '../mado/types';
import { Icon } from '../shared/Icon';

export function Sound({ view }: { view: View }) {
  const { sound, volume } = view.library.settings;
  const [moving, setMoving] = useState<number>();
  const level = moving ?? (sound ? volume : 0);
  const move = (to: number) => {
    setMoving(to);
    mado.setSound(to > 0, to || volume, false);
  };
  const settle = async () => {
    if (moving === undefined) return;
    await mado.setSound(moving > 0, moving || volume, true);
    setMoving(undefined);
  };
  return (
    <div className="sound">
      <button
        className="round"
        aria-label="Sound"
        aria-pressed={level > 0}
        title={level > 0 ? 'Turn the sound off' : 'Turn the sound on'}
        onClick={() => mado.setSound(!sound, volume, true)}
      >
        <Icon name={level > 0 ? 'sound' : 'quiet'} size={20} />
      </button>
      <input
        className="slider"
        type="range"
        aria-label="Volume"
        min={0}
        max={1}
        step={0.01}
        value={level}
        aria-valuetext={`${Math.round(level * 100)}%`}
        style={{ '--level': `${level * 100}%` } as React.CSSProperties}
        onChange={(e) => move(Number(e.target.value))}
        onPointerUp={settle}
        onPointerCancel={settle}
        onKeyUp={settle}
        onBlur={settle}
      />
    </div>
  );
}
