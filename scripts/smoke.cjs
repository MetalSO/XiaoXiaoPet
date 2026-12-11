const assert = require('node:assert/strict');
const { once } = require('node:events');
const { mkdtempSync, readFileSync } = require('node:fs');
const { tmpdir } = require('node:os');
const { join, resolve } = require('node:path');
const { app, screen } = require('electron');

const profile = mkdtempSync(join(tmpdir(), 'xiaoxiao-smoke-'));
app.setPath('userData', profile);
app.setAppPath(resolve(__dirname, '..'));
delete process.env.ELECTRON_RENDERER_URL;

async function waitForTracking(matches) {
  const deadline = performance.now() + 500;
  while (!matches()) {
    assert.ok(performance.now() < deadline, 'Window stopped following the cursor');
    await new Promise(resolve => setTimeout(resolve, 2));
  }
}

async function verifyWindowsMove(win, page) {
  const { promisify } = require('node:util');
  const { execFile } = require('node:child_process');
  const area = screen.getPrimaryDisplay().workArea;
  win.setPosition(area.x + 80, area.y + 50);
  win.show();
  win.focus();
  await new Promise(resolve => setTimeout(resolve, 250));
  const point = await page.executeJavaScript(`(() => {
    const image = document.querySelector('#sprite');
    const r = image.getBoundingClientRect();
    const canvas = document.createElement('canvas');
    canvas.width = canvas.height = 40;
    const ctx = canvas.getContext('2d');
    ctx.drawImage(image, 0, 0, 40, 40);
    const pixels = ctx.getImageData(0, 0, 40, 40).data;
    for (let y = 6; y < 30; y++) for (let x = 12; x < 28; x++) {
      if (pixels[(y * 40 + x) * 4 + 3] === 255) {
        return { x: Math.round(r.x + r.width * (x + 0.5) / 40), y: Math.round(r.y + r.height * (y + 0.5) / 40) };
      }
    }
    throw new Error('Cannot find an opaque grab point');
  })()`);
  const { x, y } = win.getContentBounds();
  const start = screen.dipToScreenPoint({ x: x + point.x, y: y + point.y });
  let entered = false;
  win.hookWindowMessage(0x0231, () => { entered = true; });
  const handle = win.getNativeWindowHandle();
  const hwnd = handle.length === 8 ? handle.readBigUInt64LE() : handle.readUInt32LE();
  const result = await promisify(execFile)('node', [join(__dirname, 'windows-drag-input.cjs'),
    String(hwnd), String(start.x), String(start.y)]);
  assert.ok(entered, 'Windows entered its system move loop');
  console.log(result.stdout.trim());
}

async function verify() {
  const created = once(app, 'browser-window-created');
  require('../out/main/main.js');
  const [, win] = await created;
  const page = win.webContents;
  await once(page, 'did-finish-load');
  await page.executeJavaScript("document.querySelector('#sprite').decode()");
  assert.equal((await page.executeJavaScript('desktopPet.getConfig()')).scale, 1);

  page.send('pet:edit-lines');
  await page.executeJavaScript(`(async () => {
    const editor = document.querySelector('dialog');
    if (!editor.open) throw new Error('Editor did not open');
    document.querySelector('textarea').value = '冒烟测试';
    const saved = new Promise(resolve => {
      const off = desktopPet.onConfigChanged(() => { off(); resolve(); });
    });
    editor.querySelector('[value=save]').click();
    await saved;
  })()`);
  const config = JSON.parse(readFileSync(join(profile, 'pet-config.json'), 'utf8'));
  assert.equal(config.bubbleText, '冒烟测试');
  if (process.platform === 'win32') {
    assert.equal(await page.executeJavaScript('desktopPet.nativeMove'), true);
    if (process.env.TEST_WINDOWS_DRAG === '1') {
      await verifyWindowsMove(win, page);
    }
  } else {
    const origin = screen.getPrimaryDisplay().workArea;
    let cursor = { x: origin.x + 220, y: origin.y + 240 };
    const readCursor = screen.getCursorScreenPoint;
    screen.getCursorScreenPoint = () => cursor;
    await page.executeJavaScript('desktopPet.startDrag(100, 160); desktopPet.trackDrag(); desktopPet.getConfig()');
    for (let i = 0; i < 32; i++) {
      const delta = i % 2 === 0 ? 100 : -80;
      cursor = { x: origin.x + 220 + delta, y: origin.y + 240 - delta };
      await waitForTracking(() => {
        const [x, y] = win.getPosition();
        return Math.abs(cursor.x - x - 100) <= 1 && Math.abs(cursor.y - y - 160) <= 1;
      });
    }
    await page.executeJavaScript(`desktopPet.endDrag(${origin.x + 440}, ${origin.y + 350}); desktopPet.getConfig()`);
    assert.ok(Math.abs(win.getPosition()[0] - origin.x - 340) <= 1, 'Release uses the mouse-up position');
    screen.getCursorScreenPoint = readCursor;
  }
  await page.executeJavaScript('desktopPet.startDrag(100, 160); desktopPet.getConfig()');
  const loaded = once(page, 'did-finish-load');
  page.reload();
  await loaded;
  assert.equal((await page.executeJavaScript('desktopPet.getConfig()')).bubbleText, config.bubbleText);
  const [before] = win.getPosition();
  await page.executeJavaScript('desktopPet.walk(); desktopPet.getConfig()');
  assert.notEqual(win.getPosition()[0], before, 'Roaming after reload');
  const recovered = once(page, 'did-finish-load');
  page.forcefullyCrashRenderer();
  await recovered;
  await page.executeJavaScript("document.querySelector('#sprite').decode()");
  assert.equal((await page.executeJavaScript('desktopPet.getConfig()')).bubbleText, config.bubbleText);
}

const timeout = setTimeout(() => {
  console.error('Smoke test timed out', profile);
  app.exit(1);
}, 20000);
verify().then(() => {
  clearTimeout(timeout);
  console.log('Desktop pet smoke test passed');
  app.exit(0);
}).catch(error => {
  console.error(error);
  app.exit(1);
});
