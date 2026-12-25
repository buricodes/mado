import { useEffect, useRef, useState } from 'react';
import { link, MOVEMENTS, type View, type Wallpaper } from './mado';
import { filmstrip } from './media';
import { Moving } from './Moving';

const FRAMES = 10;
const SHORTEST = 1;
const LONGEST_NAME = 40;

/** Name a new wallpaper, then trim the video or give the picture some movement. */
export function Edit({ view, wallpaper, setText, isBusy, save }: { view: View; wallpaper: Wallpaper; setText: string; isBusy: boolean; save: (w: Wallpaper, thenSet: boolean) => void }) {
  const [draft, setDraft] = useState(wallpaper);
  const isVideo = draft.kind === 'video';
  return (
    <section className="page over-all" aria-label="Get it ready">
      {isVideo ? <Preview view={view} draft={draft} /> : <Moving view={view} wallpaper={draft} isPlaying />}
      <div className="shade" />
      <div className="foot">
        <input className="name" aria-label="Name" placeholder="Give it a name" maxLength={LONGEST_NAME} value={draft.name} onChange={(e) => setDraft({ ...draft, name: e.target.value })} />
        {isVideo ? <Trim url={link(view, draft.file)} start={draft.start} end={draft.end} change={(start, end) => setDraft((d) => ({ ...d, start, end }))} /> : (
          <>
            <p>Give your picture some movement</p>
            <div className="row" role="group" aria-label="Movement">{MOVEMENTS.map(([movement, name]) => <button key={movement} className={'word big' + (draft.movement === movement ? ' on under' : '')} aria-pressed={draft.movement === movement} onClick={() => setDraft({ ...draft, movement })}>{name}</button>)}</div>
          </>
        )}
        <div className="row last"><button className="soft" disabled={isBusy} onClick={() => save(draft, false)}>Just save it</button><button className="main" disabled={isBusy} onClick={() => save(draft, true)}>{setText}</button></div>
      </div>
    </section>
  );
}

function Preview({ view, draft }: { view: View; draft: Wallpaper }) {
  const video = useRef<HTMLVideoElement>(null);
  const loop = () => { const v = video.current; if (v && draft.end > draft.start && (v.currentTime >= draft.end - 0.04 || v.currentTime < draft.start - 0.3)) v.currentTime = draft.start; };
  return <video ref={video} className="cover-all" src={link(view, draft.file)} autoPlay loop muted playsInline onTimeUpdate={loop} />;
}

function Trim({ url, start, end, change }: { url: string; start: number; end: number; change: (start: number, end: number) => void }) {
  const [film, setFilm] = useState<Awaited<ReturnType<typeof filmstrip>>>();
  const [hasFailed, setFailed] = useState(false);
  const bar = useRef<HTMLDivElement>(null);
  const hand = useRef<'start' | 'end'>(null);
  useEffect(() => {
    let strip: string[] = [], isGone = false;
    filmstrip(url, FRAMES).then((made) => { strip = made.strip; if (isGone) return; setFilm(made); if (end <= start && made.part.end) change(made.part.start, made.part.end); }).catch((problem) => { console.error(problem); if (!isGone) setFailed(true); });
    return () => { isGone = true; strip.forEach(URL.revokeObjectURL); };
  }, [url]);
  if (hasFailed) return <p>The whole video will repeat.</p>;
  if (!film) return <><p>Reading your video</p><div className="film" /></>;

  const length = film.length, last = end > start ? end : length, gap = Math.min(SHORTEST, length);
  const tidy = (seconds: number) => Math.round(seconds * 10) / 10;
  const moveHand = (which: 'start' | 'end', to: number) => {
    if (which === 'start') change(tidy(Math.max(0, Math.min(to, last - gap))), last);
    else change(start, Math.min(length, tidy(Math.max(to, start + gap))));
  };
  const timeAt = (e: React.PointerEvent) => { const box = bar.current!.getBoundingClientRect(); return Math.max(0, Math.min(1, (e.clientX - box.x) / box.width)) * length; };
  const nudge = (which: 'start' | 'end') => (e: React.KeyboardEvent) => {
    const by = { ArrowRight: 0.1, ArrowUp: 0.1, ArrowLeft: -0.1, ArrowDown: -0.1 }[e.key];
    if (!by) return;
    e.preventDefault();
    moveHand(which, (which === 'start' ? start : last) + by);
  };
  const percent = (seconds: number) => `${(seconds / length) * 100}%`;
  const handle = (which: 'start' | 'end', at: number) => <button className={`hand ${which}`} role="slider" aria-label={`${which === 'start' ? 'Start' : 'End'} of the loop`} aria-valuemin={0} aria-valuemax={tidy(length)} aria-valuenow={tidy(at)} onKeyDown={nudge(which)} />;
  return (
    <>
      <p>{tidy(last - start) === tidy(length) ? `The whole video repeats, ${tidy(length)} seconds` : `Repeats ${tidy(last - start)} of ${tidy(length)} seconds`}</p>
      <div ref={bar} className="film" onPointerDown={(e) => { const at = timeAt(e); hand.current = Math.abs(at - start) < Math.abs(at - last) ? 'start' : 'end'; e.currentTarget.setPointerCapture(e.pointerId); moveHand(hand.current, at); }} onPointerMove={(e) => { if (hand.current) moveHand(hand.current, timeAt(e)); }} onPointerUp={() => { hand.current = null; }} onPointerCancel={() => { hand.current = null; }}>
        <div className="frames">{film.strip.map((src) => <img key={src} src={src} alt="" draggable={false} />)}</div>
        <div className="dim" style={{ left: 0, width: percent(start) }} /><div className="dim" style={{ right: 0, width: percent(length - last) }} />
        <div className="part" style={{ left: percent(start), right: percent(length - last) }}>{handle('start', start)}{handle('end', last)}</div>
      </div>
      <p className="tip">{film.part.end > 0 && start === film.part.start && last === film.part.end ? 'Black at the ends is left out. ' : ''}Drag the ends to choose the part that repeats</p>
    </>
  );
}
