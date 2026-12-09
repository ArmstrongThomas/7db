import { invoke } from '@tauri-apps/api/core';
import { openUrl } from '@tauri-apps/plugin-opener';

export interface ServerMeResponse {
  user: {
    id: number;
    email: string;
    api_key: string;
    role: string;
    theme: string;
    density: string;
  } | null;
  settings: {
    site_name: string;
    mail_enabled: boolean;
    webmail_url: string;
    max_file_size_mb: number;
    allowed_extensions: string[];
  };
}

interface ServerFile {
  id: number;
  slug: string;
  extension: string;
  original_name: string;
  size_bytes: number;
  view_count: number;
  created_at: string;
  deleted_at: string | null;
  url: string;
  raw_url?: string;
  download_url?: string;
}

interface PaginatedFilesResponse {
  files: ServerFile[];
  total: number;
  page: number;
  limit: number;
  total_pages: number;
}

interface WebsiteWithUrl {
  slug: string;
  title: string;
  file_count: number;
  total_bytes: number;
  updated_at: string;
  url: string;
}

interface MailOverview {
  enabled: boolean;
  webmail_url: string;
  domains: { id: string; name: string }[];
  mailboxes: {
    id: number;
    email: string;
    display_name: string | null;
    created_at: string;
  }[];
}

interface AdminOverview {
  settings: {
    site_name: string;
    public_url: string;
    registration_mode: string;
    registration_key: string;
    max_file_size_mb: number;
    slug_length: number;
    retention_days: number;
    allowed_extensions: string[];
    stalwart_api_url: string;
    stalwart_api_token: string;
    stalwart_webmail_url: string;
    stalwart_excluded_domains: string[];
    website_php_enabled: boolean;
    website_php_bin: string;
    allow_inline_html: boolean;
  };
  stats: {
    total_users: number;
    active_files: number;
    total_websites: number;
    total_mailboxes: number;
    total_bytes: number;
    total_views: number;
  };
  users: {
    id: number;
    email: string;
    role: string;
    is_banned: boolean;
    file_count: number;
    total_bytes: number;
  }[];
  audit_events: {
    created_at: string;
    actor_email: string | null;
    action: string;
    detail: string;
  }[];
}

interface AdminMailDirectory {
  enabled: boolean;
  directory: { id: string; email: string; display_name: string }[];
  tracked: { stalwart_account_id: string; owner_email: string | null }[];
}

const THEMES = [
  { id: 'earth-dark', name: 'Earth Dark', swatches: ['#181613', '#25201a', '#8fbe73'] },
  { id: 'earth-light', name: 'Earth Light', swatches: ['#f4efe6', '#fffcf7', '#567f43'] },
  { id: 'violet-dark', name: 'Violet Dark', swatches: ['#17111f', '#251c30', '#f1d94f'] },
  { id: 'violet-light', name: 'Violet Light', swatches: ['#faf6ff', '#ffffff', '#7f49c9'] },
  { id: 'contrast-dark', name: 'High Contrast Dark', swatches: ['#050505', '#121212', '#00e886'] },
  { id: 'contrast-light', name: 'High Contrast Light', swatches: ['#ffffff', '#f2f2f2', '#005fcc'] },
  { id: 'midnight-violet', name: 'Midnight Violet', swatches: ['#090b16', '#12162b', '#8b86ff'] },
  { id: 'warm-paper', name: 'Warm Paper', swatches: ['#f3ede1', '#fffbf3', '#3f7655'] },
  { id: 'terminal', name: 'Terminal', swatches: ['#020705', '#05100b', '#34f27d'] },
];

const PRESETS: Record<string, string[]> = {
  Images: ['png', 'jpg', 'jpeg', 'gif', 'webp', 'svg', 'bmp', 'ico', 'avif'],
  Video: ['mp4', 'webm', 'mov', 'mkv'],
  Audio: ['mp3', 'wav', 'ogg', 'flac', 'm4a'],
  Docs: ['txt', 'md', 'pdf', 'json', 'csv', 'log', 'xml', 'yaml', 'yml'],
  Archives: ['zip', '7z', 'tar', 'gz', 'rar'],
  '3D Models': ['glb', 'gltf', 'obj', 'stl', 'ply'],
  Flash: ['swf'],
  Code: ['rs', 'ts', 'js', 'py', 'php', 'c', 'cpp', 'h', 'go', 'sh', 'ps1', 'css', 'html'],
};

const IMG_EXTS = new Set(['png', 'jpg', 'jpeg', 'gif', 'webp', 'bmp', 'ico', 'avif']);
const VID_EXTS = new Set(['mp4', 'webm', 'mov', 'mkv']);
const AUD_EXTS = new Set(['mp3', 'wav', 'ogg', 'flac', 'm4a']);
const MODEL_EXTS = new Set(['glb', 'gltf', 'obj', 'stl', 'ply']);
const ZIP_EXTS = new Set(['zip', 'tar', 'gz', '7z', 'rar']);
const EDITABLE_TEXT_EXTS = new Set([
  'md', 'txt', 'log', 'json', 'csv', 'xml', 'yaml', 'yml', 'toml', 'rs', 'ts', 'tsx',
  'js', 'jsx', 'py', 'php', 'c', 'cpp', 'h', 'hpp', 'cs', 'go', 'java', 'kt', 'sh',
  'bash', 'ps1', 'bat', 'css', 'html', 'htm', 'sql',
]);

const el = <T extends HTMLElement>(id: string): T => {
  const node = document.getElementById(id);
  if (!node) throw new Error(`Missing element #${id}`);
  return node as T;
};

const esc = (s: unknown): string =>
  String(s ?? '')
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&#39;');

function fmtBytes(n: number): string {
  if (n >= 1073741824) return `${(n / 1073741824).toFixed(2)} GiB`;
  if (n >= 1048576) return `${(n / 1048576).toFixed(1)} MiB`;
  if (n >= 1024) return `${(n / 1024).toFixed(1)} KiB`;
  return `${n} B`;
}

async function webReq<T>(method: string, path: string, body?: unknown): Promise<T> {
  return invoke<T>('server_web_request', {
    method,
    path,
    body: body ?? null,
  });
}

export class ServerPanelController {
  public supported = false;
  public isAdmin = false;
  public mailEnabled = false;
  private webmailUrl = '';
  private editingMdId: number | null = null;
  private editingIsPlainText = false;
  private cachedFiles: ServerFile[] = [];
  private filesMeta = { total: 0, page: 1, limit: 24, total_pages: 1 };
  private viewMode: 'grid' | 'list' = (localStorage.getItem('7db_nat_view') as 'grid' | 'list') || 'grid';
  private thumbSize: 'sm' | 'md' | 'lg' = (localStorage.getItem('7db_nat_size') as 'sm' | 'md' | 'lg') || 'md';
  private previewIndex = -1;
  private searchTimer: number | undefined;
  private activeTheme: string = localStorage.getItem('7db_nat_theme') || 'earth-dark';
  private allowedExts = new Set<string>();
  private adminUsers: AdminOverview['users'] = [];
  private adminUsersPage = 1;
  private adminAudit: AdminOverview['audit_events'] = [];
  private loaded = { files: false, markdown: false, websites: false, mail: false, admin: false };
  private toast: (msg: string, kind?: 'info' | 'success' | 'error') => void;

