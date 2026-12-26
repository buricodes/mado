import type { Toast } from './useToast';

export function ToastMessage({ toast, clear }: { toast?: Toast; clear: () => void }) {
  if (!toast) return null;
  const { text, action } = toast;
  return (
    <div className="toast" key={text} role="status">
      {text}
      {action && (
        <button
          onClick={() => {
            clear();
            action.run();
          }}
        >
          {action.text}
        </button>
      )}
    </div>
  );
}
