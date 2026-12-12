import { api } from './tauri';
import './styles/global.css';
import { petManifest as pet } from './pet/petManifest';
import { getPose } from './pet/petAnimator';

const host = document.querySelector<HTMLElement>('#pet')!;
const sprite = document.querySelector<HTMLImageElement>('#sprite')!;
const bubble = document.querySelector<HTMLElement>('.speech-bubble')!;
const caption = bubble.querySelector('span')!;
host.setAttribute('aria-label', pet.name + '桌宠');
bubble.setAttribute('aria-label', pet.name + '说');
sprite.src = pet.image;
const editor = document.querySelector<HTMLDialogElement>('#bubble-editor')!;
const input = document.querySelector<HTMLTextAreaElement>('#bubble-text')!;
let bubbleText = '';
let lines = pet.bubbleLines;
api.onEditLines(() => {
  input.value = bubbleText;
  editor.returnValue = '';
  editor.showModal();
  api.setPassThrough(false);
  passThrough = false;
});
editor.onclose = () => {
  nextWalk = performance.now() + 30000;
  if (editor.returnValue === 'save') api.saveBubbleText(input.value.trim());
};
let bubbleTimer = 0;
function speak(line = lines[Math.floor(Math.random() * lines.length)]) {
  if (!line) return;
  caption.textContent = line;
  bubble.hidden = false;
  clearTimeout(bubbleTimer);
  bubbleTimer = window.setTimeout(() => { bubble.hidden = true; }, 3200);
}

function applyConfig(config: import('../shared/types').PetConfig) {
  const { scale } = config;
  roam = config.roam;
  bubbleText = config.bubbleText;
  const custom = bubbleText.split(/\r?\n/).map(line => line.trim()).filter(Boolean);
  lines = custom.length ? custom : pet.bubbleLines;
  host.style.setProperty('--sprite-height', `min(calc(100vh - 86px), ${420 * scale}px)`);
}
let roam = false;
let nextWalk = performance.now() + 30000;
let lastStep = 0;
let activity: 'eat' | 'sleep' | undefined;
let mealEnd = 0;
api.onActivity(value => {
  activity = value;
  clip = undefined;
  mealEnd = performance.now() + 4200;
  speak(value === 'eat' ? '🍚 开饭啦！' : '💤 晚安……');
});
let receivedUpdate = false;
void api.getConfig().then(config => { if (!receivedUpdate) applyConfig(config); }).catch(console.error);
api.onConfigChanged(config => { receivedUpdate = true; applyConfig(config); });
document.oncontextmenu = event => { if (editor.open) return; event.preventDefault(); nextWalk = performance.now() + 30000; api.showContextMenu(); };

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
let edgeX = 0, edgeY = 0, edgeAngle = 0;
let visibleArea = { left: 0, right: innerWidth, top: 0, bottom: innerHeight };

function updateEdgePose(now: number) {
  const display = window.screen as Screen & { availLeft?: number; availTop?: number };
  const left = (display.availLeft ?? 0) - window.screenX;
  const top = (display.availTop ?? 0) - window.screenY;
  const right = left + display.availWidth, bottom = top + display.availHeight;
  visibleArea = { left, right, top, bottom };
  host.style.clipPath = `inset(${Math.max(0, top)}px ${Math.max(0, innerWidth - right)}px ${Math.max(0, innerHeight - bottom)}px ${Math.max(0, left)}px)`;
  const cx = innerWidth / 2, feet = sprite.offsetTop + sprite.offsetHeight;
  const height = sprite.offsetHeight, waist = height * 0.43;
  const gaps = [-left, right - innerWidth, -top, bottom - innerHeight];
  const gap = Math.min(...gaps);
  let x = cx, y = feet, angle = 0;
  if (gap <= 8 && height) {
    const side = gaps.indexOf(gap);
    const margin = sprite.offsetWidth / 2;
    // Put the waist on the visible boundary and turn the head into the work area.
    const waistX = side === 0 ? Math.max(0, left) : side === 1 ? Math.min(innerWidth, right)
      : Math.max(left + margin, Math.min(right - margin, cx));
    const waistY = side === 2 ? Math.max(0, top) : side === 3 ? Math.min(innerHeight, bottom)
      : Math.max(Math.max(0, top) + height - waist + margin, Math.min(Math.min(innerHeight, bottom) - margin, feet - waist));
    if (side < 2) {
      const room = side === 0 ? innerWidth - waistX : waistX;
      const tilt = Math.asin(Math.min(0.93, Math.max(0, room - margin) / (height - waist)));
      angle = side === 0 ? tilt : -tilt;
    } else if (side === 2) angle = Math.PI;
    x = waistX - Math.sin(angle) * waist;
    y = waistY + Math.cos(angle) * waist;
  }
  const blend = 1 - Math.exp(-Math.max(0, now - previous) / 85);
  edgeX += (x - cx - edgeX) * blend;
  edgeY += (y - feet - edgeY) * blend;
  edgeAngle += (angle - edgeAngle) * blend;
}
function updateHit(x: number, y: number) {
  // CSS positions the untransformed sprite at 50% and rotates around its bottom center.
  const width = sprite.offsetWidth, height = sprite.offsetHeight;
  const originX = width / 2;
  const matrix = new DOMMatrix(getComputedStyle(sprite).transform);
  const local = matrix.inverse().transformPoint(new DOMPoint(
    x - host.clientWidth / 2 - originX, y - sprite.offsetTop - height));
  const u = Math.floor((local.x + originX) * mask.width / width);
  const v = Math.floor((local.y + height) * mask.height / height);
  const hit = x >= visibleArea.left && x < visibleArea.right && y >= visibleArea.top && y < visibleArea.bottom &&
    u >= 0 && u < mask.width && v >= 0 && v < mask.height &&
    (!pixels || pixels[(v * mask.width + u) * 4 + 3] >= 24);
  const ignore = !editor.open && !pointer && !hit;
  if (ignore !== passThrough) api.setPassThrough(ignore);
  passThrough = ignore;
  return hit;
}
// Native polling keeps the silhouette interactive during click-through.
let cursor: { x: number; y: number } | undefined;
api.onCursorMoved(point => { cursor = point; });
window.addEventListener('mousemove', e => {
  cursor = { x: e.screenX, y: e.screenY };
  updateHit(e.clientX, e.clientY);
});
host.onpointerdown = e => {
  if (e.button !== 0 || pointer || !updateHit(e.clientX, e.clientY)) return;
  activity = undefined;
  nextWalk = performance.now() + 30000;
  host.setPointerCapture(e.pointerId);
  pointer = { id: e.pointerId, x: e.screenX, y: e.screenY };
};
host.onpointermove = e => {
  if (!pointer || pointer.id !== e.pointerId) return;
  if (!dragging) {
    if (Math.hypot(e.screenX - pointer.x, e.screenY - pointer.y) <= 6) return;
    dragging = true;
    actionStart = -Infinity;
    play('drag');
    api.trackDrag();
  }
};
host.onpointerup = host.onpointercancel = host.onlostpointercapture = (e: PointerEvent) => {
  if (pointer?.id !== e.pointerId) return;
  if (dragging) return;
  pointer = undefined;
  nextWalk = performance.now() + 30000;
  clip = undefined;
  if (!dragging && e.type === 'pointerup') {
    play('click');
    clickStart = clip ? -Infinity : performance.now();
    actionStart = -Infinity;
    speak();
  }
  dragging = false;
  updateHit(e.clientX, e.clientY);
};
api.onNativeMoveEnded(() => {
  if (pointer && host.hasPointerCapture(pointer.id)) host.releasePointerCapture(pointer.id);
  pointer = undefined;
  dragging = false;
  clip = undefined;
  nextWalk = performance.now() + 30000;
});

