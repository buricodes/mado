import { useEffect, useState } from 'react';
import { mado } from '../mado/bridge';
import type { Found, Kind } from '../mado/types';
import { keep, recall } from './kept';
import { TOPICS } from './topics';

const TYPING_PAUSE = 500;

const keyOf = (words: string, kind: Kind) => `${kind} ${words.toLowerCase()}`;

const underWay = new Map<string, Promise<Found[]>>();

function look(words: string, kind: Kind) {
  const key = keyOf(words, kind);
  const known = recall(key);
  if (known) return Promise.resolve(known);
  const started = underWay.get(key);
  if (started) return started;
  const search = mado
    .search(words, kind)
    .then((list) => {
      if (list.length) keep(key, list);
      return list;
    })
    .finally(() => underWay.delete(key));
  underWay.set(key, search);
  return search;
}

async function getTopicsReady(kind: Kind) {
  for (const [, words] of TOPICS[kind]) await look(words, kind);
}

type Answer = { key: string; list: Found[]; hasFailed?: boolean };

export function useSearch(words: string, kind: Kind, isActive: boolean, isTyping: boolean) {
  const [attempt, setAttempt] = useState(0);
  const [answer, setAnswer] = useState<Answer>();
  const key = keyOf(words, kind);
  const known = recall(key);

  useEffect(() => {
    if (!isActive || known) return;
    let isOld = false;
    const ask = async () => {
      try {
        const list = await look(words, kind);
        if (!isOld) setAnswer({ key, list });
      } catch (problem) {
        console.error(problem);
        if (!isOld) setAnswer({ key, list: [], hasFailed: true });
      }
    };
    const timer = setTimeout(ask, isTyping ? TYPING_PAUSE : 0);
    return () => {
      isOld = true;
      clearTimeout(timer);
    };
  }, [key, isActive, attempt]);

  const found = known ?? (answer?.key === key ? answer.list : undefined);
  const hasAnswer = !!found;
  useEffect(() => {
    if (isActive && hasAnswer && !isTyping) getTopicsReady(kind).catch(console.error);
  }, [kind, isActive, hasAnswer, isTyping]);

  const tryAgain = () => {
    setAnswer(undefined);
    setAttempt(attempt + 1);
  };
  return { found, hasFailed: !known && answer?.key === key && !!answer.hasFailed, tryAgain };
}
