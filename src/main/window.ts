import { app, BrowserWindow, dialog, screen } from 'electron';
import { resolveAssetPath } from './assets';
import { join } from 'node:path';
import { getConfig, saveConfig, clampScale } from './store';
import type { PetConfig } from '../shared/types';

function boundsAt(scale: number, anchor = screen.getPrimaryDisplay().workArea, margin = true) {
  const width = Math.round(360 * scale), height = Math.round(560 * scale);
  return { width, height, x: anchor.x + anchor.width - width - (margin ? 36 : 0),
    y: anchor.y + anchor.height - height - (margin ? 24 : 0) };
}
function reachableBounds(bounds: Electron.Rectangle) {
  const area = screen.getDisplayMatching(bounds).workArea;
  // Keep a 48-DIP square around the character's torso within the work area.
  const cx = Math.round(bounds.width / 2), cy = Math.round(bounds.height * 0.6);
  const clamp = (n: number, low: number, high: number) => Math.max(low, Math.min(high, n));
  return { ...bounds,
    x: clamp(bounds.x, area.x + 24 - cx, area.x + area.width - 24 - cx),
    y: clamp(bounds.y, area.y + 24 - cy, area.y + area.height - 24 - cy)
  };
}
export function restoreReachablePosition(win: BrowserWindow) {
  const bounds = win.getBounds(), next = reachableBounds(bounds);
  if (next.x !== bounds.x || next.y !== bounds.y) win.setBounds(next);
  savePosition(win);
}
function savePosition(win: BrowserWindow) {
  try { saveConfig({ bounds: win.getBounds() }); }
  catch (error) { console.warn('Could not save window position', error); }
}
export function createPetWindow() {
  const { scale, bounds, alwaysOnTop } = getConfig();
  const size = boundsAt(scale);
  const initial = reachableBounds(bounds ? { ...size, x: bounds.x, y: bounds.y } : size);
  const win = new BrowserWindow({
    ...initial,
    icon: resolveAssetPath('icons', 'app.ico'),
    frame: false, transparent: true, resizable: false, hasShadow: false, skipTaskbar: true,
    alwaysOnTop, backgroundColor: '#00000000',
    webPreferences: { preload: join(__dirname, '../preload/preload.js'), sandbox: true }
  });
  win.setMenuBarVisibility(false);
  applyTop(win, alwaysOnTop);
  win.webContents.setWindowOpenHandler(() => ({ action: 'deny' }));
  win.webContents.on('will-navigate', event => event.preventDefault());
  if (!app.isPackaged && process.env.ELECTRON_RENDERER_URL) void win.loadURL(process.env.ELECTRON_RENDERER_URL);
  else void win.loadFile(join(__dirname, '../renderer/index.html'));
  const recover = () => restoreReachablePosition(win);
  screen.on('display-removed', recover);
  screen.on('display-metrics-changed', recover);
  win.once('closed', () => {
    screen.off('display-removed', recover);
    screen.off('display-metrics-changed', recover);
  });
  win.on('close', () => savePosition(win));
  return win;
}
export function update(win: BrowserWindow, patch: Partial<PetConfig>) {
  let config: PetConfig;
  try { config = saveConfig(patch); }
  catch (error) {
    console.warn('Could not persist pet configuration', error);
    void dialog.showMessageBox(win, { type: 'warning', message: '设置保存失败，请检查配置目录权限和磁盘空间后重试。' });
    return;
  }
  win.webContents.send('pet:config-changed', config);
  return config;
}
export function resize(win: BrowserWindow, delta?: number) {
  const scale = clampScale(getConfig().scale + (delta ?? 0));
  const bounds = reachableBounds(delta ? boundsAt(scale, win.getBounds(), false) : boundsAt(scale));
  if (update(win, { scale, bounds })) win.setBounds(bounds);
}
function applyTop(win: BrowserWindow, enabled: boolean) {
  win.setAlwaysOnTop(enabled, 'screen-saver');
  win.setVisibleOnAllWorkspaces(enabled, { visibleOnFullScreen: true });
}
export function setTop(win: BrowserWindow, enabled: boolean) {
  if (typeof enabled !== 'boolean') return getConfig();
  applyTop(win, enabled);
  if (!update(win, { alwaysOnTop: win.isAlwaysOnTop() })) applyTop(win, getConfig().alwaysOnTop);
}
