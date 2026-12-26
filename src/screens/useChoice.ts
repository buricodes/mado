import { useState } from 'react';
import type { View } from '../mado/types';
import { describeTarget, type Mode } from './target';

export type Choice = {
  mode: Mode;
  ticked: string[];
  target: string;
  setMode: (mode: Mode) => void;
  toggle: (display: string) => void;
  tickAll: () => void;
};

export function useChoice(view: View | undefined): Choice {
  const [mode, setMode] = useState<Mode>('desktop');
  const [unticked, setUnticked] = useState<string[]>([]);
  const displays = view?.displays ?? [];
  const kept = displays.filter((d) => !unticked.includes(d.id));
  const chosen = kept.length ? kept : displays;
  const names = chosen.map((d) => d.name);
  const toggle = (id: string) =>
    setUnticked((before) => {
      if (before.includes(id)) return before.filter((d) => d !== id);
      const isLast = displays.every((d) => d.id === id || before.includes(d.id));
      return isLast ? before : [...before, id];
    });
  return {
    mode,
    ticked: chosen.map((d) => d.id),
    target: names.length ? describeTarget(names, displays.length, mode) : 'your display',
    setMode,
    toggle,
    tickAll: () => setUnticked([]),
  };
}
