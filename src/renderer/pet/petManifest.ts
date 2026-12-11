/// <reference types="vite/client" />
import manifest from '../../../assets/pets/xiaoxiao/manifest.json';
import type { PetManifest } from '../../shared/types';

import images from 'virtual:pet-images';

const character: PetManifest = { ...manifest, idleActions: manifest.idleActions as PetManifest['idleActions'] };

export const petManifest: PetManifest = {
  ...character,
  image: images[character.image],
  actions: Object.fromEntries(Object.entries(character.actions ?? {}).map(([name, action]) =>
    [name, { ...action, frames: action.frames.map(path => images[path]) }]
  ))
};
