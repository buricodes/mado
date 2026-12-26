import type { Found, View } from '../mado/types';
import { Icon } from '../shared/Icon';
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
        <img
          src={found.preview}
          alt=""
          loading="lazy"
          onError={(e) => {
            e.currentTarget.hidden = true;
          }}
        />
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
