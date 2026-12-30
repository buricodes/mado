const LINES = {
  back: 'M10 3 5 8l5 5',
  forward: 'm6 3 5 5-5 5',
  plus: 'M8 3v10M3 8h10',
  close: 'm4 4 8 8M12 4l-8 8',
  tick: 'm3.5 8.500 3 3 6-7',
  heart: 'M8 13.600S2 10 2 5.900A3.100 3.100 0 0 1 8 4.700a3.100 3.100 0 0 1 6 1.200C14 10 8 13.600 8 13.600Z',
  sound: 'M2 6h2.600L8 3v10L4.600 10H2zM10.500 6a2.800 2.800 0 0 1 0 4M12.400 4a5.600 5.600 0 0 1 0 8',
  quiet: 'M2 6h2.600L8 3v10L4.600 10H2zM10.800 6.200l3.600 3.600M14.400 6.200l-3.600 3.600',
  down: 'M8 3v10M4 9l4 4 4-4',
};
const SHAPES = {
  pause: 'M3.500 2.500h3v11h-3zM9.500 2.500h3v11h-3z',
  play: 'M3.500 2.200v11.600L13.500 8z',
  next: 'M2 3.500v9L8 8zM8 3.500v9L14 8z',
};

export function Icon({
  name,
  size = 16,
  filled,
}: {
  name: keyof typeof LINES | keyof typeof SHAPES;
  size?: number;
  filled?: boolean;
}) {
  const shape = name in SHAPES;
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 16 16"
      fill={shape || filled ? 'currentColor' : 'none'}
      stroke={shape ? 'none' : 'currentColor'}
      strokeWidth="1.8"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      <path d={{ ...LINES, ...SHAPES }[name]} />
    </svg>
  );
}