  constructor(toast: (msg: string, kind?: 'info' | 'success' | 'error') => void) {
    this.toast = toast;
    this.applyTheme(this.activeTheme);
    this.renderThemeGrid();
    this.wireControls();
  }

  private applyTheme(themeId: string): void {
    const valid = THEMES.some((t) => t.id === themeId) ? themeId : 'earth-dark';
    this.activeTheme = valid;
    document.documentElement.dataset.theme = valid;
    localStorage.setItem('7db_nat_theme', valid);
    document.querySelectorAll<HTMLButtonElement>('#nat-theme-grid .theme-card').forEach((c) => {
      c.classList.toggle('active', c.dataset.theme === valid);
    });
  }

  private renderThemeGrid(): void {
    const grid = el('nat-theme-grid');
    grid.innerHTML = '';
    for (const t of THEMES) {
      const card = document.createElement('button');
      card.type = 'button';
      card.className = `theme-card${t.id === this.activeTheme ? ' active' : ''}`;
      card.dataset.theme = t.id;
      card.innerHTML = `<div class="swatches">${t.swatches
        .map((c) => `<span class="swatch-dot" style="background:${c}"></span>`)
        .join('')}</div><strong>${t.name}</strong>`;
      card.onclick = async () => {
        this.applyTheme(t.id);
        if (this.supported) {
          try {
            await webReq('PUT', 'web/prefs', { theme: t.id });
            this.toast(`Theme set to ${t.name} (synced to server).`, 'success');
          } catch {
            this.toast(`Theme set to ${t.name}.`, 'success');
          }
        } else {
          this.toast(`Theme set to ${t.name}.`, 'success');
        }
      };
      grid.appendChild(card);
    }
  }

  public async detectCapabilities(): Promise<boolean> {
    try {
      const me = await webReq<ServerMeResponse>('GET', 'web/me');
      if (!me?.user) {
        this.setUnsupported();
        return false;
      }
      this.supported = true;
      this.isAdmin = me.user.role === 'admin';
      this.mailEnabled = Boolean(me.settings.mail_enabled);
      this.webmailUrl = me.settings.webmail_url || '';
      if (me.user.theme) {
        this.applyTheme(me.user.theme);
      }

      document.querySelectorAll('.server-only').forEach((n) => n.classList.remove('hidden'));
      el('files-toolbar').classList.remove('hidden');
      el('nav-mail').classList.toggle('hidden', !this.mailEnabled);
      el('nav-admin').classList.toggle('hidden', !this.isAdmin);
      return true;
    } catch {
      this.setUnsupported();
      return false;
    }
  }

  private setUnsupported(): void {
    this.supported = false;
    this.isAdmin = false;
    this.mailEnabled = false;
    document.querySelectorAll('.server-only').forEach((n) => n.classList.add('hidden'));
    el('files-toolbar').classList.add('hidden');
    el('files-pagination').innerHTML = '';
    el('nav-mail').classList.add('hidden');
    el('nav-admin').classList.add('hidden');
  }

  public async loadFiles(force = true): Promise<boolean> {
    if (!this.supported) return false;
    if (!force && this.loaded.files) return true;
    this.loaded.files = true;
    const params = new URLSearchParams({
      include_deleted: el<HTMLInputElement>('files-show-trash').checked ? 'true' : 'false',
      search: el<HTMLInputElement>('files-filter').value.trim(),
      type: el<HTMLSelectElement>('files-type').value,
      sort: el<HTMLSelectElement>('files-sort').value,
      page: String(this.filesMeta.page),
      limit: el<HTMLSelectElement>('files-limit').value,
    });
    const res = await webReq<PaginatedFilesResponse | ServerFile[]>(
      'GET',
      `web/files?${params.toString()}`,
    );
    if (Array.isArray(res)) {
      this.cachedFiles = res;
      this.filesMeta = { total: res.length, page: 1, limit: 24, total_pages: 1 };
    } else {
      this.cachedFiles = res.files || [];
      this.filesMeta = {
        total: res.total || 0,
        page: res.page || 1,
        limit: res.limit || 24,
        total_pages: res.total_pages || 1,
      };
    }
    this.renderFiles();
    return true;
  }

  public async loadMarkdownLibrary(force = false): Promise<void> {
    if (!this.supported) return;
    if (!force && this.loaded.markdown) return;
    this.loaded.markdown = true;
    const res = await webReq<PaginatedFilesResponse | ServerFile[]>(
      'GET',
      'web/files?type=markdown&limit=100&page=1',
    );
    const mds = Array.isArray(res) ? res.filter((f) => f.extension === 'md') : res.files || [];
    this.renderMarkdownList(mds);
  }

  private applyGridClasses(): void {
    const container = el('history-list');
    container.className =
      'file-grid' + (this.viewMode === 'list' ? ' view-list' : ` size-${this.thumbSize}`);
    el('nat-view-grid').classList.toggle('active', this.viewMode === 'grid');
    el('nat-view-list').classList.toggle('active', this.viewMode === 'list');
    el('nat-size-group').classList.toggle('hidden', this.viewMode === 'list');
    document.querySelectorAll<HTMLButtonElement>('#nat-size-group .seg-btn').forEach((b) => {
      b.classList.toggle('active', b.dataset.size === this.thumbSize);
    });
  }

  private buildThumb(f: ServerFile): HTMLElement {
    const box = document.createElement('div');
    box.className = 'thumb-box';
    const ext = (f.extension || '').toLowerCase();
    const raw = f.raw_url || `${f.url}?raw=1`;
    if (IMG_EXTS.has(ext)) {
      const img = document.createElement('img');
      img.src = raw;
      img.alt = f.original_name;
      img.loading = 'lazy';
      box.appendChild(img);
    } else if (VID_EXTS.has(ext)) {
      const vid = document.createElement('video');
      vid.muted = true;
      vid.loop = true;
      vid.playsInline = true;
      vid.preload = 'none';
      vid.dataset.src = raw;
      box.onmouseenter = () => {
        if (!vid.src && vid.dataset.src) vid.src = vid.dataset.src;
        void vid.play().catch(() => {});
      };
      box.onmouseleave = () => vid.pause();
      box.appendChild(vid);
    } else {
      const tile = document.createElement('div');
      if (AUD_EXTS.has(ext)) {
        tile.className = 'thumb-tile tile-audio';
        tile.innerHTML = `♪<small>${ext}</small>`;
      } else if (ext === 'swf') {
        tile.className = 'thumb-tile tile-swf';
        tile.innerHTML = 'SWF<small>Flash</small>';
      } else if (ext === 'md') {
        tile.className = 'thumb-tile tile-md';
        tile.innerHTML = 'MD<small>Markdown</small>';
      } else if (MODEL_EXTS.has(ext)) {
        tile.className = 'thumb-tile tile-model';
        tile.innerHTML = `3D<small>${ext}</small>`;
      } else if (ZIP_EXTS.has(ext)) {
        tile.className = 'thumb-tile tile-zip';
        tile.innerHTML = `${ext.toUpperCase()}<small>Archive</small>`;
      } else {
        tile.className = 'thumb-tile tile-doc';
        tile.innerHTML = `${(ext || 'FILE').toUpperCase()}<small>File</small>`;
      }
      box.appendChild(tile);
    }
    const pill = document.createElement('span');
    pill.className = 'ext-pill';
    pill.textContent = (ext || 'FILE').toUpperCase();
    box.appendChild(pill);
    return box;
  }

