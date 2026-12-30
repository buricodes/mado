import { getCurrentWindow } from '@tauri-apps/api/window';
import type { ReactNode } from 'react';
import type { View } from '../mado/types';
import { Icon } from '../shared/Icon';
import { type Cover, TABS, type Tab } from './pages';

export function Header({
  system,
  tab,
  cover,
  go,
  uncover,
  update,
}: {
  system: View['system'];
  tab: Tab;
  cover?: Cover;
  go: (tab: Tab) => void;
  uncover: () => void;
  update: ReactNode;
}) {
  const isWelcome = tab === 'welcome';
  const isScreen = cover?.page === 'screen';
  return (
    <header data-tauri-drag-region>
      {cover && (
        <button className="word on leave" onClick={uncover}>
          <Icon name="back" />
          {cover.page === 'edit' ? 'Cancel' : 'Back'}
        </button>
      )}
      {!isWelcome && !isScreen && (
        <nav aria-label="Sections">
          {TABS.map(([name, text]) => (
            <button
              key={name}
              className={`word${tab === name ? ' on' : ''}`}
              aria-current={tab === name ? 'page' : undefined}
              onClick={() => go(name)}
            >
              {text}
            </button>
          ))}
        </nav>
      )}
      <div className="tools">
        {!isWelcome && !cover && update}
        {!isWelcome && (
          <button className="pill" onClick={() => go('add')}>
            <Icon name="plus" />
            Add
          </button>
        )}
        {system !== 'macos' && (
          <button className="round" aria-label="Close window" onClick={() => getCurrentWindow().close()}>
            <Icon name="close" />
          </button>
        )}
      </div>
    </header>
  );
}
