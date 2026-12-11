import type { PetManifest } from '../../shared/types';

function wave(age: number, duration: number) {
  return age >= 0 && age < duration ? Math.sin(Math.PI * age / duration) : 0;
}

export function getPose(now: number, clickStart: number, actionStart: number, action: PetManifest['idleActions'][number], tilt: number) {
  const t = now / 1000;
  const click = wave(now - clickStart, 480);
  const pulse = wave(now - actionStart, 1100);
  const breath = Math.sin(t * 2.1);
  const pose = {
    y: 5 * Math.sin(t * 1.45) - 18 * click,
    rotation: 0.018 * Math.sin(t * 1.1) + tilt,
    sx: 1 + 0.012 * breath + 0.055 * click,
    sy: 1 - 0.008 * breath + 0.055 * click
  };
  if (!pulse) return pose;
  const shake = pulse * Math.sin((now - actionStart) * Math.PI * 6 / 1100);
  const [dy, dxScale, dyScale, turn] = {
    nod: [8, 0.01, -0.018, 0], stretch: [-12, -0.02, 0.045, 0],
    shake: [0, 0, 0, 0.045], talk: [-6, 0.012, 0, 0.02]
  }[action] ?? [0, 0, 0, 0];
  pose.y += dy * pulse;
  pose.sx += dxScale * pulse;
  pose.sy += dyScale * pulse;
  pose.rotation += turn * shake;
  return pose;
}
