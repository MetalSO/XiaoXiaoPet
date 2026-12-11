import { BrowserWindow, ipcMain } from 'electron';
import type { PointerScreenPoint } from '../shared/types';
import { getConfig } from './store';
import { restoreReachablePosition } from './window';
import { createMenus } from './menu';

export function registerIpc(win: BrowserWindow) {
  const menu = createMenus(win);
  const events = new AbortController();
  let drag: { x: number; y: number } | undefined;
  const valid = (p: PointerScreenPoint) => Number.isFinite(p?.screenX) && Number.isFinite(p?.screenY);
  const on = (name: string, fn: (...args: any[]) => void) => {
    const listener = (event: Electron.IpcMainEvent, ...args: unknown[]) => {
      if (event.senderFrame === win.webContents.mainFrame) fn(...args);
    };
    ipcMain.on(name, listener);
    events.signal.addEventListener('abort', () => ipcMain.off(name, listener));
  };
  ipcMain.handle('pet:get-config', event => {
    if (event.senderFrame !== win.webContents.mainFrame) throw new Error('Unexpected frame');
    return getConfig();
  });
  on('pet:pass-through', (enabled: boolean) => {
    if (!drag && typeof enabled === 'boolean') win.setIgnoreMouseEvents(enabled, { forward: true });
  });
  on('pet:show-context-menu', menu);
  on('pet:drag-start', (p: PointerScreenPoint) => {
    const [x, y] = win.getPosition();
    drag = valid(p) ? { x: x - p.screenX, y: y - p.screenY } : undefined;
  });
  on('pet:drag-move', (p: PointerScreenPoint) => {
    if (drag && valid(p)) win.setPosition(Math.round(drag.x + p.screenX), Math.round(drag.y + p.screenY));
  });
  on('pet:drag-end', () => {
    if (drag) restoreReachablePosition(win);
    drag = undefined;
  });
  win.once('closed', () => {
    events.abort();
    ipcMain.removeHandler('pet:get-config');
  });
}
