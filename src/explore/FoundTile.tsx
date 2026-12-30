import type { Found, View } from '../mado/types';
import { Icon } from '../shared/Icon';
import { Picture } from '../shared/Picture';
import { tileStyle } from '../shared/shapes';
import { type Saving, savedText } from './saving';

export function FoundTile({
  view,
  found,
  place,
  saving,
  open,
  save,
}: {
  view: View;
  found: Found;
  place: number;
  saving?: Saving;
  open: (found: Found) => void;
  save: (found: Found) => void;
}) {
  const text = savedText(view, found, saving);
  return (
    <div className="tile" style={tileStyle(place)}>
      <button className="whole" aria-label={found.name} onClick={() => open(found)}>
        <Picture src={found.preview} />
        <span>
          <b>{found.name}</b>
          <i>{found.credit}</i>
        </span>
      </button>
      <button
        className="save"
        disabled={text !== 'Save'}
        aria-label={`${text} ${found.name}`}
        onClick={() => save(found)}
      >
        {text === 'Saved' && <Icon name="tick" size={14} />}
        {text}
      </button>
    </div>
  );
}
