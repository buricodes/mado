import { mado } from '../mado/bridge';
import type { Wallpaper } from '../mado/types';
import { Icon } from './Icon';
import type { Setter } from './setter';
import './controls.css';

export function SetButton({ wallpaper, setter }: { wallpaper: Wallpaper; setter: Setter }) {
  const isOn = setter.isOn(wallpaper);
  return (
    <button className={`main${isOn ? ' on' : ''}`} onClick={() => setter.set(wallpaper)}>
      {isOn ? 'On' : 'Set on'} {setter.target}
    </button>
  );
}

export function LikeButton({ wallpaper: { id, liked } }: { wallpaper: Wallpaper }) {
  return (
    <button className="soft heart" aria-pressed={liked} onClick={() => mado.like(id, !liked)}>
      <Icon name="heart" size={18} filled={liked} />
      {liked ? 'Liked' : 'Like'}
    </button>
  );
}
