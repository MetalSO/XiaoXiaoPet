import { contextBridge, ipcRenderer } from 'electron';
import type { DesktopPetApi, PetConfig } from '../shared/types';

const api: DesktopPetApi = {
  getCursor: () => ipcRenderer.invoke('pet:cursor'),
  onCursorMoved: callback => ipcRenderer.on('pet:cursor-moved', (_event, point) => callback(point)),
  getConfig: () => ipcRenderer.invoke('pet:get-config'),
  showContextMenu: () => ipcRenderer.send('pet:show-context-menu'),
  setPassThrough: (enabled: boolean) => ipcRenderer.send('pet:pass-through', enabled),
  startDrag: (x, y) => ipcRenderer.send('pet:drag-start', x, y),
  trackDrag: () => ipcRenderer.send('pet:drag-track'),
  nativeMove: process.platform === 'win32',
  onNativeMoveEnded: callback => ipcRenderer.on('pet:native-move-ended', () => callback()),
  onEditLines: callback => {
    const listener = () => callback();
    ipcRenderer.on('pet:edit-lines', listener);
    return () => ipcRenderer.off('pet:edit-lines', listener);
  },
  saveBubbleText: text => ipcRenderer.send('pet:save-bubble-text', text),
  walk: () => ipcRenderer.send('pet:walk'),
  onActivity: callback => {
    const listener = (_event: Electron.IpcRendererEvent, activity: 'eat' | 'sleep') => callback(activity);
    ipcRenderer.on('pet:activity', listener);
    return () => ipcRenderer.off('pet:activity', listener);
  },
  endDrag: (x, y) => ipcRenderer.send('pet:drag-end', x, y),
  onConfigChanged: (callback: (config: PetConfig) => void) => {
    const listener = (_event: Electron.IpcRendererEvent, config: PetConfig) => callback(config);
    ipcRenderer.on('pet:config-changed', listener);
    return () => ipcRenderer.removeListener('pet:config-changed', listener);
  }
};

contextBridge.exposeInMainWorld('desktopPet', api);
