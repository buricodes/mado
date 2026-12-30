import { useEffect, useState } from 'react';

export function useKeyboard() {
  const [usesKeyboard, setUsesKeyboard] = useState(false);
  useEffect(() => {
    const notice = (e: KeyboardEvent) => {
      if (e.key === 'Tab') setUsesKeyboard(true);
    };
    addEventListener('keydown', notice, true);
    return () => removeEventListener('keydown', notice, true);
  }, []);
  return usesKeyboard;
}
