import { type SyntheticEvent, useState } from 'react';
import './picture.css';

export function Picture({ src }: { src: string }) {
  const [look, setLook] = useState<'loading' | 'ready' | 'missing'>('loading');
  const showOnceDrawn = ({ currentTarget }: SyntheticEvent<HTMLImageElement>) =>
    currentTarget.decode().then(
      () => setLook('ready'),
      () => setLook('missing'),
    );
  return (
    <img
      className={`picture ${look}`}
      src={src}
      alt=""
      loading="lazy"
      onLoad={showOnceDrawn}
      onError={() => setLook('missing')}
    />
  );
}
