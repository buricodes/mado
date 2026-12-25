import { listen } from '@tauri-apps/api/event';
import { getCurrentWebview } from '@tauri-apps/api/webview';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { useCallback, useEffect, useRef, useState } from 'react';
import { repairPictures, store } from './store';
import { Add, DropHint } from './Add';
import { Detail } from './Detail';
import { Dock, fly } from './Dock';
import { Edit } from './Edit';
import { Explore, Look, type Saving } from './Explore';
import { Home } from './Home';
import { Icon } from './Icon';
import { mado, shownOn, useMado, type Found, type Wallpaper } from './mado';
import { SettingsPage } from './SettingsPage';
import { Welcome } from './Welcome';
import { Yours } from './Yours';

const TABS = [['home', 'Home'], ['explore', 'Explore'], ['yours', 'Yours'], ['settings', 'Settings']] as const;
type Tab = (typeof TABS)[number][0] | 'add' | 'welcome';
type Toast = { text: string; undo?: () => void };

export function App() {
  const view = useMado();
  const [tab, setTab] = useState<Tab>('home');
  const [current, setCurrent] = useState<string>();
  const [open, setOpen] = useState<string>();
  const [draft, setDraft] = useState<Wallpaper>();
  const [found, setFound] = useState<Found>();
  const [saving, setSaving] = useState<Saving>();
  const [unticked, setUnticked] = useState<string[]>([]);
  const [isDragging, setDragging] = useState(false);
  const [over, setOver] = useState<string>();
  const [toast, setToast] = useState<Toast>();
  const [isBusy, setBusy] = useState(false);

  useEffect(() => { if (!view) return; if (!view.library.welcomed) setTab('welcome'); repairPictures(view); }, [view === undefined]);
  useEffect(() => {
    if (!toast) return;
    const timer = setTimeout(() => setToast(undefined), toast.undo ? 6000 : 3200);
    return () => clearTimeout(timer);
  }, [toast]);

  const ticked = view?.displays.filter((d) => !unticked.includes(d.id)) ?? [];
  const where = ticked.length === 1 ? ticked[0].name : ticked.length === view?.displays.length ? 'all displays' : `${ticked.length} displays`;

  const put = useCallback(async (wallpaper: Wallpaper, displays: string[]) => {
    if (!view) return;
    await fly(view, wallpaper, displays);
    await mado.put(displays, wallpaper.id);
  }, [view]);

  const bringIn = useCallback(async (paths: string[], display?: string) => {
    if (!view || !paths.length) return;
    setBusy(true);
    try {
      const { wallpapers, refused } = await mado.bringIn(paths);
      const not = refused.length ? `${refused.length} could not be used` : '';
      if (!wallpapers.length) { setToast({ text: refused.length === 1 ? `Mado can't play ${refused[0]}. Try MP4, MOV, JPG or PNG` : 'Mado found no videos or pictures there' }); return; }
      if (wallpapers.length === 1 && !display) { setOpen(undefined); setFound(undefined); setDraft(wallpapers[0]); return; }
      let last: Wallpaper | undefined;
      for (const wallpaper of wallpapers) last = await store(view, wallpaper);
      if (display && last) { await mado.put([display], last.id); setToast({ text: `${last.name} is on ${view.displays.find((d) => d.id === display)?.name}` }); return; }
      setTab('yours');
      setToast({ text: [`${wallpapers.length} added`, not].filter(Boolean).join(', ') });
    } catch (problem) {
      console.error(problem);
      setToast({ text: 'Mado could not read that file' });
    } finally {
      setBusy(false);
    }
  }, [view]);

  useEffect(() => {
    const stop = listen<number>('fetching', (event) => setSaving((now) => now && { ...now, part: event.payload }));
    return () => { stop.then((off) => off()); };
  }, []);

  const latest = useRef(bringIn);
  latest.current = bringIn;
  useEffect(() => {
    const under = (at: { x: number; y: number }) => document.elementFromPoint(at.x / devicePixelRatio, at.y / devicePixelRatio)?.closest<HTMLElement>('[data-display]')?.dataset.display;
    const stop = getCurrentWebview().onDragDropEvent(({ payload }) => {
      if (payload.type === 'leave') { setDragging(false); setOver(undefined); return; }
      setOver(under(payload.position));
      if (payload.type !== 'drop') { setDragging(true); return; }
      setDragging(false);
      latest.current(payload.paths, under(payload.position));
      setOver(undefined);
    });
    return () => { stop.then((off) => off()); };
  }, []);

  if (!view) return null;
  const { wallpapers } = view.library;
  const shown = wallpapers.find((w) => w.id === current) ?? shownOn(view, view.displays[0]?.id ?? '') ?? wallpapers[0];
  const detail = wallpapers.find((w) => w.id === open);
  const isOn = (w: Wallpaper) => ticked.every((d) => shownOn(view, d.id)?.id === w.id);
  const actions = {
    label: (w: Wallpaper) => (isOn(w) ? 'On ' : 'Set on ') + where,
    isOn,
    set: (w: Wallpaper) => put(w, ticked.map((d) => d.id)),
    like: (w: Wallpaper) => mado.like(w.id, !w.liked),
    open: (w: Wallpaper) => setOpen(w.id),
  };

  const uncover = () => { setOpen(undefined); setDraft(undefined); setFound(undefined); };
  const go = (next: Tab) => { setTab(next); uncover(); };
  const remove = async (w: Wallpaper) => {
    if (wallpapers.length === 1) { setToast({ text: 'Keep at least one wallpaper' }); return; }
    const displays = view.displays.filter((d) => shownOn(view, d.id)?.id === w.id).map((d) => d.id);
    setOpen(undefined);
    await mado.remove(w.id);
    setToast({ text: `${w.name} removed`, undo: async () => { setToast(undefined); await mado.keep(w); if (displays.length) await mado.put(displays, w.id); } });
  };
  const save = async (w: Wallpaper, thenSet: boolean) => {
    setBusy(true);
    try {
      const saved = await store(view, w);
      setDraft(undefined);
      setCurrent(saved.id);
      setTab(thenSet ? 'home' : 'yours');
      if (thenSet) await put(saved, ticked.map((d) => d.id)); else setToast({ text: `${saved.name} is in Yours` });
    } catch (problem) {
      console.error(problem);
      setToast({ text: 'Mado could not save that. Please try again' });
    } finally {
      setBusy(false);
    }
  };
  const saveFound = async (from: Found, thenSet = false) => {
    if (saving) { setToast({ text: 'One at a time. The last one is still saving' }); return; }
    setSaving({ id: from.id, part: 0 });
    try {
      const saved = wallpapers.find((w) => w.id === from.id) ?? await store(view, await mado.fetch(from));
      if (thenSet) await put(saved, ticked.map((d) => d.id));
      setToast({ text: `${saved.name} is ${thenSet ? 'on ' + where : 'in Yours'}` });
    } catch (problem) {
      console.error(problem);
      setToast({ text: 'That one could not be saved. Please try again' });
    } finally {
      setSaving(undefined);
    }
  };
  const isCovered = !!detail || !!draft || !!found;
  const page = (name: Tab) => 'page' + (tab !== name ? ' off' : isCovered ? ' back' : '');

  return (
    <main className={`app ${view.system}`}>
      <section className={page('home')} aria-label="Home" inert={tab !== 'home' || isCovered}>{shown && <Home view={view} current={shown} isActive={tab === 'home' && !isCovered} choose={(w) => setCurrent(w.id)} actions={actions} />}</section>
      <section className={page('explore')} aria-label="Explore" inert={tab !== 'explore' || isCovered}><Explore view={view} isActive={tab === 'explore'} saving={saving} open={setFound} save={saveFound} /></section>
      <section className={page('yours')} aria-label="Yours" inert={tab !== 'yours' || isCovered}><Yours view={view} actions={actions} add={() => go('add')} /></section>
      <section className={page('settings')} aria-label="Settings" inert={tab !== 'settings' || isCovered}><SettingsPage view={view} /></section>
      <section className={page('add')} aria-label="Add your own" inert={tab !== 'add' || isCovered}><Add bringIn={bringIn} isBusy={isBusy} /></section>
      <section className={page('welcome')} aria-label="Welcome" inert={tab !== 'welcome' || isCovered}><Welcome view={view} add={() => go('add')} pick={(w) => { setCurrent(w.id); setTab('home'); put(w, view.displays.map((d) => d.id)); }} /></section>
      {detail && <Detail key={detail.id} view={view} wallpaper={detail} actions={actions} edit={() => { setOpen(undefined); setDraft(detail); }} remove={() => remove(detail)} />}
      {found && <Look key={found.id} view={view} found={found} saving={saving} setText={'Set on ' + where} save={saveFound} />}
      {draft && <Edit key={draft.id} view={view} wallpaper={draft} setText={'Set on ' + where} isBusy={isBusy} save={save} />}

      <header data-tauri-drag-region>
        {isCovered && <button className="word on leave" onClick={uncover}><Icon name="back" />{draft ? 'Cancel' : 'Back'}</button>}
        {tab !== 'welcome' && <nav aria-label="Sections">{TABS.map(([name, text]) => <button key={name} className={'word' + (tab === name ? ' on' : '')} aria-current={tab === name ? 'page' : undefined} onClick={() => go(name)}>{text}</button>)}</nav>}
        <div className="tools">
          {tab !== 'welcome' && <button className="pill" onClick={() => go('add')}><Icon name="plus" />Add</button>}
          {view.system !== 'macos' && <button className="round" aria-label="Close window" onClick={() => getCurrentWindow().close()}><Icon name="close" /></button>}
        </div>
      </header>

      <DropHint isOn={isDragging} display={view.displays.find((d) => d.id === over)?.name} />
      <Dock view={view} unticked={unticked} over={isDragging ? over : undefined} isDragging={isDragging} where={where} toggle={(id) => setUnticked((list) => (list.includes(id) ? list.filter((d) => d !== id) : ticked.length > 1 ? [...list, id] : list))}
        next={() => { const place = wallpapers.findIndex((w) => w.id === shownOn(view, ticked[0].id)?.id), w = wallpapers[(place + 1) % wallpapers.length]; setCurrent(w.id); put(w, ticked.map((d) => d.id)); }} />
      {toast && <div className="toast" key={toast.text} role="status">{toast.text}{toast.undo && <button onClick={toast.undo}>Undo</button>}</div>}
    </main>
  );
}

export type Actions = { label: (w: Wallpaper) => string; isOn: (w: Wallpaper) => boolean; set: (w: Wallpaper) => void; like: (w: Wallpaper) => void; open: (w: Wallpaper) => void };
