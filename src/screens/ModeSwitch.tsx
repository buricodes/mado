import type { Mode } from './target';

const MODES: [Mode, string][] = [
  ['desktop', 'Desktop'],
  ['lock', 'Lock Screen'],
  ['both', 'Both'],
];

export function ModeSwitch({ mode, hasBoth, pick }: { mode: Mode; hasBoth: boolean; pick: (mode: Mode) => void }) {
  return (
    <div className={`modes ${mode}`} role="group" aria-label="What to change">
      <i />
      {MODES.filter(([name]) => hasBoth || name !== 'both').map(([name, text]) => (
        <button key={name} aria-pressed={mode === name} onClick={() => pick(name)}>
          {text}
        </button>
      ))}
    </div>
  );
}
