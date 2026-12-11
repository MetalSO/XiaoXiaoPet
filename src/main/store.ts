import { app } from 'electron';
import { dirname, join } from 'node:path';
import { copyFileSync, constants, mkdirSync, readFileSync, renameSync, writeFileSync } from 'node:fs';
import type { PetConfig } from '../shared/types';

import character from '../../assets/pets/xiaoxiao/manifest.json';

const defaults: PetConfig = { scale: clampScale(character.defaultScale), bubbleText: '', roam: true, alwaysOnTop: true };
const path = () => join(app.getPath('userData'), 'pet-config.json');
export function clampScale(n: number) {
  return Number.isFinite(n) ? Math.min(1.45, Math.max(0.7, Math.round(n * 100) / 100)) : 1;
}
let cache: PetConfig;

function normalize(value: Partial<PetConfig>, base: PetConfig): PetConfig {
  const b = value?.bounds;
  const bounds = b && [b.x, b.y, b.width, b.height].every(Number.isSafeInteger)
    && b.width > 0 && b.height > 0 ? { x: b.x, y: b.y, width: b.width, height: b.height } : base.bounds;
  return {
    bounds,
    bubbleText: typeof value?.bubbleText === 'string' ? value.bubbleText.slice(0, 4000) : base.bubbleText,
    roam: typeof value?.roam === 'boolean' ? value.roam : base.roam,
    scale: Number.isFinite(value?.scale) ? clampScale(value.scale!) : base.scale,
    alwaysOnTop: typeof value?.alwaysOnTop === 'boolean' ? value.alwaysOnTop : base.alwaysOnTop
  };
}
function loadConfig(): PetConfig {
  if (cache) return cache;
  const file = path();
  let data: string;
  try {
    data = readFileSync(file, 'utf8');
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code === 'ENOENT') return cache = defaults;
    throw error;
  }
  try {
    return cache = normalize(JSON.parse(data), defaults);
  } catch (error) {
    if (!(error instanceof SyntaxError)) throw error;
    copyFileSync(file, file + '.' + Date.now() + '.bak', constants.COPYFILE_EXCL);
    return cache = defaults;
  }
}
export function getConfig() {
  try { return loadConfig(); }
  catch (error) {
    console.warn('Could not read pet configuration', error);
    return defaults;
  }
}
export function saveConfig(patch: Partial<PetConfig>) {
  const current = loadConfig();
  const next = normalize(patch, current);
  if (JSON.stringify(current) === JSON.stringify(next)) return current;
  const file = path();
  mkdirSync(dirname(file), { recursive: true });
  writeFileSync(file + '.tmp', JSON.stringify(next));
  renameSync(file + '.tmp', file);
  return cache = next;
}
