/// <reference types="vite/client" />
import manifest from '../../../assets/pets/xiaoxiao/manifest.json';
import type { PetManifest } from '../../shared/types';

const images = import.meta.glob<string>([
  '../../../assets/pets/xiaoxiao/**/*.png',
  '!../../../assets/pets/xiaoxiao/idle-chroma.png'
], { eager: true, query: '?url', import: 'default' });

function imageUrl(path: string): string {
  return images[`../../../assets/pets/xiaoxiao/${path}`] ?? '';
}

const character: PetManifest = { ...manifest, idleActions: manifest.idleActions as PetManifest['idleActions'] };

export const petManifest: PetManifest = {
  ...character,
  image: imageUrl(character.image),
  actions: Object.fromEntries(Object.entries(character.actions ?? {}).map(([name, action]) =>
    [name, { ...action, frames: action.frames.map(imageUrl) }]
  ))
};
