import { contextBridge, ipcRenderer } from 'electron';
import type { DesktopPetApi, PetConfig, PointerScreenPoint } from '../shared/types';

const api: DesktopPetApi = {
  getConfig: () => ipcRenderer.invoke('pet:get-config'),
  showContextMenu: () => ipcRenderer.send('pet:show-context-menu'),
  setPassThrough: (enabled: boolean) => ipcRenderer.send('pet:pass-through', enabled),
  startDrag: (point: PointerScreenPoint) => ipcRenderer.send('pet:drag-start', point),
  dragMove: (point: PointerScreenPoint) => ipcRenderer.send('pet:drag-move', point),
  endDrag: () => ipcRenderer.send('pet:drag-end'),
  onConfigChanged: (callback: (config: PetConfig) => void) => {
    const listener = (_event: Electron.IpcRendererEvent, config: PetConfig) => callback(config);
    ipcRenderer.on('pet:config-changed', listener);
    return () => ipcRenderer.removeListener('pet:config-changed', listener);
  }
};

contextBridge.exposeInMainWorld('desktopPet', api);
