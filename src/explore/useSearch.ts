import { useEffect, useRef, useState } from 'react';
import { mado } from '../mado/bridge';
import type { Found, Kind } from '../mado/types';

const TYPING_PAUSE = 500;

type Result = { key: string; list: Found[]; hasFailed?: boolean };

export function useSearch(words: string, kind: Kind, isActive: boolean, isTyping: boolean) {
  const [attempt, setAttempt] = useState(0);
  const [result, setResult] = useState<Result>();
  const known = useRef(new Map<string, Found[]>());
  const key = `${kind} ${words.toLowerCase()}`;

  useEffect(() => {
    if (!isActive) return;
    const before = known.current.get(key);
    if (before) {
      setResult({ key, list: before });
      return;
    }
    let isOld = false;
    const look = async () => {
      try {
        const list = await mado.search(words, kind);
        known.current.set(key, list);
        if (!isOld) setResult({ key, list });
      } catch (problem) {
        console.error(problem);
        if (!isOld) setResult({ key, list: [], hasFailed: true });
      }
    };
    const timer = setTimeout(look, isTyping ? TYPING_PAUSE : 0);
    return () => {
      isOld = true;
      clearTimeout(timer);
    };
  }, [key, isActive, attempt]);

  const tryAgain = () => {
    setResult(undefined);
    setAttempt(attempt + 1);
  };
  return { result, isLooking: result?.key !== key, tryAgain };
}
