import { type ReactNode, useEffect, useRef } from 'react';

type Look = 'shown' | 'behind' | 'off';

const CLASSES: Record<Look, string> = { shown: 'page', behind: 'page back', off: 'page off' };

type PageParts = { name: string; look: Look; usesKeyboard: boolean; children: ReactNode };

export function Page({ name, look, usesKeyboard, children }: PageParts) {
  const page = useRef<HTMLElement>(null);
  const isHidden = look !== 'shown';
  useEffect(() => {
    const { activeElement } = document;
    if (isHidden && activeElement instanceof HTMLElement && page.current?.contains(activeElement)) activeElement.blur();
  }, [isHidden]);
  return (
    <section
      ref={page}
      className={CLASSES[look]}
      aria-label={name}
      aria-hidden={isHidden}
      inert={isHidden && usesKeyboard}
    >
      {children}
    </section>
  );
}
