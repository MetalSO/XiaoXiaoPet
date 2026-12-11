import { statSync } from 'node:fs';
import character from './assets/pets/xiaoxiao/manifest.json';
import type { PetManifest } from './src/shared/types';
import { resolve } from 'node:path';
import { defineConfig, externalizeDepsPlugin } from 'electron-vite';


// Generate static imports so Vite emits only images used by the shipped character.
function characterImages() {
  const moduleId = 'virtual:pet-images';
  const manifest = character as PetManifest;
  const actions = manifest.actions ?? {};
  const images = new Set([character.image]);
  for (const [event, name] of Object.entries(manifest.on ?? {})) {
    if (!Object.hasOwn(actions, name)) throw new Error(`Unknown action for ${event}: ${name}`);
  }
  for (const [name, action] of Object.entries(actions)) {
    if (!action.frames.length || !Number.isFinite(action.fps) || action.fps <= 0) {
      throw new Error(`Invalid frames or fps for action: ${name}`);
    }
    for (const frame of action.frames) images.add(frame);
  }
  const imports: string[] = [], entries: string[] = [];
  for (const path of images) {
    const file = resolve(__dirname, 'assets/pets/xiaoxiao', path);
    if (!path || !statSync(file, { throwIfNoEntry: false })?.isFile()) {
      throw new Error(`Missing character image: ${path}`);
    }
    const id = 'image' + imports.length;
    imports.push(`import ${id} from ${JSON.stringify(file.replaceAll('\\', '/') + '?url')};`);
    entries.push(`${JSON.stringify(path)}: ${id}`);
  }
  return {
    name: 'character-images',
    resolveId(id: string) { if (id === moduleId) return '\0' + moduleId; },
    load(id: string) {
      if (id === '\0' + moduleId) return [...imports, `export default {${entries.join(',')}}`].join('\n');
    }
  };
}

export default defineConfig({
  main: {
    plugins: [externalizeDepsPlugin()],
    build: {
      rollupOptions: {
        input: resolve(__dirname, 'src/main/main.ts')
      }
    }
  },
  preload: {
    plugins: [externalizeDepsPlugin()],
    build: {
      rollupOptions: {
        input: resolve(__dirname, 'src/preload/preload.ts')
      }
    }
  },
  renderer: {
    plugins: [characterImages()],
    root: resolve(__dirname, 'src/renderer'),
    publicDir: false,
    server: {
      fs: {
        allow: [resolve(__dirname)]
      }
    },
    build: {
      rollupOptions: {
        input: resolve(__dirname, 'src/renderer/index.html')
      }
    }
  }
});
