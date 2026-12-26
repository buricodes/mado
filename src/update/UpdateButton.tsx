import { mado } from '../mado/bridge';
import type { View } from '../mado/types';
import './update.css';

export function UpdateButton({ view, part }: { view: View; part: number }) {
  if (!view.newVersion) return null;
  if (view.isUpdating)
    return (
      <span className="pill updating" role="status">
        Updating {Math.round(part * 100)}%
      </span>
    );
  return (
    <button className="pill update" title={`Mado ${view.newVersion} is ready`} onClick={() => mado.installUpdate()}>
      Update
    </button>
  );
}