  private renderPagination(): void {
    const bar = el('files-pagination');
    bar.innerHTML = '';
    if (!this.filesMeta.total) return;
    const start = (this.filesMeta.page - 1) * this.filesMeta.limit + 1;
    const end = Math.min(this.filesMeta.total, this.filesMeta.page * this.filesMeta.limit);
    const info = document.createElement('span');
    info.className = 'muted';
    info.textContent = `Showing ${start}–${end} of ${this.filesMeta.total} files`;
    bar.appendChild(info);

    if (this.filesMeta.total_pages <= 1) return;
    const btns = document.createElement('div');
    btns.className = 'page-btns';
    const mk = (label: string, target: number, active = false, disabled = false) => {
      const b = document.createElement('button');
      b.type = 'button';
      b.className = `btn btn-sm ${active ? 'btn-primary' : 'btn-ghost'}`;
      b.textContent = label;
      b.disabled = disabled;
      b.onclick = () => {
        this.filesMeta.page = target;
        void this.loadFiles();
        window.scrollTo({ top: 0, behavior: 'smooth' });
      };
      return b;
    };
    btns.appendChild(mk('« Prev', this.filesMeta.page - 1, false, this.filesMeta.page <= 1));
    const lo = Math.max(1, this.filesMeta.page - 2);
    const hi = Math.min(this.filesMeta.total_pages, this.filesMeta.page + 2);
    for (let p = lo; p <= hi; p++) {
      btns.appendChild(mk(String(p), p, p === this.filesMeta.page));
    }
    btns.appendChild(
      mk('Next »', this.filesMeta.page + 1, false, this.filesMeta.page >= this.filesMeta.total_pages),
    );
    bar.appendChild(btns);
  }

  private openPreviewFile(f: ServerFile, idx = -1, total = 0): void {
    this.previewIndex = idx;
    const ext = (f.extension || '').toLowerCase();
    const raw = f.raw_url || `${f.url}?raw=1`;

    el('nat-preview-title').textContent = f.original_name;
    const pos = idx >= 0 && total > 0 ? ` (${idx + 1}/${total})` : '';
    el('nat-preview-meta').textContent = `${fmtBytes(f.size_bytes)} · ${f.view_count} views · ${f.created_at}${pos}`;
    el<HTMLButtonElement>('nat-preview-prev').disabled = idx <= 0;
    el<HTMLButtonElement>('nat-preview-next').disabled = idx < 0 || idx >= total - 1;
    el('nat-preview-copy').onclick = async () => {
      await navigator.clipboard.writeText(f.url);
      this.toast('Link copied.', 'success');
    };
    el('nat-preview-dl').onclick = () => void openUrl(f.download_url || `${f.url}?download=1`);
    el('nat-preview-open').onclick = () => void openUrl(f.url);

    const editBtn = el('nat-preview-edit');
    if (f.id && EDITABLE_TEXT_EXTS.has(ext) && !f.deleted_at) {
      editBtn.classList.remove('hidden');
      editBtn.onclick = async () => {
        this.closePreview();
        try {
          const endpoint = ext === 'md' ? `web/markdown/${f.id}` : `web/text/${f.id}`;
          const doc = await webReq<{ id: number; original_name: string; content: string }>('GET', endpoint);
          this.editingMdId = doc.id;
          this.editingIsPlainText = ext !== 'md';
          el('nat-md-heading').textContent = ext === 'md' ? 'Edit Markdown' : 'Edit Text File';
          const nameInput = el<HTMLInputElement>('nat-md-filename');
          nameInput.value = doc.original_name;
          nameInput.disabled = true;
          el<HTMLTextAreaElement>('nat-md-source').value = doc.content;
          el('btn-nat-md-save').textContent = 'Save Changes';
          el('nat-md-modal').classList.remove('hidden');
        } catch (err) {
          this.toast(String(err), 'error');
        }
      };
    } else {
      editBtn.classList.add('hidden');
    }

    const body = el('nat-preview-body');
    body.innerHTML = '';
    if (IMG_EXTS.has(ext)) {
      const img = document.createElement('img');
      img.src = raw;
      img.alt = f.original_name;
      body.appendChild(img);
    } else if (VID_EXTS.has(ext)) {
      const v = document.createElement('video');
      v.src = raw;
      v.controls = true;
      v.autoplay = true;
      v.playsInline = true;
      body.appendChild(v);
    } else if (AUD_EXTS.has(ext)) {
      const a = document.createElement('audio');
      a.src = raw;
      a.controls = true;
      a.autoplay = true;
      body.appendChild(a);
    } else {
      const fr = document.createElement('iframe');
      fr.className = 'modal-frame';
      fr.src = `${f.url}?embed=1`;
      body.appendChild(fr);
    }
    el('nat-preview-modal').classList.remove('hidden');
  }

  private openPreviewAt(idx: number): void {
    if (idx < 0 || idx >= this.cachedFiles.length) return;
    this.openPreviewFile(this.cachedFiles[idx], idx, this.cachedFiles.length);
  }

  private closePreview(): void {
    this.previewIndex = -1;
    el('nat-preview-modal').classList.add('hidden');
    el('nat-preview-body').innerHTML = '';
  }

  private renderFiles(): void {
    this.applyGridClasses();
    const container = el('history-list');
    container.innerHTML = '';
    if (!this.cachedFiles.length) {
      container.innerHTML = '<p class="muted">No files matched your filters.</p>';
      this.renderPagination();
      return;
    }
    const frag = document.createDocumentFragment();
    this.cachedFiles.forEach((f, idx) => {
      const card = document.createElement('article');
      card.className = 'file-card';
      const thumb = this.buildThumb(f);
      thumb.onclick = () => this.openPreviewAt(idx);

      const body = document.createElement('div');
      body.className = 'card-body';

      const info = document.createElement('div');
      info.style.minWidth = '0';
      const title = document.createElement('div');
      title.className = 'card-title-text';
      title.title = f.original_name;
      title.textContent = f.original_name;
      title.onclick = () => this.openPreviewAt(idx);

      const meta = document.createElement('div');
      meta.className = 'card-meta-row';
      meta.innerHTML = `<span>${fmtBytes(f.size_bytes)} · ${f.view_count} views</span><span>${esc((f.created_at || '').slice(0, 10))}${f.deleted_at ? ' · TRASH' : ''}</span>`;
      info.append(title, meta);

      const actions = document.createElement('div');
      actions.className = 'card-actions';
      if (!f.deleted_at) {
        const prevBtn = document.createElement('button');
        prevBtn.className = 'btn btn-ghost btn-sm';
        prevBtn.type = 'button';
        prevBtn.textContent = 'Preview';
        prevBtn.onclick = () => this.openPreviewAt(idx);

        const copyBtn = document.createElement('button');
        copyBtn.className = 'btn btn-ghost btn-sm';
        copyBtn.type = 'button';
        copyBtn.textContent = 'Copy';
        copyBtn.onclick = async () => {
          await navigator.clipboard.writeText(f.url);
          this.toast('Link copied.', 'success');
        };

        const delBtn = document.createElement('button');
        delBtn.className = 'btn btn-danger btn-sm';
        delBtn.type = 'button';
        delBtn.textContent = 'Delete';
        delBtn.onclick = async () => {
          await webReq('POST', `web/files/${f.id}/delete`);
          this.toast('Moved to trash.', 'info');
          await this.loadFiles();
        };
        actions.append(prevBtn, copyBtn, delBtn);
      } else {
        const restBtn = document.createElement('button');
        restBtn.className = 'btn btn-ghost btn-sm';
        restBtn.type = 'button';
        restBtn.textContent = 'Restore';
        restBtn.onclick = async () => {
          await webReq('POST', `web/files/${f.id}/restore`);
          this.toast('Restored.', 'success');
          await this.loadFiles();
        };
        const purgeBtn = document.createElement('button');
        purgeBtn.className = 'btn btn-danger btn-sm';
        purgeBtn.type = 'button';
        purgeBtn.textContent = 'Purge';
        purgeBtn.onclick = async () => {
          await webReq('DELETE', `web/files/${f.id}`);
          this.toast('Permanently deleted.', 'info');
          await this.loadFiles();
        };
        actions.append(restBtn, purgeBtn);
      }
      body.append(info, actions);
      card.append(thumb, body);
      frag.appendChild(card);
    });
    container.appendChild(frag);
    this.renderPagination();
  }

