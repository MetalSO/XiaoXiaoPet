import { app, BrowserWindow, Menu, Tray, nativeImage, type MenuItemConstructorOptions } from 'electron';
import { resolveAssetPath } from './assets';
import { resize, setTop } from './window';
import { getConfig } from './store';

export function createMenus(win: BrowserWindow) {
  const icon = nativeImage.createFromPath(resolveAssetPath('icons', 'tray.png'));
  const tray = icon.isEmpty() ? null : new Tray(icon.resize({ width: 16, height: 16 }));
  function toggle() {
    if (win.isVisible()) win.hide();
    else { win.show(); win.focus(); }
  }
  function menu(forTray: boolean) {
    const items: MenuItemConstructorOptions[] = [
      { label: (win.isVisible() ? '隐藏' : '显示') + (forTray ? '笑笑' : ''), click: toggle },
      { label: '重置位置', click: () => resize(win) }, { type: 'separator' }
    ];
    if (!forTray) items.push(
      { label: '放大', click: () => resize(win, 0.1) },
      { label: '缩小', click: () => resize(win, -0.1) },
      { label: '始终置顶', type: 'checkbox', checked: getConfig().alwaysOnTop, click: item => setTop(win, item.checked) },
      { type: 'separator' }
    );
    return Menu.buildFromTemplate([...items, { label: '退出', click: () => app.quit() }]);
  }
  const refresh = () => tray?.setContextMenu(menu(true));
  tray?.setToolTip('笑笑桌宠');
  tray?.on('click', toggle);
  refresh();
  win.on('show', refresh).on('hide', refresh).once('closed', () => tray?.destroy());
  return () => menu(false).popup({ window: win });
}
