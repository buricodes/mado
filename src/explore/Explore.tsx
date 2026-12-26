import { useState } from 'react';
import type { Found, Kind, View } from '../mado/types';
import { EMPTY_TILES, tileStyle } from '../shared/shapes';
import '../shared/wall.css';
import './explore.css';
import { FoundTile } from './FoundTile';
import type { Saving } from './saving';
import { TOPICS } from './topics';
import { useSearch } from './useSearch';

const KINDS: [Kind, string][] = [
  ['video', 'Videos'],
  ['picture', 'Pictures'],
];
const SOURCES: Record<Kind, string> = {
  video: 'Free videos from NASA.',
  picture: 'Free pictures from Wikimedia Commons and Openverse.',
};

export function Explore({
  view,
  isActive,
  saving,
  open,
  save,
}: {
  view: View;
  isActive: boolean;
  saving?: Saving;
  open: (found: Found) => void;
  save: (found: Found) => void;
}) {
  const [kind, setKind] = useState<Kind>('video');
  const [typed, setTyped] = useState('');
  const [topic, setTopic] = useState(0);
  const words = typed.trim() || TOPICS[kind][topic][1];
  const { result, isLooking, tryAgain } = useSearch(words, kind, isActive, !!typed);
  const isEmpty = result && !result.hasFailed && !result.list.length && !isLooking;
  return (
    <div className="scroll">
      <div className="ask">
        <input
          aria-label="Search free wallpapers"
          placeholder="What do you want to look at?"
          spellCheck={false}
          value={typed}
          onChange={(e) => setTyped(e.target.value)}
        />
        <div className="row">
          <div className="either" role="group" aria-label="Kind">
            {KINDS.map(([name, text]) => (
              <button
                key={name}
                className={`word${name === kind ? ' on' : ''}`}
                aria-pressed={name === kind}
                onClick={() => {
                  setKind(name);
                  setTopic(0);
                }}
              >
                {text}
              </button>
            ))}
          </div>
          {TOPICS[kind].map(([name], n) => (
            <button
              key={name}
              className={`word${!typed && n === topic ? ' on under' : ''}`}
              aria-pressed={!typed && n === topic}
              onClick={() => {
                setTyped('');
                setTopic(n);
              }}
            >
              {name}
            </button>
          ))}
        </div>
        <p>{SOURCES[kind]} Save one and it stays on your computer.</p>
      </div>
      {result?.hasFailed && !isLooking && (
        <div className="empty">
          <p>Mado could not reach the internet, or the library is busy.</p>
          <button className="main" onClick={tryAgain}>
            Try again
          </button>
        </div>
      )}
      {isEmpty && <p className="empty">Nothing here yet. Try a simpler word, like lake.</p>}
      <div className={`wall${isLooking ? ' looking' : ''}`} aria-busy={isLooking}>
        {!result && EMPTY_TILES.map((n) => <div key={n} className="tile" style={tileStyle(n)} />)}
        {result?.list.map((found, n) => (
          <FoundTile key={found.id} view={view} found={found} place={n} saving={saving} open={open} save={save} />
        ))}
      </div>
    </div>
  );
}
