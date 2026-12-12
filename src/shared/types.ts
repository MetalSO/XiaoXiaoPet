export type PetConfig = {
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
