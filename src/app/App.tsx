import { type ReactNode, useEffect } from 'react';
import { Add, DropHint } from '../add/Add';
import { Explore } from '../explore/Explore';
import { Home } from '../home/Home';
import { SetUp } from '../lockscreen/SetUp';
import { useSetUp } from '../lockscreen/useSetUp';
import { mado, useMado } from '../mado/bridge';
import { find, shownOn } from '../mado/library';
import type { View, Wallpaper } from '../mado/types';
import { repairPictures } from '../media/store';
import { Dock } from '../screens/Dock';
import { useChoice } from '../screens/useChoice';
import { SettingsPage } from '../settings/SettingsPage';
import { UpdateButton } from '../update/UpdateButton';
import { useUpdate } from '../update/useUpdate';
import { Welcome } from '../welcome/Welcome';
import { Yours } from '../yours/Yours';
import { CoverPage } from './CoverPage';
import { Header } from './Header';
import { Page } from './Page';
import type { Tab } from './pages';
import { ToastMessage } from './ToastMessage';
import { type AppActions, useActions } from './useActions';
import { useDrops } from './useDrops';
import { useKeyboard } from './useKeyboard';
import { useToast } from './useToast';

const NAMES: Record<Tab, string> = {
  home: 'Home',
  explore: 'Explore',
  yours: 'Yours',
  settings: 'Settings',
  add: 'Add your own',
  welcome: 'Welcome',
};

type SectionParts = { view: View; actions: AppActions; setUp: () => void; lookForUpdate: () => void };

function Sections({ view, actions, setUp, lookForUpdate }: SectionParts) {
  const usesKeyboard = useKeyboard();
  const { tab, cover } = actions;
  const { library, displays } = view;
  const current = find(library, actions.current) ?? shownOn(view, displays[0]?.id ?? '') ?? library.wallpapers[0];
  const look = (w: Wallpaper) => actions.setCover({ page: 'wallpaper', id: w.id });
  const add = () => actions.go('add');
  const isActive = (name: Tab) => tab === name && !cover;
  const pages: Record<Tab, ReactNode> = {
    home: current && (
      <Home
        view={view}
        current={current}
        isActive={isActive('home')}
        choose={actions.choose}
        open={look}
        setter={actions.setter}
      />
    ),
    explore: (
      <Explore
        view={view}
        isActive={tab === 'explore'}
        saving={actions.saving}
        open={(found) => actions.setCover({ page: 'found', found })}
        save={actions.saveFound}
      />
    ),
    yours: <Yours view={view} open={look} add={add} />,
    settings: <SettingsPage view={view} setUpLockScreen={setUp} lookForUpdate={lookForUpdate} />,
    add: <Add bringIn={actions.bringIn} isBusy={actions.isBusy} />,
    welcome: <Welcome view={view} add={add} pick={actions.start} />,
  };
  const lookOf = (name: Tab) => {
    if (tab !== name) return 'off';
    return cover ? 'behind' : 'shown';
  };
  return (Object.keys(pages) as Tab[]).map((name) => (
    <Page key={name} name={NAMES[name]} look={lookOf(name)} usesKeyboard={usesKeyboard}>
      {pages[name]}
    </Page>
  ));
}

export function App() {
  const view = useMado();
  const { toast, say, clear } = useToast();
  const choice = useChoice(view);
  const setUp = useSetUp(view);
  const actions = useActions(view, { choice, setUp, say });
  const { isDragging, under } = useDrops(actions.bringIn);
  const update = useUpdate(say);
  const isReady = !!view;

  useEffect(() => {
    if (!view) return;
    if (!view.library.welcomed) actions.go('welcome');
    repairPictures(view);
  }, [isReady]);

  if (!view) return null;
  const { cover } = actions;
  const [first] = view.displays;
  const onLockScreen = first && shownOn(view, first.id, 'lock');
  const finishSetUp = () => {
    setUp.close();
    say('Your Lock Screen is ready', { text: 'Lock now', run: () => mado.lockNow() });
  };
  return (
    <main className={`app ${view.system}`}>
      <Sections view={view} actions={actions} setUp={setUp.open} lookForUpdate={update.look} />
      <CoverPage view={view} actions={actions} mode={choice.mode} lockScreenChanged={setUp.askOnce} />
      <Header
        system={view.system}
        tab={actions.tab}
        cover={cover}
        go={actions.go}
        uncover={actions.uncover}
        update={<UpdateButton view={view} part={update.part} />}
      />
      <DropHint isOn={isDragging} display={view.displays.find((d) => d.id === under)?.name} />
      <Dock
        view={view}
        choice={choice}
        openDisplay={cover?.page === 'screen' ? cover.display : undefined}
        under={under}
        isDragging={isDragging}
        openScreen={actions.openScreen}
        next={actions.next}
      />
      {setUp.isOpen && onLockScreen && (
        <SetUp view={view} wallpaper={onLockScreen} close={setUp.close} finish={finishSetUp} />
      )}
      <ToastMessage toast={toast} clear={clear} />
    </main>
  );
}
