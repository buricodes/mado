import { useEffect, useRef, useState } from 'react';
import { Icon } from './Icon';
import { mado, type Found, type View } from './mado';
import { SHAPES } from './Yours';

const TOPICS: Record<Found['kind'], [string, string][]> = {
  video: [['Earth', 'earth views'], ['Sun', 'solar flare'], ['Storms', 'hurricane from space'], ['Jupiter', 'jupiter']],
  // Commons keeps thousands of free Unsplash photos. Without that word, old paintings come first.
  picture: [['Nature', 'mountain lake unsplash'], ['Winter', 'snow forest unsplash'], ['Space', 'milky way unsplash'], ['City', 'city night unsplash'], ['Calm', 'sunset sea unsplash']],
};
const TYPING_PAUSE = 500;

export type Saving = { id: string; part: number };

export const savedText = (view: View, found: Found, saving?: Saving) => {
  if (saving?.id === found.id) return saving.part ? `Saving ${Math.round(saving.part * 100)}%` : 'Saving';
  return view.library.wallpapers.some((w) => w.id === found.id) ? 'Saved' : 'Save';
};

/** Search free wallpapers online. Nothing is asked for until this section is opened. */
export function Explore({ view, isActive, saving, open, save }: { view: View; isActive: boolean; saving?: Saving; open: (found: Found) => void; save: (found: Found) => void }) {
  const [kind, setKind] = useState<Found['kind']>('video');
  const [typed, setTyped] = useState('');
  const [topic, setTopic] = useState(0);
  const [attempt, setAttempt] = useState(0);
  const [result, setResult] = useState<{ key: string; list: Found[]; hasFailed?: boolean }>();
  const known = useRef(new Map<string, Found[]>());
  const words = typed.trim() || TOPICS[kind][topic][1];
  const key = `${kind} ${words.toLowerCase()}`;

  useEffect(() => {
    if (!isActive) return;
    const before = known.current.get(key);
    if (before) { setResult({ key, list: before }); return; }
    let isOld = false;
    const timer = setTimeout(async () => {
      try {
        const list = await mado.search(words, kind);
        known.current.set(key, list);
        if (!isOld) setResult({ key, list });
      } catch (problem) {
        console.error(problem);
        if (!isOld) setResult({ key, list: [], hasFailed: true });
      }
    }, typed ? TYPING_PAUSE : 0);
    return () => { isOld = true; clearTimeout(timer); };
  }, [key, isActive, attempt]);

  const isLooking = result?.key !== key;
  const choose = (next: Found['kind']) => { setKind(next); setTopic(0); };
  return (
    <div className="scroll">
      <div className="ask">
        <input aria-label="Search free wallpapers" placeholder="What do you want to look at?" spellCheck={false} value={typed} onChange={(e) => setTyped(e.target.value)} />
        <div className="row">
          <div className="either" role="group" aria-label="Kind">{(['video', 'picture'] as const).map((k) => <button key={k} className={'word' + (k === kind ? ' on' : '')} aria-pressed={k === kind} onClick={() => choose(k)}>{k === 'video' ? 'Videos' : 'Pictures'}</button>)}</div>
          {TOPICS[kind].map(([name], n) => <button key={name} className={'word' + (!typed && n === topic ? ' on under' : '')} aria-pressed={!typed && n === topic} onClick={() => { setTyped(''); setTopic(n); }}>{name}</button>)}
        </div>
        <p>{kind === 'video' ? 'Free videos from NASA.' : 'Free pictures from Wikimedia Commons and Openverse.'} Save one and it stays on your computer.</p>
      </div>
      {result?.hasFailed && !isLooking && <div className="empty"><p>Mado could not reach the internet, or the library is busy.</p><button className="main" onClick={() => { setResult(undefined); setAttempt(attempt + 1); }}>Try again</button></div>}
      {result && !result.hasFailed && !result.list.length && !isLooking && <p className="empty">Nothing here yet. Try a simpler word, like lake.</p>}
      <div className={'wall' + (isLooking ? ' looking' : '')} aria-busy={isLooking}>
        {!result && SHAPES.map((shape, n) => <div key={n} className="tile" style={{ '--shape': shape, '--n': n } as React.CSSProperties} />)}
        {result?.list.map((found, n) => {
          const text = savedText(view, found, saving);
          return (
            <div key={found.id} className="tile" style={{ '--shape': SHAPES[n % SHAPES.length], '--n': Math.min(n, 9) } as React.CSSProperties}>
              <button className="whole" aria-label={found.name} onClick={() => open(found)}><img src={found.preview} alt="" loading="lazy" onError={(e) => { e.currentTarget.hidden = true; }} /><span><b>{found.name}</b><i>{found.credit}</i></span></button>
              <button className="save" disabled={text !== 'Save'} aria-label={`${text} ${found.name}`} onClick={() => save(found)}>{text === 'Saved' && <Icon name="tick" size={14} />}{text}</button>
            </div>
          );
        })}
      </div>
    </div>
  );
}

/** One find, full size, before it is saved. Videos play straight from the internet here. */
export function Look({ view, found, saving, setText, save }: { view: View; found: Found; saving?: Saving; setText: string; save: (found: Found, thenSet: boolean) => void }) {
  const [video, setVideo] = useState<string>();
  useEffect(() => {
    let isGone = false;
    if (found.kind === 'video') mado.videoOf(found).then((url) => { if (!isGone) setVideo(url); }).catch(console.error);
    return () => { isGone = true; };
  }, [found]);
  const text = savedText(view, found, saving), isSaving = !!saving;
  return (
    <section className="page over-all" aria-label={found.name}>
      <img className="cover-all" src={found.preview} alt="" />
      {found.kind === 'picture' && <img className="cover-all sharpen" src={found.file} alt="" />}
      {video && <video className="cover-all" src={video} autoPlay loop muted playsInline />}
      <div className="shade" />
      <div className="foot">
        <h1>{found.name}</h1>
        <p>{found.kind === 'video' ? 'Video' : 'Picture'}{'  ·  '}{found.credit}</p>
        <div className="row"><button className="soft" disabled={isSaving || text === 'Saved'} onClick={() => save(found, false)}>{text}</button><button className="main" disabled={isSaving} onClick={() => save(found, true)}>{setText}</button></div>
      </div>
    </section>
  );
}
