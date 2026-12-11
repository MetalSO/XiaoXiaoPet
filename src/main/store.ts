import { app } from 'electron';
import { dirname, join } from 'node:path';
import { mkdirSync, readFileSync, renameSync, writeFileSync } from 'node:fs';
import type { PetConfig } from '../shared/types';

const defaults: PetConfig = { scale: 1, alwaysOnTop: true };
const path = () => join(app.getPath('userData'), 'pet-config.json');
export const clampScale = (n: number) => Math.min(1.45, Math.max(0.7, Math.round(n * 100) / 100));
let cache: PetConfig;
let pendingWrite = false;
function normalize(value: Partial<PetConfig>, base: PetConfig): PetConfig {
  const b = value?.bounds;
  const bounds = b && [b.x, b.y, b.width, b.height].every(Number.isSafeInteger)
    && b.width > 0 && b.height > 0 ? { x: b.x, y: b.y, width: b.width, height: b.height } : base.bounds;
  return {
    bounds,
    scale: Number.isFinite(value?.scale) ? clampScale(value.scale!) : base.scale,
    alwaysOnTop: typeof value?.alwaysOnTop === 'boolean' ? value.alwaysOnTop : base.alwaysOnTop
  };
}
export function getConfig() {
  if (!cache) {
    try { cache = normalize(JSON.parse(readFileSync(path(), 'utf8')), defaults); }
    catch { cache = defaults; }
  }
  return cache;
}
export function saveConfig(patch: Partial<PetConfig>) {
  const next = normalize(patch, getConfig());
  if (!pendingWrite && JSON.stringify(cache) === JSON.stringify(next)) return cache;
  const file = path();
  try {
    mkdirSync(dirname(file), { recursive: true });
    writeFileSync(file + '.tmp', JSON.stringify(next));
    renameSync(file + '.tmp', file);
    pendingWrite = false;
  } catch (error) {
    pendingWrite = true;
    console.warn('Could not persist pet configuration', error);
  }
  return cache = next;
}
