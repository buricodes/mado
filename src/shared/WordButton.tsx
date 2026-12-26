import './controls.css';

export function WordButton({ text, onClick }: { text: string; onClick: () => void }) {
  return (
    <button className="value" onClick={onClick}>
      <span key={text}>{text}</span>
    </button>
  );
}
