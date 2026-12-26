import { useRef, useState } from 'react';
import { mado } from '../mado/bridge';
import { needsMadoLive } from '../mado/library';
import type { View } from '../mado/types';

export function useSetUp(view: View | undefined) {
  const [isOpen, setOpen] = useState(false);
  const hasAsked = useRef(false);
  const needsClick = !!view && needsMadoLive(view);
  const askOnce = () => {
    if (!needsClick || hasAsked.current) return false;
    hasAsked.current = true;
    setOpen(true);
    return true;
  };
  const allowLockScreen = async () => {
    const settings = view?.library.settings;
    if (settings?.lockScreen === 'leaveAlone') await mado.setSettings({ ...settings, lockScreen: 'moving' });
  };
  return { isOpen, askOnce, allowLockScreen, open: () => setOpen(true), close: () => setOpen(false) };
}
