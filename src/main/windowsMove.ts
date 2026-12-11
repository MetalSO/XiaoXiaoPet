import koffi from 'koffi';
import type { BrowserWindow } from 'electron';

export function createWindowsMove(win: BrowserWindow) {
  const user32 = koffi.load('user32.dll');
  const releaseCapture = user32.func('int __stdcall ReleaseCapture()');
  const buttonState = user32.func('int16_t __stdcall GetAsyncKeyState(int key)');
  const systemProc = user32.func('intptr_t __stdcall DefWindowProcW(uintptr_t hwnd, uint32_t msg, uintptr_t wparam, intptr_t lparam)');
  const handle = win.getNativeWindowHandle();
  const hwnd = handle.length === 8 ? handle.readBigUInt64LE() : handle.readUInt32LE();
  return () => {
    if (buttonState(1) >= 0) return;
    releaseCapture();
    // WM_SYSCOMMAND, SC_MOVE | HTCAPTION. Returns when Windows ends the move.
    systemProc(hwnd, 0x0112, 0xf012, 0);
  };
}
