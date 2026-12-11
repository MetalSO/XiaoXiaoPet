import { screen } from 'electron';

// The cursor and a straddling window can use different monitors' DIP spaces.
export function dragPosition(cursor: Electron.Point, grab: Electron.Point, size: Electron.Size) {
  const direct = { x: cursor.x - grab.x, y: cursor.y - grab.y };
  if (process.platform !== 'win32') return direct;
  const displays = screen.getAllDisplays();
  if (displays.length === 1) return direct;

  const mouse = screen.dipToScreenPoint(cursor);
  let best = direct;
  let smallestError = Infinity;
  for (const display of displays) {
    const origin = screen.dipToScreenRect(null, display.bounds);
    const x = Math.round(display.bounds.x + (mouse.x - origin.x) / display.scaleFactor - grab.x);
    const y = Math.round(display.bounds.y + (mouse.y - origin.y) / display.scaleFactor - grab.y);
    // Chromium chooses the monitor for setBounds from the entire target rectangle.
    const rect = screen.dipToScreenRect(null, { x, y, ...size });
    const error = Math.hypot(rect.x + grab.x * rect.width / size.width - mouse.x,
      rect.y + grab.y * rect.height / size.height - mouse.y);
    if (error < smallestError) {
      best = { x, y };
      smallestError = error;
    }
  }
  return best;
}
