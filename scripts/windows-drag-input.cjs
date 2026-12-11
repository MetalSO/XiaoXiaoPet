// Opt-in desktop test. Run outside Electron so input continues during its modal move loop.
const assert = require('node:assert/strict');
const user32 = require('koffi').load('user32.dll');
const bind = signature => user32.func(signature);
const move = bind('int __stdcall SetCursorPos(int x, int y)');
const mouse = bind('void __stdcall mouse_event(uint32_t flags, uint32_t x, uint32_t y, uint32_t data, uintptr_t extra)');
const readRect = bind('int __stdcall GetWindowRect(uintptr_t hwnd, void *rect)');
const readCursor = bind('int __stdcall GetCursorPos(void *point)');
const hit = bind('uintptr_t __stdcall WindowFromPoint(int64_t point)');
const root = bind('uintptr_t __stdcall GetAncestor(uintptr_t hwnd, uint32_t flags)');
bind('intptr_t __stdcall SetThreadDpiAwarenessContext(intptr_t ctx)')(-4);
const sleep = ms => new Promise(resolve => setTimeout(resolve, ms));
const [, , handle, px, py] = process.argv;
const hwnd = BigInt(handle), x = Number(px), y = Number(py);
async function run() {
  const old = Buffer.alloc(8), rect = Buffer.alloc(16);
  assert.ok(readCursor(old) && readRect(hwnd, rect));
  const initial = rect.readInt32LE();
  let pressed = false;
  try {
    move(x, y);
    await sleep(150);
    const packed = (BigInt(y) << 32n) | BigInt(x >>> 0);
    assert.equal(BigInt(root(hit(packed), 2)), hwnd, 'Only send input to the test pet');
    mouse(2, 0, 0, 0, 0);
    pressed = true;
    await sleep(30);
    move(x + 12, y);
    await sleep(80);
    let maximum = 0;
    for (let i = 0; i < 24; i++) {
      const delta = i % 2 ? 24 : 144;
      move(x + delta, y);
      await sleep(22);
      assert.ok(readRect(hwnd, rect));
      maximum = Math.max(maximum, Math.abs(rect.readInt32LE() - initial - delta));
    }
    console.log('Maximum sampled horizontal error during native drag:', maximum, 'physical pixels');
    assert.ok(maximum <= 3);
  } finally {
    if (pressed) mouse(4, 0, 0, 0, 0);
    await sleep(50);
    move(old.readInt32LE(), old.readInt32LE(4));
  }
}
run().catch(error => { console.error(error); process.exitCode = 1; });