  private renderMarkdownList(mds: ServerFile[]): void {
    const list = el('nat-md-list');
    list.innerHTML = '';
    if (!mds.length) {
      list.innerHTML = '<p class="muted">No Markdown files yet. Click "+ New Document" to create one.</p>';
      return;
    }
    for (const f of mds) {
      const card = document.createElement('article');
      card.className = 'entity-card';
      const title = document.createElement('div');
      title.className = 'entity-title';
      title.textContent = f.original_name;
      const sub = document.createElement('div');
      sub.className = 'muted';
      sub.textContent = `${fmtBytes(f.size_bytes)} · ${f.view_count} views · ${(f.created_at || '').slice(0, 10)}`;

      const actions = document.createElement('div');
      actions.className = 'row-actions';
      const prevBtn = document.createElement('button');
      prevBtn.className = 'btn btn-ghost btn-sm';
      prevBtn.type = 'button';
      prevBtn.textContent = 'Preview';
      prevBtn.onclick = () => this.openPreviewFile(f);

      const editBtn = document.createElement('button');
      editBtn.className = 'btn btn-primary btn-sm';
      editBtn.type = 'button';
      editBtn.textContent = 'Edit';
      editBtn.onclick = async () => {
        try {
          const doc = await webReq<{ id: number; original_name: string; content: string }>(
            'GET',
            `web/markdown/${f.id}`,
          );
          this.editingMdId = doc.id;
          el('nat-md-heading').textContent = 'Edit Markdown';
          const nameInput = el<HTMLInputElement>('nat-md-filename');
          nameInput.value = doc.original_name;
          nameInput.disabled = true;
          el<HTMLTextAreaElement>('nat-md-source').value = doc.content;
          el('btn-nat-md-save').textContent = 'Save Changes';
          el('nat-md-modal').classList.remove('hidden');
        } catch (err) {
          this.toast(String(err), 'error');
        }
      };

      const copyBtn = document.createElement('button');
      copyBtn.className = 'btn btn-ghost btn-sm';
      copyBtn.type = 'button';
      copyBtn.textContent = 'Copy';
      copyBtn.onclick = async () => {
        await navigator.clipboard.writeText(f.url);
        this.toast('Link copied.', 'success');
      };

      const openBtn = document.createElement('button');
      openBtn.className = 'btn btn-ghost btn-sm';
      openBtn.type = 'button';
      openBtn.textContent = 'Open';
      openBtn.onclick = () => void openUrl(f.url);

      actions.append(prevBtn, editBtn, copyBtn, openBtn);
      card.append(title, sub, actions);
      list.appendChild(card);
    }
  }

  public async loadWebsites(force = false): Promise<void> {
    if (!this.supported) return;
    if (!force && this.loaded.websites) return;
    this.loaded.websites = true;
    const list = el('nat-website-list');
    try {
      const sites = await webReq<WebsiteWithUrl[]>('GET', 'web/websites');
      list.innerHTML = '';
      if (!sites.length) {
        list.innerHTML = '<p class="muted">No hosted websites yet. Click "+ Publish Website" to deploy a ZIP bundle.</p>';
        return;
      }
      const siteObserver = new IntersectionObserver(
        (entries) => {
          for (const entry of entries) {
            if (!entry.isIntersecting) continue;
            const fr = entry.target as HTMLIFrameElement;
            if (fr.dataset.src && !fr.src) {
              fr.src = fr.dataset.src;
            }
            siteObserver.unobserve(fr);
          }
        },
        { rootMargin: '120px' },
      );
      const frag = document.createDocumentFragment();
      for (const s of sites) {
        const card = document.createElement('article');
        card.className = 'entity-card site-card';

        const thumb = document.createElement('div');
        thumb.className = 'site-thumb';
        thumb.title = `Click to preview ${s.slug}/`;
        const iframe = document.createElement('iframe');
        iframe.dataset.src = s.url;
        iframe.loading = 'lazy';
        iframe.tabIndex = -1;
        iframe.setAttribute('sandbox', 'allow-scripts allow-same-origin');
        siteObserver.observe(iframe);
        const badge = document.createElement('span');
        badge.className = 'site-thumb-badge';
        badge.textContent = `/${s.slug}/`;
        const refThumb = document.createElement('button');
        refThumb.type = 'button';
        refThumb.className = 'site-thumb-refresh';
        refThumb.title = 'Refresh website thumbnail';
        refThumb.textContent = '↻';
        refThumb.onclick = (e) => {
          e.stopPropagation();
          const sep = s.url.includes('?') ? '&' : '?';
          iframe.src = `${s.url}${sep}_t=${Date.now()}`;
        };
        thumb.append(iframe, refThumb, badge);
        thumb.onclick = () =>
          this.openPreviewFile({
            id: 0,
            slug: s.slug,
            extension: 'html',
            original_name: `${s.title || s.slug} (Website)`,
            size_bytes: s.total_bytes,
            view_count: s.file_count,
            created_at: (s.updated_at || '').slice(0, 10),
            deleted_at: null,
            url: s.url,
            raw_url: s.url,
            download_url: s.url,
          });

        const body = document.createElement('div');
        body.className = 'site-card-body';
        const title = document.createElement('div');
        title.className = 'entity-title';
        title.textContent = s.title || `${s.slug}/`;
        const sub = document.createElement('div');
        sub.className = 'muted';
        sub.textContent = `/${s.slug}/ · ${s.file_count} files · ${fmtBytes(s.total_bytes)}`;

        const actions = document.createElement('div');
        actions.className = 'row-actions';

        const openBtn = document.createElement('button');
        openBtn.className = 'btn btn-primary btn-sm';
        openBtn.type = 'button';
        openBtn.textContent = 'Open';
        openBtn.onclick = () => void openUrl(s.url);

        const dlBtn = document.createElement('button');
        dlBtn.className = 'btn btn-ghost btn-sm';
        dlBtn.type = 'button';
        dlBtn.textContent = 'Download ZIP';
        dlBtn.onclick = async () => {
          dlBtn.disabled = true;
          dlBtn.textContent = 'Zipping…';
          try {
            const savedPath = await invoke<string | null>('server_download_website', { slug: s.slug });
            if (savedPath) {
              this.toast(`Saved ZIP to ${savedPath}`, 'success');
            }
          } catch (err) {
            this.toast(String(err), 'error');
          } finally {
            dlBtn.disabled = false;
            dlBtn.textContent = 'Download ZIP';
          }
        };

        const copyBtn = document.createElement('button');
        copyBtn.className = 'btn btn-ghost btn-sm';
        copyBtn.type = 'button';
        copyBtn.textContent = 'Copy';
        copyBtn.onclick = async () => {
          await navigator.clipboard.writeText(s.url);
          this.toast('Website URL copied.', 'success');
        };

        const renBtn = document.createElement('button');
        renBtn.className = 'btn btn-ghost btn-sm';
        renBtn.type = 'button';
        renBtn.textContent = 'Rename';
        renBtn.onclick = async () => {
          const next = window.prompt('New website slug:', s.slug);
          if (!next || next === s.slug) return;
          try {
            await webReq('POST', `web/websites/${encodeURIComponent(s.slug)}/rename`, {
              new_slug: next,
            });
            this.toast('Website renamed.', 'success');
            await this.loadWebsites(true);
          } catch (err) {
            this.toast(String(err), 'error');
          }
        };

        const delBtn = document.createElement('button');
        delBtn.className = 'btn btn-danger btn-sm';
        delBtn.type = 'button';
        delBtn.textContent = 'Delete';
        delBtn.onclick = async () => {
          if (!window.confirm(`Delete website ${s.slug}?`)) return;
          await webReq('DELETE', `web/websites/${encodeURIComponent(s.slug)}`);
          this.toast('Website deleted.', 'info');
          await this.loadWebsites(true);
        };

        actions.append(openBtn, dlBtn, copyBtn, renBtn, delBtn);
        body.append(title, sub, actions);
        card.append(thumb, body);
        frag.appendChild(card);
      }
      list.appendChild(frag);
    } catch (err) {
      list.innerHTML = `<p class="muted">Failed to load websites: ${String(err)}</p>`;
    }
  }

