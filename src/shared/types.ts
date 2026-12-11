export type Bounds = {
  x: number;
  y: number;
  width: number;
  height: number;
};

export type PetConfig = {
  bounds?: Bounds;
  scale: number;
  bubbleText: string;
  roam: boolean;
  alwaysOnTop: boolean;
};

export type PetManifest = {
  id: string;
  name: string;
  image: string;
  defaultScale: number;
  bubbleLines: string[];
  actions?: Record<string, { frames: string[]; fps: number; loop: boolean }>;
  on?: Partial<Record<'click' | 'drag', string>>;
  idleActions: Array<'nod' | 'stretch' | 'shake' | 'talk'>;
};

export type DesktopPetApi = {
  getCursor: () => Promise<{ x: number; y: number }>;
  onCursorMoved: (callback: (point: { x: number; y: number }) => void) => void;
  getConfig: () => Promise<PetConfig>;
  showContextMenu: () => void;
  setPassThrough: (enabled: boolean) => void;
  startDrag: (x: number, y: number) => void;
  trackDrag: () => void;
  nativeMove: boolean;
  onNativeMoveEnded: (callback: () => void) => void;
  onEditLines: (callback: () => void) => () => void;
  saveBubbleText: (text: string) => void;
  walk: () => void;
  onActivity: (callback: (activity: 'eat' | 'sleep') => void) => () => void;
  endDrag: (x?: number, y?: number) => void;
  onConfigChanged: (callback: (config: PetConfig) => void) => () => void;
};
