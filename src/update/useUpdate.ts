import { listen } from '@tauri-apps/api/event';
import { useEffect, useRef, useState } from 'react';
import { mado } from '../mado/bridge';
import type { Say } from '../shared/say';

export function useUpdate(say: Say) {
  const [part, setPart] = useState(0);
  const latest = useRef(say);
  latest.current = say;
  useEffect(() => {
    const stops = [
      listen<number>('updating', ({ payload }) => setPart(payload)),
      listen('updateFailed', () => {
        setPart(0);
        latest.current('Mado could not update', { text: 'Download it instead', run: () => mado.openDownloadPage() });
      }),
    ];
    return () => {
      for (const stop of stops) stop.then((off) => off());
    };
  }, []);
  const look = async () => {
    try {
      if (!(await mado.lookForUpdate())) say('You have the newest Mado');
    } catch (problem) {
      console.error(problem);
      say('Mado could not look for updates. Check your connection and try again');
    }
  };
  return { part, look };
}
