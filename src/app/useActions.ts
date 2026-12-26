import { useState } from 'react';
import { useAdding } from '../add/useAdding';
import { useSaving } from '../explore/useSaving';
import type { useSetUp } from '../lockscreen/useSetUp';
import { mado } from '../mado/bridge';
import { shownOn } from '../mado/library';
import type { Found, View, Wallpaper } from '../mado/types';
import { fly } from '../screens/fly';
import { describeTarget, isOnAll, sidesOf } from '../screens/target';
import type { Choice } from '../screens/useChoice';
import type { Cover, Tab } from './pages';
import type { useToast } from './useToast';

type Parts = {
  choice: Choice;
  setUp: ReturnType<typeof useSetUp>;
  say: ReturnType<typeof useToast>['say'];
};

export function useActions(view: View | undefined, { choice, setUp, say }: Parts) {
  const [tab, setTab] = useState<Tab>('home');
  const [cover, setCover] = useState<Cover>();
  const [current, setCurrent] = useState<string>();
  const uncover = () => setCover(undefined);
  const go = (next: Tab) => {
    setTab(next);
    uncover();
  };

  const put = async (wallpaper: Wallpaper, displays: string[]) => {
    if (!view) return;
    const sides = sidesOf(choice.mode);
    if (sides.includes('lock')) await setUp.allowLockScreen();
    await fly(view, wallpaper, displays);
    await mado.put(displays, sides, wallpaper.id);
    if (!sides.includes('lock') || setUp.askOnce()) return;
    const names = view.displays.filter((d) => displays.includes(d.id)).map((d) => d.name);
    const lockNow = { text: 'Lock now', run: () => mado.lockNow() };
    say(`${wallpaper.name} is on ${describeTarget(names, view.displays.length, choice.mode)}`, lockNow);
  };
  const putOnTicked = (wallpaper: Wallpaper) => put(wallpaper, choice.ticked);

  const adding = useAdding(view, {
    say,
    put,
    edit: (wallpaper) => setCover({ page: 'edit', wallpaper }),
    showAdded: () => go('yours'),
  });
  const { saving, saveFound } = useSaving(view, say);

  const keep = (thenSet: boolean) => async (saved: Wallpaper) => {
    if (thenSet) return putOnTicked(saved);
    say(`${saved.name} is in Yours`);
  };
  const save = (wallpaper: Wallpaper, thenSet: boolean) =>
    adding.save(wallpaper, async (saved) => {
      setCurrent(saved.id);
      go(thenSet ? 'home' : 'yours');
      await keep(thenSet)(saved);
    });

  const remove = async (wallpaper: Wallpaper) => {
    if (!view) return;
    if (view.library.wallpapers.length === 1) return say('Keep at least one wallpaper');
    const { showing, lock } = view.library;
    uncover();
    await mado.remove(wallpaper.id);
    say(`${wallpaper.name} removed`, {
      text: 'Undo',
      run: async () => {
        await mado.keep(wallpaper);
        const uses = (spot?: { wallpaper: string; night: string | null }) =>
          spot && (spot.wallpaper === wallpaper.id || spot.night === wallpaper.id);
        for (const { id } of view.displays) {
          if (uses(showing[id])) await mado.adjust(id, 'desktop', showing[id]);
          if (uses(lock[id])) await mado.adjust(id, 'lock', lock[id]);
        }
      },
    });
  };

  const next = () => {
    if (!view) return;
    const list = view.library.wallpapers;
    const [side] = sidesOf(choice.mode);
    const shown = shownOn(view, choice.ticked[0], side);
    const following = list[(list.findIndex((w) => w.id === shown?.id) + 1) % list.length];
    setCurrent(following.id);
    putOnTicked(following);
  };

  const openScreen = (display: string) => {
    if (choice.mode === 'both') choice.setMode('desktop');
    setCover({ page: 'screen', display });
  };

  return {
    tab,
    cover,
    current,
    saving,
    isBusy: adding.isBusy,
    go,
    uncover,
    setCover,
    choose: (w: Wallpaper) => setCurrent(w.id),
    setter: {
      target: choice.target,
      isOn: (w: Wallpaper) => !!view && isOnAll(view, w, choice.ticked, choice.mode),
      set: putOnTicked,
    },
    bringIn: adding.bringIn,
    save,
    saveFound: (found: Found, thenSet = false) => saveFound(found, keep(thenSet)),
    remove,
    next,
    openScreen,
    start: (w: Wallpaper) => {
      setCurrent(w.id);
      go('home');
      if (view)
        put(
          w,
          view.displays.map((d) => d.id),
        );
    },
  };
}

export type AppActions = ReturnType<typeof useActions>;
