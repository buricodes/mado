export type Movement = 'still' | 'drift' | 'snow' | 'rain' | 'mist' | 'stars';
export type Kind = 'video' | 'picture';
export type Side = 'desktop' | 'lock';
export type Plan = 'always' | 'halfHour' | 'hour' | 'day' | 'dayAndNight';
export type Pool = 'all' | 'liked' | 'own';

export type Wallpaper = {
  id: string;
  name: string;
  kind: Kind;
  origin: 'starter' | 'saved' | 'own';
  file: string;
  still: string;
  thumb: string;
  credit: string;
  movement: Movement;
  start: number;
  end: number;
  liked: boolean;
};

export type Found = { id: string; name: string; kind: Kind; credit: string; preview: string; file: string };

export type Place = { x: number; y: number; zoom: number };

export type Spot = {
  wallpaper: string;
  plan: Plan;
  pool: Pool;
  night: string | null;
  turned: number;
  places: Record<string, Place>;
};

export type Settings = {
  openAtLogin: boolean;
  onBattery: 'pauseWhenLow' | 'pause' | 'keepPlaying';
  whenCovered: 'pauseThatDisplay' | 'pauseAll' | 'keepPlaying';
  sound: boolean;
  volume: number;
  speed: number;
  fadeSeconds: number;
  lockScreen: 'moving' | 'still' | 'leaveAlone';
  lookForUpdates: boolean;
};

export type Display = { id: string; name: string; w: number; h: number };

export type Library = {
  wallpapers: Wallpaper[];
  showing: Record<string, Spot>;
  lock: Record<string, Spot>;
  latest: string | null;
  playing: boolean;
  welcomed: boolean;
  settings: Settings;
};

export type View = {
  library: Library;
  displays: Display[];
  resting: Record<string, 'you' | 'covered' | 'battery'>;
  folder: string;
  system: 'macos' | 'windows' | 'linux';
  isNight: boolean;
  live: 'unsupported' | 'notChosen' | 'on';
  screensLeft: string[];
  isMakingLock: boolean;
  version: string;
  newVersion: string | null;
  isUpdating: boolean;
};
