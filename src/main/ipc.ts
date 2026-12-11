import { BrowserWindow, ipcMain, screen } from 'electron';
import { getConfig } from './store';
import { restoreReachablePosition, update } from './window';
import { createMenus } from './menu';
import { dragPosition } from './drag';
import { createWindowsMove } from './windowsMove';

export function registerIpc(win: BrowserWindow) {
  const menu = createMenus(win);
  const events = new AbortController();
  const windowsMove = process.platform === 'win32' ? createWindowsMove(win) : undefined;
  let nativeMoving = false;
  let drag: Electron.Point | undefined;
  let lastCursor: Electron.Point | undefined;
  let tracking: ReturnType<typeof setInterval> | undefined;
  function stopTracking() {
    clearInterval(tracking);
    tracking = undefined;
    drag = undefined;
    lastCursor = undefined;
  }
  win.webContents.on('did-start-navigation', ({ isSameDocument, isMainFrame }) => {
    if (isMainFrame && !isSameDocument) {
      stopTracking();
      win.setIgnoreMouseEvents(false);
    }
  });
  let recovery: ReturnType<typeof setTimeout> | undefined;
  let recoveryDelay = 100;
  win.webContents.on('render-process-gone', (_event, details) => {
    stopTracking();
    if (win.isDestroyed() || details.reason === 'clean-exit') return;
    win.setIgnoreMouseEvents(false);
    clearTimeout(recovery);
    recovery = setTimeout(() => {
      if (!win.isDestroyed()) win.webContents.reload();
    }, recoveryDelay);
    recoveryDelay = Math.min(recoveryDelay * 2, 5000);
  });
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
  ipcMain.handle('pet:cursor', event => {
    if (event.senderFrame !== win.webContents.mainFrame) throw new Error('Unexpected frame');
    return screen.getCursorScreenPoint();
  });
  win.on('move', () => {
    if (!drag && !win.webContents.isDestroyed() && !win.webContents.isCrashed()) {
      win.webContents.send('pet:cursor-moved', screen.getCursorScreenPoint());
    }
  });
  on('pet:pass-through', (enabled: boolean) => {
    if (!drag && typeof enabled === 'boolean') win.setIgnoreMouseEvents(enabled, { forward: true });
  });
  on('pet:save-bubble-text', (text: string) => {
    if (typeof text === 'string') update(win, { bubbleText: text });
  });
  on('pet:show-context-menu', menu);
  on('pet:drag-start', (x: number, y: number) => {
    if (!Number.isFinite(x) || !Number.isFinite(y)) return;
    stopTracking();
    drag = { x: Math.round(x), y: Math.round(y) };
  });
  function followCursor(cursor = screen.getCursorScreenPoint()) {
    if (!drag) return;
    if (cursor.x === lastCursor?.x && cursor.y === lastCursor.y) return;
    lastCursor = cursor;
    const [width, height] = win.getSize();
    const position = dragPosition(cursor, drag, { width, height });
    win.setPosition(position.x, position.y);
  }
  on('pet:drag-track', () => {
    if (!drag || tracking || nativeMoving) return;
    followCursor();
    if (windowsMove) {
      nativeMoving = true;
      try {
        windowsMove();
      } finally {
        nativeMoving = false;
        stopTracking();
        if (!win.isDestroyed()) {
          try { restoreReachablePosition(win); }
          finally { win.webContents.send('pet:native-move-ended'); }
        }
      }
      return;
    }
    tracking = setInterval(followCursor, 8);
  });
  let direction = Math.random() < 0.5 ? -1 : 1;
  on('pet:walk', () => {
    if (drag || !win.isVisible() || !getConfig().roam) return;
    const bounds = win.getBounds();
    const area = screen.getDisplayMatching(bounds).workArea;
    const left = area.x - Math.floor(bounds.width / 4);
    const right = area.x + area.width - Math.ceil(bounds.width * 0.75);
    if (bounds.x <= left) direction = 1;
    if (bounds.x >= right) direction = -1;
    win.setPosition(bounds.x + direction * 3, bounds.y);
  });
  on('pet:drag-end', (x?: number, y?: number) => {
    if (nativeMoving) return;
    if (tracking && typeof x === 'number' && typeof y === 'number' && Number.isFinite(x) && Number.isFinite(y)) {
      followCursor({ x: Math.round(x), y: Math.round(y) });
    }
    if (drag) restoreReachablePosition(win);
    stopTracking();
  });
  win.once('closed', () => {
    stopTracking();
    clearTimeout(recovery);
    ipcMain.removeHandler('pet:cursor');
    events.abort();
    ipcMain.removeHandler('pet:get-config');
  });
}
