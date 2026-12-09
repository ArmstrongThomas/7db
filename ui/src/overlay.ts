import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

interface AnnotatedCropPayload {
  data_url: string;
  width: number;
  height: number;
}

type Tool = 'redact' | 'arrow' | 'box' | 'highlight';

interface AnnotationOp {
  tool: Tool;
  color: string;
  x1: number;
  y1: number;
  x2: number;
  y2: number;
}

const params = new URLSearchParams(window.location.search);
const monitorId = Number(params.get('monitorId') ?? '0');
const monitorWidth = Number(params.get('width') ?? '0');
const monitorHeight = Number(params.get('height') ?? '0');

const selectCanvas = document.getElementById('overlay-canvas') as HTMLCanvasElement;
const selectCtx = selectCanvas.getContext('2d')!;
const selectBar = document.getElementById('select-bar')!;
const btnToggleAnnotate = document.getElementById('btn-toggle-annotate') as HTMLButtonElement;

const annotateStage = document.getElementById('annotate-stage')!;
const annotateCanvas = document.getElementById('annotate-canvas') as HTMLCanvasElement;
const annotateCtx = annotateCanvas.getContext('2d')!;

let mode: 'select' | 'annotate' = 'select';
let annotateBeforeUpload = false;

let dragging = false;
let startX = 0;
let startY = 0;
let curX = 0;
let curY = 0;

// Annotation state
let baseImage: HTMLImageElement | null = null;
let currentTool: Tool = 'redact';
let currentColor = '#ff5c5c';
let ops: AnnotationOp[] = [];
let drawingOp: AnnotationOp | null = null;