  public async loadMail(force = false): Promise<void> {
    if (!this.supported || !this.mailEnabled) return;
    if (!force && this.loaded.mail) return;
    this.loaded.mail = true;
    try {
      const data = await webReq<MailOverview>('GET', 'web/mail/overview');
      this.webmailUrl = data.webmail_url || '';
      el('btn-nat-webmail').classList.toggle('hidden', !this.webmailUrl);

      const sel = el<HTMLSelectElement>('nat-mc-domain');
      sel.innerHTML = '';
      for (const d of data.domains) {
        const opt = document.createElement('option');
        opt.value = d.name;
        opt.textContent = `@${d.name}`;
        sel.appendChild(opt);
      }

      const list = el('nat-mail-list');
      list.innerHTML = '';
      if (!data.mailboxes.length) {
        list.innerHTML = '<p class="muted">No mailboxes yet. Click "+ Create Mailbox" to provision one.</p>';
        return;
      }
      for (const m of data.mailboxes) {
        const card = document.createElement('article');
        card.className = 'entity-card';
        const title = document.createElement('div');
        title.className = 'entity-title';
        title.textContent = m.email;
        const sub = document.createElement('div');
        sub.className = 'muted';
        sub.textContent = `${m.display_name || 'No display name'} · ${(m.created_at || '').slice(0, 10)}`;

        const actions = document.createElement('div');
        actions.className = 'row-actions';
        const copyBtn = document.createElement('button');
        copyBtn.className = 'btn btn-ghost btn-sm';
        copyBtn.type = 'button';
        copyBtn.textContent = 'Copy';
        copyBtn.onclick = async () => {
          await navigator.clipboard.writeText(m.email);
          this.toast(`Copied ${m.email}`, 'success');
        };
        const pwBtn = document.createElement('button');
        pwBtn.className = 'btn btn-ghost btn-sm';
        pwBtn.type = 'button';
        pwBtn.textContent = 'Password';
        pwBtn.onclick = async () => {
          const pw = window.prompt(`New password for ${m.email} (min 8 chars):`);
          if (!pw) return;
          try {
            await webReq('PATCH', `web/mail/accounts/${m.id}`, { password: pw });
            this.toast('Mailbox password updated.', 'success');
          } catch (err) {
            this.toast(String(err), 'error');
          }
        };
        const delBtn = document.createElement('button');
        delBtn.className = 'btn btn-danger btn-sm';
        delBtn.type = 'button';
        delBtn.textContent = 'Delete';
        delBtn.onclick = async () => {
          if (window.prompt(`Type ${m.email} to permanently delete:`) !== m.email) return;
          try {
            await webReq('DELETE', `web/mail/accounts/${m.id}`);
            this.toast('Mailbox deleted.', 'info');
            await this.loadMail(true);
          } catch (err) {
            this.toast(String(err), 'error');
          }
        };
        actions.append(copyBtn, pwBtn, delBtn);
        card.append(title, sub, actions);
        list.appendChild(card);
      }
    } catch (err) {
      this.toast(String(err), 'error');
    }
  }

  private renderExtensionCards(): void {
    const grid = el('nat-ext-category-cards');
    grid.innerHTML = '';
    const known = new Set<string>();
    for (const [label, exts] of Object.entries(PRESETS)) {
      exts.forEach((x) => known.add(x));
      const allOn = exts.every((x) => this.allowedExts.has(x));
      const card = document.createElement('div');
      card.className = 'ext-cat-card';
      const head = document.createElement('div');
      head.className = 'pane-head';
      head.style.marginBottom = '0';
      const h = document.createElement('strong');
      h.textContent = label;
      const tog = document.createElement('button');
      tog.type = 'button';
      tog.className = 'btn btn-ghost btn-sm';
      tog.textContent = allOn ? 'Clear' : 'All';
      tog.onclick = () => {
        for (const x of exts) {
          if (allOn) this.allowedExts.delete(x);
          else this.allowedExts.add(x);
        }
        this.renderExtensionCards();
      };
      head.append(h, tog);

      const chips = document.createElement('div');
      chips.className = 'ext-chips';
      for (const x of exts) {
        const chip = document.createElement('button');
        chip.type = 'button';
        chip.className = `ext-chip${this.allowedExts.has(x) ? ' on' : ''}`;
        chip.textContent = `.${x}`;
        chip.onclick = () => {
          if (this.allowedExts.has(x)) this.allowedExts.delete(x);
          else this.allowedExts.add(x);
          this.renderExtensionCards();
        };
        chips.appendChild(chip);
      }
      card.append(head, chips);
      grid.appendChild(card);
    }

    const customWrap = el('nat-custom-ext-pills');
    customWrap.innerHTML = '';
    const customs = Array.from(this.allowedExts).filter((x) => !known.has(x)).sort();
    for (const x of customs) {
      const chip = document.createElement('button');
      chip.type = 'button';
      chip.className = 'ext-chip on';
      chip.textContent = `.${x} ×`;
      chip.onclick = () => {
        this.allowedExts.delete(x);
        this.renderExtensionCards();
      };
      customWrap.appendChild(chip);
    }
  }

