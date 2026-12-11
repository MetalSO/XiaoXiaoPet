import './styles/global.css';
import { petManifest as pet } from './pet/petManifest';
import { getPose } from './pet/petAnimator';

const host = document.querySelector<HTMLElement>('#pet')!;
const sprite = document.querySelector<HTMLImageElement>('#sprite')!;
const bubble = document.querySelector<HTMLElement>('.speech-bubble')!;
const api = window.desktopPet;
host.setAttribute('aria-label', pet.name + '桌宠');
bubble.setAttribute('aria-label', pet.name + '说');
sprite.src = pet.image;
let bubbleTimer = 0;
function speak() {
  const line = pet.bubbleLines[Math.floor(Math.random() * pet.bubbleLines.length)];
  if (!line) return;
  bubble.textContent = line;
  bubble.hidden = false;
  clearTimeout(bubbleTimer);
  bubbleTimer = window.setTimeout(() => { bubble.hidden = true; }, 3200);
}

function resize(scale: number) {
  sprite.style.height = `min(calc(100vh - 86px), ${420 * scale}px)`;
}
let receivedUpdate = false;
void api?.getConfig().then(config => { if (!receivedUpdate) resize(config.scale); }).catch(console.error);
api?.onConfigChanged(config => { receivedUpdate = true; resize(config.scale); });
document.oncontextmenu = event => { event.preventDefault(); api?.showContextMenu(); };

type Clip = NonNullable<typeof pet.actions>[string];
const clips = new Map<string, Clip>();
for (const [name, clip] of Object.entries(pet.actions ?? {})) {
  if (!clip.frames.length || !clip.frames.every(Boolean) || !(clip.fps > 0)) continue;
  void Promise.all(clip.frames.map(src => {
    const image = new Image();
    image.src = src;
    return image.decode();
  })).then(() => clips.set(name, clip)).catch(console.warn);
}
function play(event: 'click' | 'drag') {
  clip = clips.get(pet.on?.[event] ?? '');
  clipStart = performance.now();
}
let clip: Clip | undefined;
let clipStart = 0;
let clickStart = -Infinity;
let pointer: { id: number; x: number; y: number } | undefined;
let dragging = false;
let tilt = 0;
let lastX = 0;
// Use the idle silhouette as a stable target while individual action frames move.
const mask = document.createElement('canvas');
mask.width = mask.height = 96;
let pixels: Uint8ClampedArray | undefined;
const silhouette = new Image();
silhouette.onload = () => {
  const ctx = mask.getContext('2d');
  if (!ctx) return;
  ctx.drawImage(silhouette, 0, 0, mask.width, mask.height);
  pixels = ctx.getImageData(0, 0, mask.width, mask.height).data;
};
silhouette.src = pet.image;
let passThrough: boolean | undefined;
function updateHit(x: number, y: number) {
  const rect = sprite.getBoundingClientRect();
  const u = Math.floor((x - rect.left) * mask.width / rect.width);
  const v = Math.floor((y - rect.top) * mask.height / rect.height);
  const hit = u >= 0 && u < mask.width && v >= 0 && v < mask.height &&
    (!pixels || pixels[(v * mask.width + u) * 4 + 3] >= 24);
  const ignore = !pointer && !hit;
  if (ignore !== passThrough) api?.setPassThrough(ignore);
  passThrough = ignore;
  return hit;
}
// Electron forwards mousemove while the native window is ignoring clicks.
window.addEventListener('mousemove', e => updateHit(e.clientX, e.clientY));
host.onpointerdown = e => {
  if (e.button !== 0 || pointer || !updateHit(e.clientX, e.clientY)) return;
  host.setPointerCapture(e.pointerId);
  pointer = { id: e.pointerId, x: e.screenX, y: e.screenY };
  lastX = e.screenX;
  api?.startDrag({ screenX: e.screenX, screenY: e.screenY });
};
host.onpointermove = e => {
  if (!pointer || pointer.id !== e.pointerId) return;
  if (!dragging) {
    if (Math.hypot(e.screenX - pointer.x, e.screenY - pointer.y) <= 6) return;
    dragging = true;
    actionStart = -Infinity;
    play('drag');
  }
  tilt = Math.max(-0.1, Math.min(0.1, tilt + (e.screenX - lastX) / 480));
  lastX = e.screenX;
  api?.dragMove({ screenX: e.screenX, screenY: e.screenY });
};
host.onpointerup = host.onpointercancel = host.onlostpointercapture = (e: PointerEvent) => {
  if (pointer?.id !== e.pointerId) return;
  pointer = undefined;
  clip = undefined;
  api?.endDrag();
  if (!dragging && e.type === 'pointerup') {
    play('click');
    clickStart = clip ? -Infinity : performance.now();
    actionStart = -Infinity;
    speak();
  }
  dragging = false;
  tilt = 0;
  updateHit(e.clientX, e.clientY);
};

let previous = performance.now();
let nextAction = previous + 7000 + Math.random() * 5000;
let actionStart = -Infinity;
let action: typeof pet.idleActions[number] = 'nod';
function animate(now: number) {
  if (!clip && !pointer && now >= nextAction) {
    action = pet.idleActions[Math.floor(Math.random() * pet.idleActions.length)] ?? 'nod';
    actionStart = now;
    nextAction = now + 9000 + Math.random() * 7000;
    if (action === 'talk') speak();
  }
  let frame = pet.image;
  if (clip) {
    const index = Math.floor(Math.max(0, now - clipStart) * clip.fps / 1000);
    if (clip.loop) frame = clip.frames[index % clip.frames.length];
    else if (index < clip.frames.length || dragging) frame = clip.frames[Math.min(index, clip.frames.length - 1)];
    else clip = undefined;
  }
  if (sprite.getAttribute('src') !== frame) sprite.src = frame;
  const { y, rotation, sx, sy } = getPose(now, clickStart, actionStart, action, tilt);
  const held = dragging && clip;
  sprite.style.transformOrigin = held ? '50% 16%' : '50% 100%';
  sprite.style.transform = `translate(-50%, ${held ? -6 : y}px) rotate(${rotation}rad) scale(${sx}, ${sy})`;
  tilt *= Math.exp(-(now - previous) / 160);
  previous = now;
  animationId = requestAnimationFrame(animate);
}
let animationId = 0;
function syncVisibility() {
  cancelAnimationFrame(animationId);
  if (document.hidden) {
    if (pointer) {
      api?.endDrag();
      if (host.hasPointerCapture(pointer.id)) host.releasePointerCapture(pointer.id);
    }
    pointer = undefined;
    dragging = false;
    tilt = 0;
    clip = undefined;
    bubble.hidden = true;
    clearTimeout(bubbleTimer);
    return;
  }
  previous = performance.now();
  nextAction = previous + 7000 + Math.random() * 5000;
  animationId = requestAnimationFrame(animate);
}
document.addEventListener('visibilitychange', syncVisibility);
syncVisibility();
