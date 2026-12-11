import { app, BrowserWindow } from 'electron';
import { registerIpc } from './ipc';
import { createPetWindow } from './window';

app.setName('笑笑桌宠');
function open() {
  const win = BrowserWindow.getAllWindows()[0];
  if (!win) return registerIpc(createPetWindow());
  if (win.isMinimized()) win.restore();
  win.show();
  win.focus();
}
if (!app.requestSingleInstanceLock()) app.quit();
else {
  void app.whenReady().then(open);
  app.on('second-instance', () => { if (app.isReady()) open(); });
  app.on('activate', () => { if (app.isReady()) open(); });
  app.on('window-all-closed', () => { if (process.platform !== 'darwin') app.quit(); });
}