function resizeSelectCanvas(): void {
  const dpr = window.devicePixelRatio || 1;
  selectCanvas.width = Math.round(window.innerWidth * dpr);
  selectCanvas.height = Math.round(window.innerHeight * dpr);
  selectCtx.setTransform(dpr, 0, 0, dpr, 0, 0);
  drawSelect();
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

function drawSelect(): void {
  const vw = window.innerWidth;
  const vh = window.innerHeight;
  selectCtx.clearRect(0, 0, vw, vh);

  selectCtx.fillStyle = 'rgba(0, 0, 0, 0.35)';
  selectCtx.fillRect(0, 0, vw, vh);

  if (dragging) {
    const { x, y, w, h } = getSelectionRect();
    if (w > 1 && h > 1) {
      selectCtx.clearRect(x, y, w, h);
      selectCtx.strokeStyle = '#a6d47d';
      selectCtx.lineWidth = 2;
      selectCtx.strokeRect(x + 0.5, y + 0.5, w, h);

      const { sx, sy } = physicalScale();
      const pxW = Math.round(w * sx);
      const pxH = Math.round(h * sy);
      const label = `${pxW} × ${pxH}`;
      selectCtx.font = '600 12px system-ui, sans-serif';
      const tw = selectCtx.measureText(label).width;
      const bx = Math.min(x, vw - tw - 16);
      const by = y > 28 ? y - 26 : y + h + 8;
      selectCtx.fillStyle = 'rgba(18, 22, 20, 0.88)';
      selectCtx.fillRect(bx, by, tw + 12, 22);
      selectCtx.fillStyle = '#e8efe9';
      selectCtx.fillText(label, bx + 6, by + 15);
    }
  }
}

function resetToSelectMode(): void {
  mode = 'select';
  dragging = false;
  drawingOp = null;
  ops = [];
  baseImage = null;
  annotateStage.classList.add('hidden');
  selectBar.classList.remove('hidden');
  selectCanvas.classList.remove('hidden');
  resizeSelectCanvas();
}

function applyPixelate(ctx: CanvasRenderingContext2D, x: number, y: number, w: number, h: number): void {
  const rx = Math.max(0, Math.floor(Math.min(x, x + w)));
  const ry = Math.max(0, Math.floor(Math.min(y, y + h)));
  const rw = Math.min(annotateCanvas.width - rx, Math.ceil(Math.abs(w)));
  const rh = Math.min(annotateCanvas.height - ry, Math.ceil(Math.abs(h)));
  if (rw < 2 || rh < 2) return;

  const block = Math.max(8, Math.round(Math.min(rw, rh) / 10));
  const imgData = ctx.getImageData(rx, ry, rw, rh);
  const data = imgData.data;

  for (let by = 0; by < rh; by += block) {
    for (let bx = 0; bx < rw; bx += block) {
      let r = 0;
      let g = 0;
      let b = 0;
      let count = 0;
      const maxY = Math.min(rh, by + block);
      const maxX = Math.min(rw, bx + block);
      for (let py = by; py < maxY; py++) {
        for (let px = bx; px < maxX; px++) {
          const i = (py * rw + px) * 4;
          r += data[i];
          g += data[i + 1];
          b += data[i + 2];
          count++;
        }
      }
      if (count === 0) continue;
      const ar = Math.round(r / count);
      const ag = Math.round(g / count);
      const ab = Math.round(b / count);
      for (let py = by; py < maxY; py++) {
        for (let px = bx; px < maxX; px++) {
          const i = (py * rw + px) * 4;
          data[i] = ar;
          data[i + 1] = ag;
          data[i + 2] = ab;
        }
      }
    }
  }
  ctx.putImageData(imgData, rx, ry);
}

function drawArrow(ctx: CanvasRenderingContext2D, x1: number, y1: number, x2: number, y2: number, color: string): void {
  const angle = Math.atan2(y2 - y1, x2 - x1);
  const headLen = 18;
  ctx.save();
  ctx.strokeStyle = color;
  ctx.fillStyle = color;
  ctx.lineWidth = 4;
  ctx.lineCap = 'round';
  ctx.beginPath();
  ctx.moveTo(x1, y1);
  ctx.lineTo(x2, y2);
  ctx.stroke();

  ctx.beginPath();
  ctx.moveTo(x2, y2);
  ctx.lineTo(x2 - headLen * Math.cos(angle - Math.PI / 6), y2 - headLen * Math.sin(angle - Math.PI / 6));
  ctx.lineTo(x2 - headLen * Math.cos(angle + Math.PI / 6), y2 - headLen * Math.sin(angle + Math.PI / 6));
  ctx.closePath();
  ctx.fill();
  ctx.restore();
}

function renderAnnotationCanvas(): void {
  if (!baseImage) return;
  annotateCtx.clearRect(0, 0, annotateCanvas.width, annotateCanvas.height);
  annotateCtx.drawImage(baseImage, 0, 0);

  const allOps = drawingOp ? [...ops, drawingOp] : ops;
  for (const op of allOps) {
    const w = op.x2 - op.x1;
    const h = op.y2 - op.y1;
    if (op.tool === 'redact') {
      applyPixelate(annotateCtx, op.x1, op.y1, w, h);
    } else if (op.tool === 'box') {
      annotateCtx.save();
      annotateCtx.strokeStyle = op.color;
      annotateCtx.lineWidth = 4;
      annotateCtx.strokeRect(op.x1, op.y1, w, h);
      annotateCtx.restore();
    } else if (op.tool === 'highlight') {
      annotateCtx.save();
      annotateCtx.fillStyle = op.color;
      annotateCtx.globalAlpha = 0.32;
      annotateCtx.fillRect(op.x1, op.y1, w, h);
      annotateCtx.restore();
    } else if (op.tool === 'arrow') {
      drawArrow(annotateCtx, op.x1, op.y1, op.x2, op.y2, op.color);
    }
  }
}

function canvasPoint(ev: MouseEvent): { x: number; y: number } {
  const rect = annotateCanvas.getBoundingClientRect();
  const sx = annotateCanvas.width / Math.max(1, rect.width);
  const sy = annotateCanvas.height / Math.max(1, rect.height);
  return {
    x: Math.max(0, Math.min(annotateCanvas.width, (ev.clientX - rect.left) * sx)),
    y: Math.max(0, Math.min(annotateCanvas.height, (ev.clientY - rect.top) * sy)),
  };
}

async function enterAnnotationMode(crop: AnnotatedCropPayload): Promise<void> {
  mode = 'annotate';
  ops = [];
  drawingOp = null;
  annotateCanvas.width = crop.width;
  annotateCanvas.height = crop.height;

  const img = new Image();
  await new Promise<void>((resolve, reject) => {
    img.onload = () => resolve();
    img.onerror = () => reject(new Error('Failed to load crop image'));
    img.src = crop.data_url;
  });
  baseImage = img;

  selectBar.classList.add('hidden');
  selectCanvas.classList.add('hidden');
  annotateStage.classList.remove('hidden');
  renderAnnotationCanvas();
}

async function uploadAnnotated(): Promise<void> {
  if (mode !== 'annotate' || !baseImage) return;
  const blob = await new Promise<Blob | null>((resolve) =>
    annotateCanvas.toBlob((b) => resolve(b), 'image/png'),
  );
  if (!blob) return;
  const bytes = Array.from(new Uint8Array(await blob.arrayBuffer()));
  resetToSelectMode();
  await invoke('upload_annotated_region', { pngBytes: bytes });
}

async function cancel(): Promise<void> {
  resetToSelectMode();
  await invoke('cancel_region_capture');
}

btnToggleAnnotate.addEventListener('mousedown', (ev) => ev.stopPropagation());
btnToggleAnnotate.addEventListener('click', (ev) => {
  ev.stopPropagation();
  annotateBeforeUpload = !annotateBeforeUpload;
  btnToggleAnnotate.textContent = annotateBeforeUpload ? 'Annotate: On' : 'Annotate: Off';
  btnToggleAnnotate.classList.toggle('active', annotateBeforeUpload);
});

selectCanvas.addEventListener('mousedown', (ev) => {
  if (mode !== 'select') return;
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
  drawSelect();
});

selectCanvas.addEventListener('mousemove', (ev) => {
  if (mode !== 'select' || !dragging) return;
  curX = ev.clientX;
  curY = ev.clientY;
  drawSelect();
});

selectCanvas.addEventListener('mouseup', async (ev) => {
  if (mode !== 'select' || !dragging || ev.button !== 0) return;
  dragging = false;
  curX = ev.clientX;
  curY = ev.clientY;

  const { x, y, w, h } = getSelectionRect();
  drawSelect();

  if (w < 4 || h < 4) {
    await cancel();
    return;
  }

  const { sx, sy } = physicalScale();
  const payload = {
    monitorId,
    x: Math.max(0, Math.round(x * sx)),
    y: Math.max(0, Math.round(y * sy)),
    width: Math.max(1, Math.round(w * sx)),
    height: Math.max(1, Math.round(h * sy)),
  };

  if (annotateBeforeUpload || ev.altKey) {
    try {
      const crop = await invoke<AnnotatedCropPayload>('capture_region_for_annotation', payload);
      await enterAnnotationMode(crop);
    } catch {
      await cancel();
    }
  } else {
    await invoke('complete_region_capture', payload);
  }
});

annotateCanvas.addEventListener('mousedown', (ev) => {
  if (mode !== 'annotate' || ev.button !== 0) return;
  const pt = canvasPoint(ev);
  drawingOp = {
    tool: currentTool,
    color: currentColor,
    x1: pt.x,
    y1: pt.y,
    x2: pt.x,
    y2: pt.y,
  };
  renderAnnotationCanvas();
});

annotateCanvas.addEventListener('mousemove', (ev) => {
  if (mode !== 'annotate' || !drawingOp) return;
  const pt = canvasPoint(ev);
  drawingOp.x2 = pt.x;
  drawingOp.y2 = pt.y;
  renderAnnotationCanvas();
});

window.addEventListener('mouseup', () => {
  if (mode !== 'annotate' || !drawingOp) return;
  const dx = Math.abs(drawingOp.x2 - drawingOp.x1);
  const dy = Math.abs(drawingOp.y2 - drawingOp.y1);
  if (dx > 2 || dy > 2) {
    ops.push(drawingOp);
  }
  drawingOp = null;
  renderAnnotationCanvas();
});

document.querySelectorAll<HTMLButtonElement>('.tool-btn').forEach((btn) => {
  btn.onclick = () => {
    currentTool = (btn.dataset.tool as Tool) || 'redact';
    document.querySelectorAll('.tool-btn').forEach((b) => b.classList.toggle('active', b === btn));
  };
});

document.querySelectorAll<HTMLButtonElement>('.swatch').forEach((btn) => {
  btn.onclick = () => {
    currentColor = btn.dataset.color || '#ff5c5c';
    document.querySelectorAll('.swatch').forEach((b) => b.classList.toggle('active', b === btn));
  };
});

document.getElementById('btn-undo')!.onclick = () => {
  ops.pop();
  renderAnnotationCanvas();
};

document.getElementById('btn-upload-annotated')!.onclick = () => void uploadAnnotated();
document.getElementById('btn-cancel-annotated')!.onclick = () => void cancel();

window.addEventListener('contextmenu', (ev) => {
  ev.preventDefault();
  if (mode === 'select') {
    void cancel();
  }
});

window.addEventListener('keydown', (ev) => {
  if (ev.key === 'Escape') {
    ev.preventDefault();
    void cancel();
  } else if (mode === 'annotate' && ev.key === 'Enter') {
    ev.preventDefault();
    void uploadAnnotated();
  } else if (mode === 'annotate' && (ev.ctrlKey || ev.metaKey) && ev.key.toLowerCase() === 'z') {
    ev.preventDefault();
    ops.pop();
    renderAnnotationCanvas();
  }
});

window.addEventListener('resize', resizeSelectCanvas);

void listen('overlay-reset', () => {
  resetToSelectMode();
});

resizeSelectCanvas();
