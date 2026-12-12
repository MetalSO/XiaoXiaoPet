import { defineConfig } from 'vite';
import { resolve } from 'node:path';
import { characterImages } from './characterImages';

export default defineConfig({
  root: 'src/renderer',
  base: './',
  publicDir: false,
  plugins: [
    characterImages(),
    {
      name: 'tauri-local-ipc',
      transformIndexHtml(html) {
        return html.replace("default-src 'self';", "default-src 'self'; connect-src 'self' ipc: http://ipc.localhost;");
      }
    }
  ],
  build: { outDir: resolve(__dirname, 'out/tauri-renderer'), emptyOutDir: true }
});
