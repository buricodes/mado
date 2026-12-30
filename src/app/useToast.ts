import { useEffect, useState } from 'react';

export type Toast = { text: string; action?: { text: string; run: () => void } };

const SHORT = 3200;
const LONG = 6000;

export function useToast() {
  const [toast, setToast] = useState<Toast>();
  useEffect(() => {
    if (!toast) return;
    const timer = setTimeout(() => setToast(undefined), toast.action ? LONG : SHORT);
    return () => clearTimeout(timer);
  }, [toast]);
  const say = (text: string, action?: Toast['action']) => setToast({ text, action });
  return { toast, say, clear: () => setToast(undefined) };
}
