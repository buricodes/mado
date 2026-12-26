import { useRef, useState } from 'react';
import { link } from '../mado/bridge';
import { MOVEMENTS } from '../mado/library';
import type { View, Wallpaper } from '../mado/types';
import { Moving } from '../shared/Moving';
import { Trim } from './Trim';

const LONGEST_NAME = 40;

export function Edit({
  view,
  wallpaper,
  setText,
  isBusy,
  save,
}: {
  view: View;
  wallpaper: Wallpaper;
  setText: string;
  isBusy: boolean;
  save: (w: Wallpaper, thenSet: boolean) => void;
}) {
  const [draft, setDraft] = useState(wallpaper);
  const isVideo = draft.kind === 'video';
  return (
    <section className="page over-all" aria-label="Get it ready">
      {isVideo ? <Preview view={view} draft={draft} /> : <Moving view={view} wallpaper={draft} isPlaying />}
      <div className="shade" />
      <div className="foot">
        <input
          className="name"
          aria-label="Name"
          placeholder="Give it a name"
          maxLength={LONGEST_NAME}
          value={draft.name}
          onChange={(e) => setDraft({ ...draft, name: e.target.value })}
        />
        {isVideo ? (
          <Trim
            url={link(view, draft.file)}
            start={draft.start}
            end={draft.end}
            change={(start, end) => setDraft((d) => ({ ...d, start, end }))}
          />
        ) : (
          <>
            <p>Give your picture some movement</p>
            <div className="row" role="group" aria-label="Movement">
              {MOVEMENTS.map(([movement, name]) => (
                <button
                  key={movement}
                  className={`word big${draft.movement === movement ? ' on under' : ''}`}
                  aria-pressed={draft.movement === movement}
                  onClick={() => setDraft({ ...draft, movement })}
                >
                  {name}
                </button>
              ))}
            </div>
          </>
        )}
        <div className="row last">
          <button className="soft" disabled={isBusy} onClick={() => save(draft, false)}>
            Just save it
          </button>
          <button className="main" disabled={isBusy} onClick={() => save(draft, true)}>
            {setText}
          </button>
        </div>
      </div>
    </section>
  );
}

function Preview({ view, draft }: { view: View; draft: Wallpaper }) {
  const video = useRef<HTMLVideoElement>(null);
  const loop = () => {
    const v = video.current;
    if (v && draft.end > draft.start && (v.currentTime >= draft.end - 0.04 || v.currentTime < draft.start - 0.3))
      v.currentTime = draft.start;
  };
  return (
    <video
      ref={video}
      className="cover-all"
      src={link(view, draft.file)}
      autoPlay
      loop
      muted
      playsInline
      onTimeUpdate={loop}
    />
  );
}
