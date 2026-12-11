export type Bounds = {
  x: number;
  y: number;
  width: number;
  height: number;
};

export type PetConfig = {
  bounds?: Bounds;
  scale: number;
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

export type PointerScreenPoint = {
  screenX: number;
  screenY: number;
};

export type DesktopPetApi = {
  getConfig: () => Promise<PetConfig>;
  showContextMenu: () => void;
  setPassThrough: (enabled: boolean) => void;
  startDrag: (point: PointerScreenPoint) => void;
  dragMove: (point: PointerScreenPoint) => void;
  endDrag: () => void;
  onConfigChanged: (callback: (config: PetConfig) => void) => () => void;
};