  private renderAdminUsers(): void {
    const q = el<HTMLInputElement>('nat-adm-user-search').value.trim().toLowerCase();
    const filter = el<HTMLSelectElement>('nat-adm-user-filter').value;
    const filtered = this.adminUsers.filter((u) => {
      if (q && !u.email.toLowerCase().includes(q)) return false;
      if (filter === 'admin' && u.role !== 'admin') return false;
      if (filter === 'banned' && !u.is_banned) return false;
      return true;
    });
    const perPage = 15;
    const totalPages = Math.max(1, Math.ceil(filtered.length / perPage));
    if (this.adminUsersPage > totalPages) this.adminUsersPage = totalPages;
    const slice = filtered.slice((this.adminUsersPage - 1) * perPage, this.adminUsersPage * perPage);

    const usersEl = el('nat-admin-users');
    usersEl.innerHTML = '';
    if (!slice.length) {
      usersEl.innerHTML = '<p class="muted">No users matched.</p>';
    }
    for (const u of slice) {
      const row = document.createElement('div');
      row.className = 'history-row';
      const meta = document.createElement('div');
      meta.className = 'history-meta';
      meta.innerHTML = `<span class="history-name"></span><span class="history-sub">${u.role} · ${u.file_count} files · ${fmtBytes(u.total_bytes)}${u.is_banned ? ' · BANNED' : ''}</span>`;
      meta.firstElementChild!.textContent = u.email;
      const actions = document.createElement('div');
      actions.className = 'history-actions';

      const roleBtn = document.createElement('button');
      roleBtn.className = 'btn btn-ghost btn-sm';
      roleBtn.type = 'button';
      roleBtn.textContent = u.role === 'admin' ? 'Make User' : 'Make Admin';
      roleBtn.onclick = async () => {
        await webReq('PATCH', `web/admin/users/${u.id}`, {
          role: u.role === 'admin' ? 'user' : 'admin',
        });
        this.toast('Updated role.', 'success');
        await this.loadAdmin(true);
      };

      const banBtn = document.createElement('button');
      banBtn.className = 'btn btn-danger btn-sm';
      banBtn.type = 'button';
      banBtn.textContent = u.is_banned ? 'Unban' : 'Ban';
      banBtn.onclick = async () => {
        try {
          await webReq('PATCH', `web/admin/users/${u.id}`, { is_banned: !u.is_banned });
          this.toast('Updated user status.', 'info');
          await this.loadAdmin(true);
        } catch (err) {
          this.toast(String(err), 'error');
        }
      };
      actions.append(roleBtn, banBtn);
      row.append(meta, actions);
      usersEl.appendChild(row);
    }

    const pager = el('nat-admin-users-pager');
    pager.innerHTML = `<span class="muted">${filtered.length} user(s) · page ${this.adminUsersPage}/${totalPages}</span>`;
    if (totalPages > 1) {
      const btns = document.createElement('div');
      btns.className = 'page-btns';
      const prev = document.createElement('button');
      prev.type = 'button';
      prev.className = 'btn btn-ghost btn-sm';
      prev.textContent = '« Prev';
      prev.disabled = this.adminUsersPage <= 1;
      prev.onclick = () => {
        this.adminUsersPage--;
        this.renderAdminUsers();
      };
      const next = document.createElement('button');
      next.type = 'button';
      next.className = 'btn btn-ghost btn-sm';
      next.textContent = 'Next »';
      next.disabled = this.adminUsersPage >= totalPages;
      next.onclick = () => {
        this.adminUsersPage++;
        this.renderAdminUsers();
      };
      btns.append(prev, next);
      pager.appendChild(btns);
    }
  }

  private renderAdminAudit(): void {
    const q = el<HTMLInputElement>('nat-adm-audit-search').value.trim().toLowerCase();
    const auditEl = el('nat-admin-audit');
    auditEl.innerHTML = '';
    const filtered = this.adminAudit.filter((ev) => {
      if (!q) return true;
      return `${ev.action} ${ev.actor_email || ''} ${ev.detail}`.toLowerCase().includes(q);
    });
    if (!filtered.length) {
      auditEl.innerHTML = '<p class="muted">No audit events matched.</p>';
      return;
    }
    for (const ev of filtered) {
      const row = document.createElement('div');
      row.className = 'history-row';
      row.innerHTML = `<div class="history-meta"><span class="history-name">${esc(ev.action)}</span><span class="history-sub">${esc(ev.created_at)} · ${esc(ev.actor_email || '—')} · ${esc(ev.detail)}</span></div>`;
      auditEl.appendChild(row);
    }
  }

  private async saveAdminSettings(): Promise<void> {
    const excl = el<HTMLInputElement>('nat-adm-st-excl')
      .value.split(/[\s,]+/)
      .map((s) => s.trim().toLowerCase())
      .filter(Boolean);
    await webReq('PUT', 'web/admin/settings', {
      site_name: el<HTMLInputElement>('nat-adm-site').value.trim(),
      public_url: el<HTMLInputElement>('nat-adm-url').value.trim(),
      registration_mode: el<HTMLSelectElement>('nat-adm-reg-mode').value,
      registration_key: el<HTMLInputElement>('nat-adm-reg-key').value.trim(),
      max_file_size_mb: Number(el<HTMLInputElement>('nat-adm-max-mb').value) || 100,
      slug_length: Number(el<HTMLInputElement>('nat-adm-slug-len').value) || 6,
      retention_days: Number(el<HTMLInputElement>('nat-adm-retention').value) || 30,
      allowed_extensions: Array.from(this.allowedExts),
      stalwart_api_url: el<HTMLInputElement>('nat-adm-st-url').value.trim(),
      stalwart_api_token: el<HTMLInputElement>('nat-adm-st-token').value.trim(),
      stalwart_webmail_url: el<HTMLInputElement>('nat-adm-st-webmail').value.trim(),
      stalwart_excluded_domains: excl,
      website_php_enabled: el<HTMLInputElement>('nat-adm-ws-php').checked,
      website_php_bin: el<HTMLInputElement>('nat-adm-ws-php-bin').value.trim() || 'php-cgi',
      allow_inline_html: el<HTMLInputElement>('nat-adm-allow-html').checked,
    });
    this.toast('Server settings saved live!', 'success');
    await this.detectCapabilities();
    await this.loadAdmin(true);
  }