let previous = performance.now();
let nextAction = previous + 7000 + Math.random() * 5000;
let actionStart = -Infinity;
let action: typeof pet.idleActions[number] = 'nod';
function animate(now: number) {
  if (activity === 'eat' && now >= mealEnd) {
    activity = undefined;
    nextWalk = now + 30000;
  }
  const walking = !editor.open && roam && !pointer && !activity && now >= nextWalk;
  if (walking && now - lastStep >= 50) {
    api.walk();
    lastStep = now;
    if (now - nextWalk >= 3500) nextWalk = now + 5000 + Math.random() * 7000;
  }
  if (!editor.open && !activity && !walking && !clip && !pointer && now >= nextAction) {
    action = pet.idleActions[Math.floor(Math.random() * pet.idleActions.length)] ?? 'nod';
    actionStart = now;
    nextAction = now + 9000 + Math.random() * 7000;
    if (action === 'talk') speak();
  }
  let frame = pet.image;
  if (clip) {
    const index = Math.floor(Math.max(0, now - clipStart) * clip.fps / 1000);
    if (clip.loop && dragging) frame = clip.frames[index % clip.frames.length];
    else if (index < clip.frames.length || dragging) frame = clip.frames[Math.min(index, clip.frames.length - 1)];
    else clip = undefined;
  }
  if (sprite.getAttribute('src') !== frame) sprite.src = frame;
  const { y, rotation, sx, sy } = getPose(now, clickStart, actionStart, action, 0);
  if (!pointer) {
    updateEdgePose(now);
    const base = `translate(calc(-50% + ${edgeX}px), ${edgeY}px) rotate(${edgeAngle}rad)`;
    if (activity === 'sleep') sprite.style.transform = `${base} rotate(-8deg) scaleY(${0.90 + 0.01 * Math.sin(now / 850)})`;
    else if (activity === 'eat') sprite.style.transform = `${base} scaleY(${0.96 + 0.035 * Math.sin(now / 140)})`;
    else sprite.style.transform = `${base} translateY(${walking ? -Math.abs(Math.sin(now / 150)) * 5 : y}px) rotate(${rotation}rad) scale(${sx}, ${sy})`;
  } else host.style.clipPath = '';
  previous = now;
  if (cursor && !pointer) updateHit(cursor.x - window.screenX, cursor.y - window.screenY);
  animationId = requestAnimationFrame(animate);
}
let animationId = 0;
function syncVisibility() {
  cancelAnimationFrame(animationId);
  if (document.hidden) {
    if (pointer) {
      if (host.hasPointerCapture(pointer.id)) host.releasePointerCapture(pointer.id);
    }
    pointer = undefined;
    dragging = false;
    clip = undefined;
    bubble.hidden = true;
    clearTimeout(bubbleTimer);
    return;
  }
  cursor = undefined;
  void api.getCursor().then(point => { cursor ??= point; }).catch(console.warn);
  previous = performance.now();
  nextWalk = previous + 30000;
  nextAction = previous + 7000 + Math.random() * 5000;
  animationId = requestAnimationFrame(animate);
}
document.addEventListener('visibilitychange', syncVisibility);
syncVisibility();
