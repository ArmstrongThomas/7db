import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

const params = new URLSearchParams(window.location.search);
const monitorId = Number(params.get('monitorId') ?? '0');
const monitorWidth = Number(params.get('width') ?? '0');
const monitorHeight = Number(params.get('height') ?? '0');

const canvas = document.getElementById('overlay-canvas') as HTMLCanvasElement;
const ctx = canvas.getContext('2d')!;

let dragging = false;
let startX = 0;
let startY = 0;
let curX = 0;
let curY = 0;

function resizeCanvas(): void {
  const dpr = window.devicePixelRatio || 1;
  canvas.width = Math.round(window.innerWidth * dpr);
  canvas.height = Math.round(window.innerHeight * dpr);
  ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
  draw();
}

function getSelectionRect() {
  const x = Math.min(startX, curX);
  const y = Math.min(startY, curY);
  const w = Math.abs(curX - startX);
  const h = Math.abs(curY - startY);
  return { x, y, w, h };
}

function physicalScale(): { sx: number; sy: number } {
  const vw = Math.max(1, window.innerWidth);
  const vh = Math.max(1, window.innerHeight);
  const sx = monitorWidth > 0 ? monitorWidth / vw : window.devicePixelRatio || 1;
  const sy = monitorHeight > 0 ? monitorHeight / vh : window.devicePixelRatio || 1;
  return { sx, sy };
}

function draw(): void {
  const vw = window.innerWidth;
  const vh = window.innerHeight;
  ctx.clearRect(0, 0, vw, vh);

  // Subtle translucent dimming across the entire monitor
  ctx.fillStyle = 'rgba(0, 0, 0, 0.35)';
  ctx.fillRect(0, 0, vw, vh);

  if (dragging) {
    const { x, y, w, h } = getSelectionRect();
    if (w > 1 && h > 1) {
      // Punch a crystal-clear live cutout so the selected pixels shine through un-dimmed
      ctx.clearRect(x, y, w, h);

      ctx.strokeStyle = '#a6d47d';
      ctx.lineWidth = 2;
      ctx.strokeRect(x + 0.5, y + 0.5, w, h);

      const { sx, sy } = physicalScale();
      const pxW = Math.round(w * sx);
      const pxH = Math.round(h * sy);
      const label = `${pxW} × ${pxH}`;
      ctx.font = '600 12px system-ui, sans-serif';
      const tw = ctx.measureText(label).width;
      const bx = Math.min(x, vw - tw - 16);
      const by = y > 28 ? y - 26 : y + h + 8;
      ctx.fillStyle = 'rgba(18, 22, 20, 0.88)';
      ctx.fillRect(bx, by, tw + 12, 22);
      ctx.fillStyle = '#e8efe9';
      ctx.fillText(label, bx + 6, by + 15);
    }
  }
}

async function cancel(): Promise<void> {
  dragging = false;
  draw();
  await invoke('cancel_region_capture');
}

canvas.addEventListener('mousedown', (ev) => {
  if (ev.button === 2) {
    void cancel();
    return;
  }
  if (ev.button !== 0) return;
  dragging = true;
  startX = ev.clientX;
  startY = ev.clientY;
  curX = ev.clientX;
  curY = ev.clientY;
  draw();
});

canvas.addEventListener('mousemove', (ev) => {
  if (!dragging) return;
  curX = ev.clientX;
  curY = ev.clientY;
  draw();
});

canvas.addEventListener('mouseup', async (ev) => {
  if (!dragging || ev.button !== 0) return;
  dragging = false;
  curX = ev.clientX;
  curY = ev.clientY;

  const { x, y, w, h } = getSelectionRect();
  draw();

  if (w < 4 || h < 4) {
    await cancel();
    return;
  }

  const { sx, sy } = physicalScale();
  await invoke('complete_region_capture', {
    monitorId,
    x: Math.max(0, Math.round(x * sx)),
    y: Math.max(0, Math.round(y * sy)),
    width: Math.max(1, Math.round(w * sx)),
    height: Math.max(1, Math.round(h * sy)),
  });
});

window.addEventListener('contextmenu', (ev) => {
  ev.preventDefault();
  void cancel();
});

window.addEventListener('keydown', (ev) => {
  if (ev.key === 'Escape') {
    ev.preventDefault();
    void cancel();
  }
});

window.addEventListener('resize', resizeCanvas);

void listen('overlay-reset', () => {
  dragging = false;
  resizeCanvas();
});

resizeCanvas();