  public async loadAdmin(force = false): Promise<void> {
    if (!this.supported || !this.isAdmin) return;
    if (!force && this.loaded.admin) return;
    this.loaded.admin = true;
    try {
      const data = await webReq<AdminOverview>('GET', 'web/admin/overview');
      const s = data.stats;
      el('nat-admin-stats').innerHTML = `
        <div class="stat-card"><strong>${s.total_users}</strong><span class="muted">Users</span></div>
        <div class="stat-card"><strong>${s.active_files}</strong><span class="muted">Files</span></div>
        <div class="stat-card"><strong>${s.total_websites}</strong><span class="muted">Websites</span></div>
        <div class="stat-card"><strong>${s.total_mailboxes}</strong><span class="muted">Mailboxes</span></div>
        <div class="stat-card"><strong>${fmtBytes(s.total_bytes)}</strong><span class="muted">Storage</span></div>
        <div class="stat-card"><strong>${s.total_views}</strong><span class="muted">Views</span></div>
      `;

      const c = data.settings;
      el<HTMLInputElement>('nat-adm-site').value = c.site_name;
      el<HTMLInputElement>('nat-adm-url').value = c.public_url;
      el<HTMLSelectElement>('nat-adm-reg-mode').value = c.registration_mode;
      el<HTMLInputElement>('nat-adm-reg-key').value = c.registration_key;
      el<HTMLInputElement>('nat-adm-max-mb').value = String(c.max_file_size_mb);
      el<HTMLInputElement>('nat-adm-slug-len').value = String(c.slug_length);
      el<HTMLInputElement>('nat-adm-retention').value = String(c.retention_days);
      this.allowedExts = new Set((c.allowed_extensions || []).map((x) => x.toLowerCase()));
      this.renderExtensionCards();
      el<HTMLInputElement>('nat-adm-st-url').value = c.stalwart_api_url || '';
      el<HTMLInputElement>('nat-adm-st-token').value = c.stalwart_api_token || '';
      el<HTMLInputElement>('nat-adm-st-webmail').value = c.stalwart_webmail_url || '';
      el<HTMLInputElement>('nat-adm-st-excl').value = (c.stalwart_excluded_domains || []).join(', ');
      el<HTMLInputElement>('nat-adm-ws-php').checked = Boolean(c.website_php_enabled);
      el<HTMLInputElement>('nat-adm-ws-php-bin').value = c.website_php_bin || 'php-cgi';
      el<HTMLInputElement>('nat-adm-allow-html').checked = Boolean(c.allow_inline_html);

      this.adminUsers = data.users || [];
      this.renderAdminUsers();
      this.adminAudit = data.audit_events || [];
      this.renderAdminAudit();

      const mailDir = await webReq<AdminMailDirectory>('GET', 'web/admin/mail');
      el('nat-subtab-mail').classList.toggle('hidden', !mailDir.enabled);
      if (mailDir.enabled) {
        const trackedMap = new Map(mailDir.tracked.map((t) => [t.stalwart_account_id, t.owner_email || '']));
        const mailEl = el('nat-admin-mail');
        mailEl.innerHTML = '';
        for (const acc of mailDir.directory) {
          const row = document.createElement('div');
          row.className = 'history-row';
          const meta = document.createElement('div');
          meta.className = 'history-meta';
          meta.innerHTML = `<span class="history-name"></span><span class="history-sub">${acc.display_name || '—'}</span>`;
          meta.firstElementChild!.textContent = acc.email;
          const actions = document.createElement('div');
          actions.className = 'history-actions';
          const input = document.createElement('input');
          input.type = 'text';
          input.placeholder = 'owner@domain';
          input.value = trackedMap.get(acc.id) || '';
          input.style.width = '170px';
          const assignBtn = document.createElement('button');
          assignBtn.className = 'btn btn-ghost btn-sm';
          assignBtn.type = 'button';
          assignBtn.textContent = 'Assign';
          assignBtn.onclick = async () => {
            try {
              await webReq('POST', 'web/admin/mail/assign', {
                stalwart_account_id: acc.id,
                email: acc.email,
                display_name: acc.display_name,
                owner_email: input.value.trim() || null,
              });
              this.toast('Mailbox owner updated.', 'success');
              await this.loadAdmin();
            } catch (err) {
              this.toast(String(err), 'error');
            }
          };
          actions.append(input, assignBtn);
          row.append(meta, actions);
          mailEl.appendChild(row);
        }
      }
    } catch (err) {
      this.toast(String(err), 'error');
    }
  }

