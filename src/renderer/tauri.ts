import type { PetConfig } from '../shared/types';

type Point = { x: number; y: number };
declare global { interface Window {
  __TAURI__: {
    core: { invoke<T>(command: string, args?: object): Promise<T> };
    event: { listen<T>(name: string, callback: (event: { payload: T }) => void): Promise<() => void> };
  }
} }
const { core: { invoke }, event } = window.__TAURI__;

function listen<T>(name: string, callback: (value: T) => void) {
  void event.listen<T>(name, e => callback(e.payload)).catch(console.error);
}

let moved: (point: Point) => void;
let ended: () => void;
let ignored = false;
let polling = false;

async function getCursor() {
  const [x, y] = await invoke<[number, number]>('cursor_local');
  return { x: window.screenX + x, y: window.screenY + y };
}

async function poll() {
  if (polling || !ignored || document.hidden) return;
  polling = true;
  try { moved(await getCursor()); } catch (error) { console.warn(error); }
  window.setTimeout(() => { polling = false; void poll(); }, 60);
}
document.addEventListener('visibilitychange', poll);

function settingsError() {
  window.alert('设置保存失败，请检查配置目录权限和磁盘空间。');
}
listen('settings-error', settingsError);
window.setInterval(() => {
  if (!document.hidden) void invoke('heartbeat').catch(console.error);
}, 4000);

export const api = {
  getCursor,
  getConfig: () => invoke<PetConfig>('get_config'),
  onCursorMoved(callback: typeof moved) { moved = callback; },
  setPassThrough(enabled: boolean) {
    ignored = enabled;
    void invoke('pass_through', { enabled }).catch(console.error);
    void poll();
  },
  trackDrag() { void invoke('drag').catch(console.error).finally(() => ended()); },
  onNativeMoveEnded(callback: typeof ended) { ended = callback; },
  showContextMenu() { void invoke('popup').catch(console.error); },
  walk() { void invoke('walk').catch(console.error); },
  saveBubbleText(text: string) { void invoke('save_lines', { text }).catch(settingsError); },
  onEditLines(callback: () => void) { listen('edit-lines', callback); },
  onActivity(callback: (value: 'eat' | 'sleep') => void) { listen('activity', callback); },
  onConfigChanged(callback: (value: PetConfig) => void) { listen('config-changed', callback); }
};
