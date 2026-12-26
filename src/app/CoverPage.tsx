import { Look } from '../explore/Look';
import { find } from '../mado/library';
import type { View } from '../mado/types';
import { ScreenPage } from '../screens/ScreenPage';
import type { Mode } from '../screens/target';
import { Detail } from '../yours/Detail';
import { Edit } from '../yours/Edit';
import type { AppActions } from './useActions';

export function CoverPage({
  view,
  actions,
  mode,
  lockScreenChanged,
}: {
  view: View;
  actions: AppActions;
  mode: Mode;
  lockScreenChanged: () => void;
}) {
  const { cover, setter, saving } = actions;
  if (!cover) return null;
  const setText = `Set on ${setter.target}`;
  if (cover.page === 'found') {
    const { found } = cover;
    return <Look key={found.id} view={view} found={found} saving={saving} setText={setText} save={actions.saveFound} />;
  }
  if (cover.page === 'edit') {
    const { wallpaper } = cover;
    return (
      <Edit
        key={wallpaper.id}
        view={view}
        wallpaper={wallpaper}
        setText={setText}
        isBusy={actions.isBusy}
        save={actions.save}
      />
    );
  }
  if (cover.page === 'screen') {
    const display = view.displays.find((d) => d.id === cover.display);
    return display ? (
      <ScreenPage
        key={display.id}
        view={view}
        display={display}
        side={mode === 'lock' ? 'lock' : 'desktop'}
        lockScreenChanged={lockScreenChanged}
        close={actions.uncover}
      />
    ) : null;
  }
  const wallpaper = find(view.library, cover.id);
  return wallpaper ? (
    <Detail
      key={wallpaper.id}
      view={view}
      wallpaper={wallpaper}
      isLockScreen={mode === 'lock'}
      setter={setter}
      edit={() => actions.setCover({ page: 'edit', wallpaper })}
      remove={() => actions.remove(wallpaper)}
    />
  ) : null;
}