  private wireControls(): void {
    el('files-filter').oninput = () => {
      window.clearTimeout(this.searchTimer);
      this.searchTimer = window.setTimeout(() => {
        this.filesMeta.page = 1;
        void this.loadFiles();
      }, 220);
    };
    el('files-type').onchange = () => {
      this.filesMeta.page = 1;
      void this.loadFiles();
    };
    el('files-sort').onchange = () => {
      this.filesMeta.page = 1;
      void this.loadFiles();
    };
    el('files-limit').onchange = () => {
      this.filesMeta.page = 1;
      void this.loadFiles();
    };
    el('files-show-trash').onchange = () => {
      this.filesMeta.page = 1;
      void this.loadFiles();
    };
    el('nat-view-grid').onclick = () => {
      this.viewMode = 'grid';
      localStorage.setItem('7db_nat_view', 'grid');
      this.applyGridClasses();
    };
    el('nat-view-list').onclick = () => {
      this.viewMode = 'list';
      localStorage.setItem('7db_nat_view', 'list');
      this.applyGridClasses();
    };
    document.querySelectorAll<HTMLButtonElement>('#nat-size-group .seg-btn').forEach((b) => {
      b.onclick = () => {
        this.thumbSize = (b.dataset.size as 'sm' | 'md' | 'lg') || 'md';
        localStorage.setItem('7db_nat_size', this.thumbSize);
        this.applyGridClasses();
      };
    });

    el('nat-preview-prev').onclick = () => this.openPreviewAt(this.previewIndex - 1);
    el('nat-preview-next').onclick = () => this.openPreviewAt(this.previewIndex + 1);
    el('nat-preview-close').onclick = () => this.closePreview();
    el('nat-preview-modal').onclick = (ev) => {
      if (ev.target === el('nat-preview-modal')) this.closePreview();
    };
    window.addEventListener('keydown', (ev) => {
      if (this.previewIndex < 0) return;
      if (ev.key === 'Escape') this.closePreview();
      else if (ev.key === 'ArrowLeft' && this.previewIndex > 0)
        this.openPreviewAt(this.previewIndex - 1);
      else if (ev.key === 'ArrowRight' && this.previewIndex < this.cachedFiles.length - 1)
        this.openPreviewAt(this.previewIndex + 1);
    });

    el('btn-refresh-md').onclick = () => void this.loadMarkdownLibrary(true);
    el('btn-refresh-websites').onclick = () => void this.loadWebsites(true);
    el('btn-refresh-mail').onclick = () => void this.loadMail(true);
    el('btn-nat-webmail').onclick = () => {
      if (this.webmailUrl) void openUrl(this.webmailUrl);
    };

    el('btn-nat-md-new').onclick = () => {
      this.editingMdId = null;
      this.editingIsPlainText = false;
      el('nat-md-heading').textContent = 'New Markdown Document';
      const nameInput = el<HTMLInputElement>('nat-md-filename');
      nameInput.disabled = false;
      nameInput.value = '';
      el<HTMLTextAreaElement>('nat-md-source').value = '';
      el('btn-nat-md-save').textContent = 'Publish';
      el('nat-md-modal').classList.remove('hidden');
    };
    el('btn-nat-md-close').onclick = () => el('nat-md-modal').classList.add('hidden');
    el('nat-md-modal').onclick = (ev) => {
      if (ev.target === el('nat-md-modal')) el('nat-md-modal').classList.add('hidden');
    };

    el('btn-nat-md-save').onclick = async () => {
      const content = el<HTMLTextAreaElement>('nat-md-source').value;
      try {
        if (this.editingMdId !== null) {
          const endpoint = this.editingIsPlainText
            ? `web/text/${this.editingMdId}`
            : `web/markdown/${this.editingMdId}`;
          await webReq('PUT', endpoint, { content });
          this.toast('File saved (backup created).', 'success');
        } else {
          const filename = el<HTMLInputElement>('nat-md-filename').value.trim() || 'untitled.md';
          const res = await webReq<{ url: string }>('POST', 'web/markdown', { filename, content });
          this.toast(`Published: ${res.url}`, 'success');
        }
        el('nat-md-modal').classList.add('hidden');
        if (this.editingIsPlainText) await this.loadFiles(true);
        else await this.loadMarkdownLibrary(true);
      } catch (err) {
        this.toast(String(err), 'error');
      }
    };

    el('btn-nat-ws-new').onclick = () => el('nat-ws-modal').classList.remove('hidden');
    el('btn-nat-ws-close').onclick = () => el('nat-ws-modal').classList.add('hidden');
    el('nat-ws-modal').onclick = (ev) => {
      if (ev.target === el('nat-ws-modal')) el('nat-ws-modal').classList.add('hidden');
    };

    el<HTMLFormElement>('nat-website-form').onsubmit = async (ev) => {
      ev.preventDefault();
      const input = el<HTMLInputElement>('nat-ws-zip');
      const file = input.files?.[0];
      if (!file) return;
      try {
        const bytes = Array.from(new Uint8Array(await file.arrayBuffer()));
        const res = await invoke<{ url: string }>('server_publish_website', {
          slug: el<HTMLInputElement>('nat-ws-slug').value.trim(),
          title: el<HTMLInputElement>('nat-ws-title').value.trim(),
          zipFilename: file.name,
          zipBytes: bytes,
        });
        this.toast(`Published website: ${res.url}`, 'success');
        el<HTMLInputElement>('nat-ws-slug').value = '';
        el<HTMLInputElement>('nat-ws-title').value = '';
        input.value = '';
        el('nat-ws-modal').classList.add('hidden');
        await this.loadWebsites(true);
      } catch (err) {
        this.toast(String(err), 'error');
      }
    };

    el('btn-nat-mail-new').onclick = () => el('nat-mail-modal').classList.remove('hidden');
    el('btn-nat-mail-close').onclick = () => el('nat-mail-modal').classList.add('hidden');
    el('nat-mail-modal').onclick = (ev) => {
      if (ev.target === el('nat-mail-modal')) el('nat-mail-modal').classList.add('hidden');
    };

    el<HTMLFormElement>('nat-mail-form').onsubmit = async (ev) => {
      ev.preventDefault();
      try {
        const res = await webReq<{ email: string }>('POST', 'web/mail/accounts', {
          local_part: el<HTMLInputElement>('nat-mc-local').value.trim(),
          domain: el<HTMLSelectElement>('nat-mc-domain').value,
          display_name: el<HTMLInputElement>('nat-mc-display').value.trim(),
          password: el<HTMLInputElement>('nat-mc-pass').value,
        });
        this.toast(`Created mailbox: ${res.email}`, 'success');
        el<HTMLInputElement>('nat-mc-local').value = '';
        el<HTMLInputElement>('nat-mc-display').value = '';
        el<HTMLInputElement>('nat-mc-pass').value = '';
        el('nat-mail-modal').classList.add('hidden');
        await this.loadMail(true);
      } catch (err) {
        this.toast(String(err), 'error');
      }
    };

    // Admin sub-tabs
    document.querySelectorAll<HTMLButtonElement>('#pane-admin .subtab').forEach((btn) => {
      btn.onclick = () => {
        const target = btn.dataset.sub;
        document.querySelectorAll<HTMLButtonElement>('#pane-admin .subtab').forEach((b) => {
          b.classList.toggle('active', b === btn);
        });
        document.querySelectorAll<HTMLElement>('.nat-admin-sub').forEach((p) => {
          p.classList.toggle('hidden', p.dataset.sub !== target);
        });
      };
    });

    el('btn-nat-add-ext').onclick = () => {
      const inp = el<HTMLInputElement>('nat-adm-custom-ext');
      const parts = inp.value
        .split(/[\s,]+/)
        .map((s) => s.replace(/^\.+/, '').trim().toLowerCase())
        .filter(Boolean);
      for (const p of parts) this.allowedExts.add(p);
      inp.value = '';
      this.renderExtensionCards();
    };
    el('btn-nat-save-exts').onclick = async () => {
      try {
        await this.saveAdminSettings();
      } catch (err) {
        this.toast(String(err), 'error');
      }
    };
    el('nat-adm-user-search').oninput = () => {
      this.adminUsersPage = 1;
      this.renderAdminUsers();
    };
    el('nat-adm-user-filter').onchange = () => {
      this.adminUsersPage = 1;
      this.renderAdminUsers();
    };
    el('nat-adm-audit-search').oninput = () => this.renderAdminAudit();

    el('btn-nat-adm-check-update').onclick = async () => {
      try {
        const res = await webReq<{
          current_version: string;
          latest_version: string | null;
          update_available: boolean;
          release_url: string | null;
          notes?: string | null;
        }>('GET', 'web/admin/check-update');
        const installBtn = el<HTMLButtonElement>('btn-nat-adm-install-update');
        if (res.update_available) {
          this.toast(
            `Server update v${res.latest_version} available (current v${res.current_version}).`,
            'success',
          );
          installBtn.textContent = `Install v${res.latest_version}`;
          installBtn.classList.remove('hidden');
        } else if (res.latest_version) {
          this.toast(`Server is up to date (v${res.current_version}).`, 'info');
          installBtn.classList.add('hidden');
        } else {
          this.toast(
            `Server v${res.current_version} (no GitHub releases published yet).`,
            'info',
          );
        }
      } catch (err) {
        this.toast(`Server update check failed: ${String(err)}`, 'error');
      }
    };

    el('btn-nat-adm-install-update').onclick = async () => {
      if (!window.confirm('Download and install the latest server binary and restart the server?')) return;
      const btn = el<HTMLButtonElement>('btn-nat-adm-install-update');
      btn.disabled = true;
      btn.textContent = 'Updating…';
      try {
        const res = await webReq<{ message?: string }>('POST', 'web/admin/install-update');
        this.toast(res.message || 'Server updated and restarting!', 'success');
        btn.classList.add('hidden');
      } catch (err) {
        this.toast(`Server update failed: ${String(err)}`, 'error');
      } finally {
        btn.disabled = false;
        btn.textContent = 'Install Server Update';
      }
    };

    el<HTMLFormElement>('nat-admin-settings-form').onsubmit = async (ev) => {
      ev.preventDefault();
      try {
        await this.saveAdminSettings();
      } catch (err) {
        this.toast(String(err), 'error');
      }
    };
  }
}
