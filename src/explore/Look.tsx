import { useEffect, useState } from 'react';
import { mado } from '../mado/bridge';
import type { Found, View } from '../mado/types';
import { type Saving, savedText } from './saving';

export function Look({
  view,
  found,
  saving,
  setText,
  save,
}: {
  view: View;
  found: Found;
  saving?: Saving;
  setText: string;
  save: (found: Found, thenSet: boolean) => void;
}) {
  const [video, setVideo] = useState<string>();
  useEffect(() => {
    let isGone = false;
    if (found.kind === 'video')
      mado
        .videoOf(found)
        .then((url) => {
          if (!isGone) setVideo(url);
        })
        .catch(console.error);
    return () => {
      isGone = true;
    };
  }, [found]);
  const text = savedText(view, found, saving),
    isSaving = !!saving;
  return (
    <section className="page over-all" aria-label={found.name}>
      <img className="cover-all" src={found.preview} alt="" />
      {found.kind === 'picture' && <img className="cover-all sharpen" src={found.file} alt="" />}
      {video && <video className="cover-all" src={video} autoPlay loop muted playsInline />}
      <div className="shade" />
      <div className="foot">
        <h1>{found.name}</h1>
        <p>
          {found.kind === 'video' ? 'Video' : 'Picture'}
          {'  ·  '}
          {found.credit}
        </p>
        <div className="row">
          <button className="soft" disabled={isSaving || text === 'Saved'} onClick={() => save(found, false)}>
            {text}
          </button>
          <button className="main" disabled={isSaving} onClick={() => save(found, true)}>
            {setText}
          </button>
        </div>
      </div>
    </section>
  );
}
