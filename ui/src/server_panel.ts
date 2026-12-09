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

const PRESETS: Record<string, string[]> = {
  Images: ['png', 'jpg', 'jpeg', 'gif', 'webp', 'svg', 'bmp', 'ico', 'avif'],
  Video: ['mp4', 'webm', 'mov', 'mkv'],
  Audio: ['mp3', 'wav', 'ogg', 'flac', 'm4a'],
  Docs: ['txt', 'md', 'pdf', 'json', 'csv', 'log', 'xml', 'yaml', 'yml'],
  Archives: ['zip', 'tar', 'gz', '7z', 'rar'],
  '3D Models': ['glb', 'gltf', 'obj', 'stl', 'ply'],
  Flash: ['swf'],
  Code: ['rs', 'ts', 'js', 'py', 'php', 'c', 'cpp', 'h', 'go', 'sh', 'ps1', 'css', 'html'],
};

const el = <T extends HTMLElement>(id: string): T => {
  const node = document.getElementById(id);
  if (!node) throw new Error(`Missing element #${id}`);
  return node as T;
};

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
  private cachedFiles: ServerFile[] = [];
  private toast: (msg: string, kind?: 'info' | 'success' | 'error') => void;

  constructor(toast: (msg: string, kind?: 'info' | 'success' | 'error') => void) {
    this.toast = toast;
    this.wireControls();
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

      document.querySelectorAll('.server-only').forEach((n) => n.classList.remove('hidden'));
      el('files-filter').classList.remove('hidden');
      el('files-trash-wrap').classList.remove('hidden');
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
    el('files-filter').classList.add('hidden');
    el('files-trash-wrap').classList.add('hidden');
    el('nav-mail').classList.add('hidden');
    el('nav-admin').classList.add('hidden');
  }

  public async loadFiles(): Promise<boolean> {
    if (!this.supported) return false;
    const inc = el<HTMLInputElement>('files-show-trash').checked ? 'true' : 'false';
    this.cachedFiles = await webReq<ServerFile[]>('GET', `web/files?include_deleted=${inc}`);
    this.renderFiles();
    this.renderMarkdownList();
    return true;
  }

  private renderFiles(): void {
    const q = el<HTMLInputElement>('files-filter').value.trim().toLowerCase();
    const container = el('history-list');
    container.innerHTML = '';
    const items = this.cachedFiles.filter(
      (f) => !q || f.original_name.toLowerCase().includes(q) || f.slug.toLowerCase().includes(q),
    );
    if (!items.length) {
      container.innerHTML = '<p class="muted">No files found.</p>';
      return;
    }
    for (const f of items) {
      const row = document.createElement('div');
      row.className = 'history-row';

      const meta = document.createElement('div');
      meta.className = 'history-meta';
      const name = document.createElement('span');
      name.className = 'history-name';
      name.textContent = f.original_name;
      const sub = document.createElement('span');
      sub.className = 'history-sub';
      sub.textContent = `${fmtBytes(f.size_bytes)} · ${f.view_count} views · ${f.created_at}${f.deleted_at ? ' · IN TRASH' : ''}`;
      meta.append(name, sub);

      const actions = document.createElement('div');
      actions.className = 'history-actions';
      if (!f.deleted_at) {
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

        const delBtn = document.createElement('button');
        delBtn.className = 'btn btn-danger btn-sm';
        delBtn.type = 'button';
        delBtn.textContent = 'Delete';
        delBtn.onclick = async () => {
          await webReq('POST', `web/files/${f.id}/delete`);
          this.toast('Moved to trash.', 'info');
          await this.loadFiles();
        };
        actions.append(copyBtn, openBtn, delBtn);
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
      row.append(meta, actions);
      container.appendChild(row);
    }
  }

  private renderMarkdownList(): void {
    const list = el('nat-md-list');
    list.innerHTML = '';
    const mds = this.cachedFiles.filter((f) => !f.deleted_at && f.extension === 'md');
    if (!mds.length) {
      list.innerHTML = '<p class="muted">No Markdown files yet.</p>';
      return;
    }
    for (const f of mds) {
      const row = document.createElement('div');
      row.className = 'history-row';
      const meta = document.createElement('div');
      meta.className = 'history-meta';
      meta.innerHTML = `<span class="history-name"></span><span class="history-sub">${fmtBytes(f.size_bytes)} · ${f.created_at}</span>`;
      meta.firstElementChild!.textContent = f.original_name;

      const actions = document.createElement('div');
      actions.className = 'history-actions';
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
          el('nat-md-heading').textContent = `Editing: ${doc.original_name}`;
          const nameInput = el<HTMLInputElement>('nat-md-filename');
          nameInput.value = doc.original_name;
          nameInput.disabled = true;
          el<HTMLTextAreaElement>('nat-md-source').value = doc.content;
          el('btn-nat-md-save').textContent = 'Save Changes';
        } catch (err) {
          this.toast(String(err), 'error');
        }
      };

      const openBtn = document.createElement('button');
      openBtn.className = 'btn btn-ghost btn-sm';
      openBtn.type = 'button';
      openBtn.textContent = 'Open';
      openBtn.onclick = () => void openUrl(f.url);

      actions.append(editBtn, openBtn);
      row.append(meta, actions);
      list.appendChild(row);
    }
  }

  public async loadWebsites(): Promise<void> {
    if (!this.supported) return;
    const list = el('nat-website-list');
    try {
      const sites = await webReq<WebsiteWithUrl[]>('GET', 'web/websites');
      list.innerHTML = '';
      if (!sites.length) {
        list.innerHTML = '<p class="muted">No hosted websites yet.</p>';
        return;
      }
      for (const s of sites) {
        const row = document.createElement('div');
        row.className = 'history-row';
        const meta = document.createElement('div');
        meta.className = 'history-meta';
        meta.innerHTML = `<span class="history-name"></span><span class="history-sub">${s.file_count} files · ${fmtBytes(s.total_bytes)} · ${s.updated_at}</span>`;
        meta.firstElementChild!.textContent = `${s.slug}/`;

        const actions = document.createElement('div');
        actions.className = 'history-actions';

        const openBtn = document.createElement('button');
        openBtn.className = 'btn btn-ghost btn-sm';
        openBtn.type = 'button';
        openBtn.textContent = 'Open';
        openBtn.onclick = () => void openUrl(s.url);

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
            await this.loadWebsites();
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
          await this.loadWebsites();
        };

        actions.append(openBtn, copyBtn, renBtn, delBtn);
        row.append(meta, actions);
        list.appendChild(row);
      }
    } catch (err) {
      list.innerHTML = `<p class="muted">Failed to load websites: ${String(err)}</p>`;
    }
  }

  public async loadMail(): Promise<void> {
    if (!this.supported || !this.mailEnabled) return;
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
        list.innerHTML = '<p class="muted">No mailboxes assigned to your account.</p>';
        return;
      }
      for (const m of data.mailboxes) {
        const row = document.createElement('div');
        row.className = 'history-row';
        const meta = document.createElement('div');
        meta.className = 'history-meta';
        meta.innerHTML = `<span class="history-name"></span><span class="history-sub">${m.display_name || 'No display name'} · ${m.created_at}</span>`;
        meta.firstElementChild!.textContent = m.email;

        const actions = document.createElement('div');
        actions.className = 'history-actions';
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
            await this.loadMail();
          } catch (err) {
            this.toast(String(err), 'error');
          }
        };
        actions.append(copyBtn, pwBtn, delBtn);
        row.append(meta, actions);
        list.appendChild(row);
      }
    } catch (err) {
      this.toast(String(err), 'error');
    }
  }

  public async loadAdmin(): Promise<void> {
    if (!this.supported || !this.isAdmin) return;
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
      el<HTMLTextAreaElement>('nat-adm-exts').value = c.allowed_extensions.join(', ');
      el<HTMLInputElement>('nat-adm-st-url').value = c.stalwart_api_url || '';
      el<HTMLInputElement>('nat-adm-st-token').value = c.stalwart_api_token || '';
      el<HTMLInputElement>('nat-adm-st-webmail').value = c.stalwart_webmail_url || '';
      el<HTMLInputElement>('nat-adm-st-excl').value = (c.stalwart_excluded_domains || []).join(', ');

      const usersEl = el('nat-admin-users');
      usersEl.innerHTML = '';
      for (const u of data.users) {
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
          await this.loadAdmin();
        };

        const banBtn = document.createElement('button');
        banBtn.className = 'btn btn-danger btn-sm';
        banBtn.type = 'button';
        banBtn.textContent = u.is_banned ? 'Unban' : 'Ban';
        banBtn.onclick = async () => {
          try {
            await webReq('PATCH', `web/admin/users/${u.id}`, { is_banned: !u.is_banned });
            this.toast('Updated user status.', 'info');
            await this.loadAdmin();
          } catch (err) {
            this.toast(String(err), 'error');
          }
        };
        actions.append(roleBtn, banBtn);
        row.append(meta, actions);
        usersEl.appendChild(row);
      }

      const auditEl = el('nat-admin-audit');
      auditEl.innerHTML = '';
      for (const ev of data.audit_events || []) {
        const row = document.createElement('div');
        row.className = 'history-row';
        row.innerHTML = `<div class="history-meta"><span class="history-name">${ev.action}</span><span class="history-sub">${ev.created_at} · ${ev.actor_email || '—'} · ${ev.detail}</span></div>`;
        auditEl.appendChild(row);
      }

      const mailDir = await webReq<AdminMailDirectory>('GET', 'web/admin/mail');
      el('nat-admin-mail-panel').classList.toggle('hidden', !mailDir.enabled);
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
    el('files-filter').oninput = () => this.renderFiles();
    el('files-show-trash').onchange = () => void this.loadFiles();
    el('btn-refresh-md').onclick = () => void this.loadFiles();
    el('btn-refresh-websites').onclick = () => void this.loadWebsites();
    el('btn-refresh-mail').onclick = () => void this.loadMail();
    el('btn-nat-webmail').onclick = () => {
      if (this.webmailUrl) void openUrl(this.webmailUrl);
    };

    el('btn-nat-md-new').onclick = () => {
      this.editingMdId = null;
      el('nat-md-heading').textContent = 'Create Markdown Document';
      const nameInput = el<HTMLInputElement>('nat-md-filename');
      nameInput.disabled = false;
      nameInput.value = '';
      el<HTMLTextAreaElement>('nat-md-source').value = '';
      el('btn-nat-md-save').textContent = 'Publish Markdown';
    };

    el('btn-nat-md-save').onclick = async () => {
      const content = el<HTMLTextAreaElement>('nat-md-source').value;
      try {
        if (this.editingMdId !== null) {
          await webReq('PUT', `web/markdown/${this.editingMdId}`, { content });
          this.toast('Markdown updated (backup saved).', 'success');
        } else {
          const filename = el<HTMLInputElement>('nat-md-filename').value.trim() || 'untitled.md';
          const res = await webReq<{ url: string }>('POST', 'web/markdown', { filename, content });
          this.toast(`Published: ${res.url}`, 'success');
          el('btn-nat-md-new').click();
        }
        await this.loadFiles();
      } catch (err) {
        this.toast(String(err), 'error');
      }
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
        await this.loadWebsites();
      } catch (err) {
        this.toast(String(err), 'error');
      }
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
        await this.loadMail();
      } catch (err) {
        this.toast(String(err), 'error');
      }
    };

    const presetRow = el('nat-ext-presets');
    for (const [label, exts] of Object.entries(PRESETS)) {
      const btn = document.createElement('button');
      btn.type = 'button';
      btn.className = 'btn btn-ghost btn-sm';
      btn.textContent = `+ ${label}`;
      btn.onclick = () => {
        const box = el<HTMLTextAreaElement>('nat-adm-exts');
        const cur = new Set(
          box.value
            .split(/[\s,]+/)
            .map((s) => s.trim().toLowerCase())
            .filter(Boolean),
        );
        const all = exts.every((x) => cur.has(x));
        for (const x of exts) {
          if (all) cur.delete(x);
          else cur.add(x);
        }
        box.value = Array.from(cur).join(', ');
      };
      presetRow.appendChild(btn);
    }

    el('btn-nat-adm-check-update').onclick = async () => {
      try {
        const res = await webReq<{
          current_version: string;
          latest_version: string | null;
          update_available: boolean;
          release_url: string | null;
        }>('GET', 'web/admin/check-update');
        if (res.update_available) {
          this.toast(
            `Server update v${res.latest_version} available (current v${res.current_version}).`,
            'success',
          );
          if (res.release_url) void openUrl(res.release_url);
        } else if (res.latest_version) {
          this.toast(`Server is up to date (v${res.current_version}).`, 'info');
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

    el<HTMLFormElement>('nat-admin-settings-form').onsubmit = async (ev) => {
      ev.preventDefault();
      try {
        const exts = el<HTMLTextAreaElement>('nat-adm-exts')
          .value.split(/[\s,]+/)
          .map((s) => s.trim().toLowerCase())
          .filter(Boolean);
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
          allowed_extensions: exts,
          stalwart_api_url: el<HTMLInputElement>('nat-adm-st-url').value.trim(),
          stalwart_api_token: el<HTMLInputElement>('nat-adm-st-token').value.trim(),
          stalwart_webmail_url: el<HTMLInputElement>('nat-adm-st-webmail').value.trim(),
          stalwart_excluded_domains: excl,
        });
        this.toast('Server settings saved live!', 'success');
        await this.detectCapabilities();
        await this.loadAdmin();
      } catch (err) {
        this.toast(String(err), 'error');
      }
    };
  }
}
