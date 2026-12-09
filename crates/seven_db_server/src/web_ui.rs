use axum::response::Html;

pub async fn index_page() -> Html<&'static str> {
    Html(APP_HTML)
}

const APP_HTML: &str = r##"<!doctype html>
<html lang="en" data-theme="earth-dark" data-density="comfortable">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width,initial-scale=1" />
<title>7DataBin — Self-Hosted File Host</title>
<script src="https://cdn.jsdelivr.net/npm/marked/marked.min.js"></script>
<script src="https://cdn.jsdelivr.net/npm/dompurify/dist/purify.min.js"></script>
<style>
:root {
  color-scheme: dark;
  --bg: #141815;
  --panel: #1c221e;
  --panel-alt: #232b26;
  --border: #313d35;
  --text: #e8efe9;
  --muted: #98a89d;
  --accent: #a6d47d;
  --accent-ink: #13200d;
  --danger: #e06c75;
  --radius: 10px;
  --pad: 16px;
  --gap: 14px;
}
html[data-theme="earth-light"] {
  color-scheme: light;
  --bg: #f3f5f1; --panel: #ffffff; --panel-alt: #e9eee6; --border: #cfd9ca;
  --text: #1c241e; --muted: #5a6b5f; --accent: #3d7a2d; --accent-ink: #ffffff; --danger: #c43e49;
}
html[data-theme="midnight-violet"] {
  --bg: #12101a; --panel: #1a1726; --panel-alt: #241f35; --border: #383052;
  --text: #eeeaff; --muted: #a399c2; --accent: #b392f0; --accent-ink: #160e26;
}
html[data-theme="warm-paper"] {
  color-scheme: light;
  --bg: #f7f2e8; --panel: #fffdf8; --panel-alt: #efe7d8; --border: #d9ccb6;
  --text: #2a241c; --muted: #6e6252; --accent: #9a5b25; --accent-ink: #ffffff; --danger: #b53a3a;
}
html[data-theme="terminal"] {
  --bg: #080c08; --panel: #0e140e; --panel-alt: #131c13; --border: #1e381e;
  --text: #c7f9cc; --muted: #6ca872; --accent: #52f268; --accent-ink: #061408;
}
html[data-density="minimal"] { --pad: 10px; --gap: 8px; }
html[data-density="compact"] { --pad: 12px; --gap: 10px; }
html[data-density="spacious"] { --pad: 22px; --gap: 18px; }

* { box-sizing: border-box; }
body { margin: 0; background: var(--bg); color: var(--text); font: 14px/1.5 system-ui, -apple-system, sans-serif; }
.hidden { display: none !important; }
.wrap { max-width: 1120px; margin: 0 auto; padding: 20px; display: flex; flex-direction: column; gap: var(--gap); }
header { display: flex; align-items: center; justify-content: space-between; gap: 12px; padding-bottom: 12px; border-bottom: 1px solid var(--border); flex-wrap: wrap; }
.brand { display: flex; align-items: center; gap: 10px; }
.badge { width: 36px; height: 36px; border-radius: 8px; display: grid; place-items: center; background: var(--accent); color: var(--accent-ink); font-weight: 800; }
h1 { margin: 0; font-size: 18px; }
h2 { margin: 0 0 10px; font-size: 16px; }
.muted { color: var(--muted); font-size: 12.5px; margin: 0; }
.row { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
.panel { background: var(--panel); border: 1px solid var(--border); border-radius: var(--radius); padding: var(--pad); }
.tabs { display: flex; gap: 6px; flex-wrap: wrap; }
.tab { background: transparent; color: var(--muted); border: 1px solid transparent; border-radius: 8px; padding: 7px 14px; font-weight: 600; cursor: pointer; }
.tab.active { background: var(--panel-alt); color: var(--text); border-color: var(--border); }
.btn { border-radius: 8px; padding: 7px 13px; font: inherit; font-weight: 600; cursor: pointer; border: 1px solid var(--border); background: var(--panel-alt); color: var(--text); text-decoration: none; display: inline-flex; align-items: center; }
.btn.primary { background: var(--accent); color: var(--accent-ink); border-color: var(--accent); }
.btn.danger { background: transparent; color: var(--danger); border-color: rgba(224,108,117,.45); }
.btn.sm { padding: 4px 9px; font-size: 12px; }
.pill { padding: 3px 9px; border-radius: 999px; font-size: 12px; background: var(--panel-alt); border: 1px solid var(--border); color: var(--accent); }
.toast { padding: 10px 14px; border-radius: var(--radius); border: 1px solid var(--border); background: var(--panel-alt); }
.toast.error { border-color: rgba(224,108,117,.6); color: #f4b4b9; }
.toast.ok { border-color: rgba(166,212,125,.6); color: var(--accent); }
.grid2 { display: grid; grid-template-columns: repeat(auto-fit, minmax(220px, 1fr)); gap: 12px; }
.stats { display: grid; grid-template-columns: repeat(auto-fit, minmax(135px, 1fr)); gap: 10px; }
.stat { background: var(--panel-alt); border: 1px solid var(--border); border-radius: 8px; padding: 12px; }
.stat strong { display: block; font-size: 20px; color: var(--accent); }
label { display: flex; flex-direction: column; gap: 4px; font-size: 12.5px; color: var(--muted); }
input, select, textarea { background: var(--bg); color: var(--text); border: 1px solid var(--border); border-radius: 7px; padding: 8px 10px; font: inherit; }
textarea { min-height: 76px; resize: vertical; }
.dropzone { border: 1.5px dashed var(--border); border-radius: var(--radius); padding: 24px; text-align: center; cursor: pointer; }
.dropzone.drag { border-color: var(--accent); }
.list { display: flex; flex-direction: column; gap: 8px; }
.item { display: flex; align-items: center; justify-content: space-between; gap: 12px; padding: 10px 12px; background: var(--panel-alt); border: 1px solid var(--border); border-radius: 8px; flex-wrap: wrap; }
.item a { color: var(--accent); text-decoration: none; font-weight: 600; word-break: break-all; }
.preset-row { display: flex; flex-wrap: wrap; gap: 6px; margin-bottom: 8px; }
table { width: 100%; border-collapse: collapse; font-size: 13px; }
th, td { text-align: left; padding: 8px; border-bottom: 1px solid var(--border); }
th { color: var(--muted); font-weight: 600; }
code { background: var(--bg); padding: 2px 6px; border-radius: 5px; font-size: 12px; }
.modal-backdrop { position: fixed; inset: 0; background: rgba(0,0,0,.78); display: grid; place-items: center; z-index: 100; padding: 16px; }
.modal-card { width: min(1080px, 96vw); height: min(760px, 90vh); background: var(--panel); border: 1px solid var(--border); border-radius: 12px; display: flex; flex-direction: column; overflow: hidden; }
.modal-head { display: flex; align-items: center; justify-content: space-between; gap: 10px; padding: 10px 14px; border-bottom: 1px solid var(--border); }
.modal-frame { flex: 1; width: 100%; border: 0; background: var(--bg); }
.md-split { display: grid; grid-template-columns: 1fr 1fr; gap: 12px; }
@media (max-width: 760px) { .md-split { grid-template-columns: 1fr; } }
.md-preview { background: var(--bg); border: 1px solid var(--border); border-radius: 7px; padding: 12px 16px; min-height: 280px; overflow: auto; }
.md-preview a { color: var(--accent); }
</style>
</head>
<body>
<div class="wrap">
  <header>
    <div class="brand">
      <span class="badge">7DB</span>
      <div>
        <h1 id="site-title">7DataBin</h1>
        <p class="muted">Self-hosted file, Markdown, website &amp; mail platform</p>
      </div>
    </div>
    <div class="row">
      <span id="user-pill" class="pill hidden"></span>
      <button id="btn-logout" class="btn hidden" type="button">Sign Out</button>
    </div>
  </header>

  <div id="toast" class="toast hidden"></div>

  <!-- Auth Card -->
  <section id="auth-section" class="panel hidden" style="max-width:440px;margin:20px auto;width:100%;">
    <div id="first-run-note" class="toast ok hidden" style="margin-bottom:12px;">
      Welcome! The first account registered automatically becomes the Server Admin.
    </div>
    <div class="tabs" style="margin-bottom:12px;">
      <button id="tab-login" class="tab active" type="button">Sign In</button>
      <button id="tab-reg" class="tab" type="button">Create Account</button>
    </div>
    <form id="auth-form" style="display:flex;flex-direction:column;gap:12px;">
      <label><span>Email</span><input id="auth-email" type="email" required /></label>
      <label><span>Password</span><input id="auth-pass" type="password" minlength="6" required /></label>
      <label id="reg-key-wrap" class="hidden"><span>Registration Key</span><input id="auth-regkey" type="password" /></label>
      <button id="auth-btn" class="btn primary" type="submit">Sign In</button>
    </form>
  </section>

  <!-- Main Workspace -->
  <main id="app-section" class="hidden" style="display:flex;flex-direction:column;gap:var(--gap);">
    <nav class="tabs">
      <button class="tab active" data-pane="files" type="button">My Files</button>
      <button class="tab" data-pane="markdown" type="button">Markdown</button>
      <button class="tab" data-pane="websites" type="button">Websites</button>
      <button id="tab-mail" class="tab hidden" data-pane="mail" type="button">Mail</button>
      <button class="tab" data-pane="account" type="button">Account &amp; Theme</button>
      <button id="tab-admin" class="tab hidden" data-pane="admin" type="button">Admin Panel</button>
    </nav>

    <!-- Files Pane -->
    <section id="pane-files" class="panel" style="display:flex;flex-direction:column;gap:14px;">
      <div id="dropzone" class="dropzone">
        <input id="file-input" type="file" hidden />
        <strong>Drop a file here</strong> or click to upload
        <p id="upload-limits" class="muted" style="margin-top:4px;"></p>
      </div>
      <div class="row" style="justify-content:space-between;">
        <div class="row">
          <input id="file-search" type="text" placeholder="Filter files…" style="width:220px;" />
          <label style="flex-direction:row;align-items:center;gap:6px;cursor:pointer;">
            <input id="show-trash" type="checkbox" />
            <span>Show Trash</span>
          </label>
        </div>
        <button id="btn-refresh-files" class="btn sm" type="button">Refresh</button>
      </div>
      <div id="file-list" class="list"></div>
    </section>

    <!-- Markdown Library & Editor Pane -->
    <section id="pane-markdown" class="hidden" style="display:flex;flex-direction:column;gap:var(--gap);">
      <div class="panel" style="display:flex;flex-direction:column;gap:12px;">
        <div class="row" style="justify-content:space-between;">
          <h2 id="md-editor-heading" style="margin:0;">Create Markdown Document</h2>
          <button id="btn-md-new" class="btn sm" type="button">New Draft</button>
        </div>
        <div class="row">
          <input id="md-filename" type="text" placeholder="notes.md" style="flex:1;min-width:200px;" />
          <button id="btn-md-save" class="btn primary" type="button">Publish Markdown</button>
        </div>
        <div class="md-split">
          <textarea id="md-source" style="min-height:280px;font-family:ui-monospace,Consolas,monospace;" placeholder="# Write Markdown here…"></textarea>
          <div id="md-live-preview" class="md-preview"></div>
        </div>
      </div>
      <div class="panel">
        <h2>Your Markdown Library</h2>
        <div id="md-list" class="list"></div>
      </div>
    </section>

    <!-- Hosted Websites Pane -->
    <section id="pane-websites" class="hidden" style="display:flex;flex-direction:column;gap:var(--gap);">
      <form id="website-form" class="panel" style="display:flex;flex-direction:column;gap:12px;">
        <h2>Publish or Update Static Website (.zip)</h2>
        <p class="muted">Upload a ZIP archive (up to 2,000 files / 100 MiB extracted). Served at <code>/&lt;site-name&gt;/</code> with <code>index.html</code> and companion assets (CSS, JS, images, 3D models).</p>
        <div class="grid2">
          <label><span>Site Slug (optional, e.g. my-gallery)</span><input id="ws-slug" type="text" placeholder="auto-generated if blank" /></label>
          <label><span>Title (optional)</span><input id="ws-title" type="text" placeholder="My Site" /></label>
          <label><span>ZIP Package</span><input id="ws-zip" type="file" accept=".zip" required /></label>
        </div>
        <div><button class="btn primary" type="submit">Publish Website</button></div>
      </form>
      <div class="panel">
        <h2>Your Hosted Websites</h2>
        <div id="website-list" class="list"></div>
      </div>
    </section>

    <!-- Stalwart Mail Pane -->
    <section id="pane-mail" class="hidden" style="display:flex;flex-direction:column;gap:var(--gap);">
      <div class="panel">
        <div class="row" style="justify-content:space-between;margin-bottom:10px;">
          <h2 style="margin:0;">Your Mailboxes</h2>
          <a id="btn-open-webmail" class="btn primary sm hidden" href="#" target="_blank" rel="noopener">Open Webmail</a>
        </div>
        <div id="mail-list" class="list"></div>
      </div>
      <form id="mail-create-form" class="panel" style="display:flex;flex-direction:column;gap:12px;">
        <h2>Create Mailbox</h2>
        <div class="grid2">
          <label><span>Local Part (before @)</span><input id="mc-local" type="text" placeholder="alex" required /></label>
          <label><span>Domain</span><select id="mc-domain" required></select></label>
          <label><span>Display Name</span><input id="mc-display" type="text" placeholder="Alex" /></label>
          <label><span>Password (min 8 chars)</span><input id="mc-pass" type="password" minlength="8" required /></label>
        </div>
        <div><button class="btn primary" type="submit">Create Mailbox</button></div>
      </form>
    </section>

    <!-- Account & Theme Pane -->
    <section id="pane-account" class="panel hidden" style="display:flex;flex-direction:column;gap:14px;">
      <h2>Desktop / Mobile Client Connection</h2>
      <p class="muted">Point your 7DataBin desktop or Android client at this server URL and sign in with your email and password.</p>
      <div class="row"><span>Server URL:</span><code id="acct-server-url"></code></div>
      <div class="row">
        <span>API Key:</span>
        <code id="acct-api-key"></code>
        <button id="btn-copy-key" class="btn sm" type="button">Copy</button>
        <button id="btn-reroll-key" class="btn danger sm" type="button">Reroll Key</button>
      </div>
      <hr style="border:0;border-top:1px solid var(--border);width:100%;" />
      <h2>Appearance</h2>
      <div class="grid2">
        <label>
          <span>Theme</span>
          <select id="pref-theme">
            <option value="earth-dark">Earth Dark</option>
            <option value="earth-light">Earth Light</option>
            <option value="midnight-violet">Midnight Violet</option>
            <option value="warm-paper">Warm Paper</option>
            <option value="terminal">Terminal</option>
          </select>
        </label>
        <label>
          <span>Density</span>
          <select id="pref-density">
            <option value="minimal">Minimal</option>
            <option value="compact">Compact</option>
            <option value="comfortable">Comfortable</option>
            <option value="spacious">Spacious</option>
          </select>
        </label>
      </div>
    </section>

    <!-- Admin Panel Pane -->
    <section id="pane-admin" class="hidden" style="display:flex;flex-direction:column;gap:var(--gap);">
      <div id="admin-stats" class="stats"></div>

      <form id="admin-settings-form" class="panel" style="display:flex;flex-direction:column;gap:14px;">
        <h2>Server, Upload Policy &amp; Optional Stalwart Mail</h2>
        <div class="grid2">
          <label><span>Site Name</span><input id="adm-site-name" type="text" required /></label>
          <label><span>Public Base URL</span><input id="adm-public-url" type="url" required /></label>
          <label>
            <span>Registration Mode</span>
            <select id="adm-reg-mode">
              <option value="open">Open (anyone can register)</option>
              <option value="key">Registration Key Required</option>
              <option value="closed">Closed</option>
            </select>
          </label>
          <label><span>Registration Key</span><input id="adm-reg-key" type="text" placeholder="Secret invite code" /></label>
          <label><span>Max Upload Size (MiB)</span><input id="adm-max-mb" type="number" min="1" max="2048" required /></label>
          <label><span>Short Link Length (4–16)</span><input id="adm-slug-len" type="number" min="4" max="16" required /></label>
          <label><span>Trash Retention (Days)</span><input id="adm-retention" type="number" min="1" max="3650" required /></label>
        </div>

        <div>
          <p class="muted" style="margin-bottom:6px;">Allowed File Extensions (toggle presets or edit comma-separated list):</p>
          <div id="ext-presets" class="preset-row"></div>
          <textarea id="adm-extensions" placeholder="png, jpg, webp, mp4, pdf, zip, glb, swf"></textarea>
        </div>

        <h2 style="margin-top:6px;">Stalwart Mail Integration (Optional)</h2>
        <div class="grid2">
          <label><span>Stalwart JMAP URL</span><input id="adm-st-url" type="url" placeholder="https://mail.example.com/jmap" /></label>
          <label><span>Stalwart API Token</span><input id="adm-st-token" type="password" placeholder="Bearer token" /></label>
          <label><span>Webmail URL</span><input id="adm-st-webmail" type="url" placeholder="https://webmail.example.com" /></label>
          <label><span>Excluded Domains (comma-separated)</span><input id="adm-st-excl" type="text" placeholder="mail.example.com" /></label>
        </div>

        <div class="row">
          <button class="btn primary" type="submit">Save Server Settings</button>
          <button id="btn-adm-check-update" class="btn" type="button">Check Server Updates</button>
        </div>
      </form>

      <div class="panel">
        <h2>Users</h2>
        <div style="overflow-x:auto;">
          <table>
            <thead><tr><th>Email</th><th>Role</th><th>Files</th><th>Storage</th><th>Status</th><th>Actions</th></tr></thead>
            <tbody id="admin-users-body"></tbody>
          </table>
        </div>
      </div>

      <div id="admin-mail-panel" class="panel hidden">
        <h2>Stalwart Mail Ownership Directory</h2>
        <div style="overflow-x:auto;">
          <table>
            <thead><tr><th>Mailbox</th><th>Display Name</th><th>Assigned Owner</th><th>Action</th></tr></thead>
            <tbody id="admin-mail-body"></tbody>
          </table>
        </div>
      </div>

      <div class="panel">
        <h2>Recent Audit Log</h2>
        <div style="overflow-x:auto;">
          <table>
            <thead><tr><th>Time</th><th>Actor</th><th>Action</th><th>Detail</th></tr></thead>
            <tbody id="admin-audit-body"></tbody>
          </table>
        </div>
      </div>
    </section>
  </main>
</div>

<div id="preview-modal" class="modal-backdrop hidden">
  <div class="modal-card">
    <div class="modal-head">
      <strong id="preview-title">Preview</strong>
      <div class="row">
        <a id="preview-open-tab" class="btn sm" href="#" target="_blank" rel="noopener">Open in Tab</a>
        <button id="preview-close" class="btn sm" type="button">Close</button>
      </div>
    </div>
    <iframe id="preview-frame" class="modal-frame" src="about:blank"></iframe>
  </div>
</div>

<script>
const $ = (id) => document.getElementById(id);
const PRESETS = {
  Images: ['png','jpg','jpeg','gif','webp','svg','bmp','ico','avif'],
  Video: ['mp4','webm','mov','mkv'],
  Audio: ['mp3','wav','ogg','flac','m4a'],
  Docs: ['txt','md','pdf','json','csv','log','xml','yaml','yml'],
  Archives: ['zip','tar','gz','7z','rar'],
  '3D Models': ['glb','gltf','obj','stl','ply'],
  Flash: ['swf'],
  Code: ['rs','ts','js','py','php','c','cpp','h','go','sh','ps1','css','html']
};

let me = null;
let authMode = 'login';
let allFiles = [];
let editingMdId = null;

function toast(msg, kind = 'ok') {
  const t = $('toast');
  t.textContent = msg;
  t.className = 'toast ' + kind;
  t.classList.remove('hidden');
  clearTimeout(window._t);
  window._t = setTimeout(() => t.classList.add('hidden'), 4500);
}

function fmtBytes(n) {
  if (n >= 1073741824) return (n / 1073741824).toFixed(2) + ' GiB';
  if (n >= 1048576) return (n / 1048576).toFixed(1) + ' MiB';
  if (n >= 1024) return (n / 1024).toFixed(1) + ' KiB';
  return n + ' B';
}

async function api(path, opts = {}) {
  const res = await fetch(path, opts);
  if (!res.ok) {
    const text = await res.text();
    throw new Error(text || ('HTTP ' + res.status));
  }
  if (res.status === 204) return null;
  const ct = res.headers.get('content-type') || '';
  return ct.includes('application/json') ? res.json() : res.text();
}

function applyPrefs(theme, density) {
  document.documentElement.dataset.theme = theme || 'earth-dark';
  document.documentElement.dataset.density = density || 'comfortable';
}

function renderMdPreview() {
  const src = $('md-source').value;
  if (window.marked && window.DOMPurify) {
    $('md-live-preview').innerHTML = DOMPurify.sanitize(marked.parse(src));
  } else {
    $('md-live-preview').textContent = src;
  }
}

function renderFiles() {
  const q = $('file-search').value.trim().toLowerCase();
  const list = $('file-list');
  list.innerHTML = '';
  const filtered = allFiles.filter((f) => !q || f.original_name.toLowerCase().includes(q) || f.slug.toLowerCase().includes(q));
  if (!filtered.length) {
    list.innerHTML = '<p class="muted">No files found.</p>';
  } else {
    for (const f of filtered) {
      const row = document.createElement('div');
      row.className = 'item';
      const left = document.createElement('div');
      left.innerHTML = `<a href="${f.url}" target="_blank" rel="noopener">${f.original_name}</a><p class="muted">${fmtBytes(f.size_bytes)} · ${f.view_count} views · ${f.created_at}${f.deleted_at ? ' · IN TRASH' : ''}</p>`;
      const right = document.createElement('div');
      right.className = 'row';
      if (!f.deleted_at) {
        const prev = document.createElement('button');
        prev.className = 'btn sm';
        prev.textContent = 'Preview';
        prev.onclick = () => openPreviewModal(f.original_name, f.url);
        const cp = document.createElement('button');
        cp.className = 'btn sm';
        cp.textContent = 'Copy';
        cp.onclick = async () => { await navigator.clipboard.writeText(f.url); toast('Link copied!'); };
        const del = document.createElement('button');
        del.className = 'btn danger sm';
        del.textContent = 'Delete';
        del.onclick = async () => { await api('/web/files/' + f.id + '/delete', { method: 'POST' }); toast('Moved to trash'); loadFiles(); };
        right.append(prev, cp, del);
      } else {
        const rest = document.createElement('button');
        rest.className = 'btn sm';
        rest.textContent = 'Restore';
        rest.onclick = async () => { await api('/web/files/' + f.id + '/restore', { method: 'POST' }); toast('Restored'); loadFiles(); };
        const purge = document.createElement('button');
        purge.className = 'btn danger sm';
        purge.textContent = 'Purge';
        purge.onclick = async () => { await api('/web/files/' + f.id, { method: 'DELETE' }); toast('Permanently deleted'); loadFiles(); };
        right.append(rest, purge);
      }
      row.append(left, right);
      list.appendChild(row);
    }
  }

  // Update Markdown library list
  const mdList = $('md-list');
  mdList.innerHTML = '';
  const mdFiles = allFiles.filter((f) => !f.deleted_at && f.extension === 'md');
  if (!mdFiles.length) {
    mdList.innerHTML = '<p class="muted">No Markdown files yet. Create one above!</p>';
  } else {
    for (const f of mdFiles) {
      const row = document.createElement('div');
      row.className = 'item';
      row.innerHTML = `<div><a href="${f.url}" target="_blank" rel="noopener">${f.original_name}</a><p class="muted">${fmtBytes(f.size_bytes)} · ${f.created_at}</p></div>`;
      const right = document.createElement('div');
      right.className = 'row';
      const editBtn = document.createElement('button');
      editBtn.className = 'btn primary sm';
      editBtn.textContent = 'Edit';
      editBtn.onclick = async () => {
        const doc = await api('/web/markdown/' + f.id);
        editingMdId = doc.id;
        $('md-editor-heading').textContent = 'Editing: ' + doc.original_name;
        $('md-filename').value = doc.original_name;
        $('md-filename').disabled = true;
        $('md-source').value = doc.content;
        $('btn-md-save').textContent = 'Save Changes';
        renderMdPreview();
      };
      const cp = document.createElement('button');
      cp.className = 'btn sm';
      cp.textContent = 'Copy Link';
      cp.onclick = async () => { await navigator.clipboard.writeText(f.url); toast('Link copied!'); };
      right.append(editBtn, cp);
      row.append(right);
      mdList.appendChild(row);
    }
  }
}

async function loadFiles() {
  const inc = $('show-trash').checked ? 'true' : 'false';
  allFiles = await api('/web/files?include_deleted=' + inc);
  renderFiles();
}

async function loadWebsites() {
  const sites = await api('/web/websites');
  const list = $('website-list');
  list.innerHTML = '';
  if (!sites.length) {
    list.innerHTML = '<p class="muted">No hosted websites yet.</p>';
    return;
  }
  for (const s of sites) {
    const row = document.createElement('div');
    row.className = 'item';
    row.innerHTML = `<div><a href="${s.url}" target="_blank" rel="noopener">${s.slug}/</a><p class="muted">${s.file_count} files · ${fmtBytes(s.total_bytes)} · updated ${s.updated_at}</p></div>`;
    const right = document.createElement('div');
    right.className = 'row';
    const ren = document.createElement('button');
    ren.className = 'btn sm';
    ren.textContent = 'Rename';
    ren.onclick = async () => {
      const next = prompt('New website slug:', s.slug);
      if (!next || next === s.slug) return;
      try {
        await api('/web/websites/' + encodeURIComponent(s.slug) + '/rename', {
          method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ new_slug: next })
        });
        toast('Website renamed'); loadWebsites();
      } catch (e) { toast(e.message, 'error'); }
    };
    const del = document.createElement('button');
    del.className = 'btn danger sm';
    del.textContent = 'Delete';
    del.onclick = async () => {
      if (!confirm('Delete website ' + s.slug + '?')) return;
      await api('/web/websites/' + encodeURIComponent(s.slug), { method: 'DELETE' });
      toast('Website deleted'); loadWebsites();
    };
    right.append(ren, del);
    row.append(right);
    list.appendChild(row);
  }
}

async function loadMail() {
  const data = await api('/web/mail/overview');
  if (!data.enabled) return;
  if (data.webmail_url) {
    $('btn-open-webmail').href = data.webmail_url;
    $('btn-open-webmail').classList.remove('hidden');
  }
  const domSel = $('mc-domain');
  domSel.innerHTML = '';
  for (const d of data.domains) {
    const opt = document.createElement('option');
    opt.value = d.name; opt.textContent = '@' + d.name;
    domSel.appendChild(opt);
  }
  const list = $('mail-list');
  list.innerHTML = '';
  if (!data.mailboxes.length) {
    list.innerHTML = '<p class="muted">No mailboxes assigned to your account yet.</p>';
    return;
  }
  for (const m of data.mailboxes) {
    const row = document.createElement('div');
    row.className = 'item';
    row.innerHTML = `<div><strong>${m.email}</strong><p class="muted">${m.display_name || 'No display name'} · created ${m.created_at}</p></div>`;
    const right = document.createElement('div');
    right.className = 'row';
    const cp = document.createElement('button');
    cp.className = 'btn sm'; cp.textContent = 'Copy';
    cp.onclick = async () => { await navigator.clipboard.writeText(m.email); toast('Copied ' + m.email); };
    const pw = document.createElement('button');
    pw.className = 'btn sm'; pw.textContent = 'Change Password';
    pw.onclick = async () => {
      const next = prompt('New password for ' + m.email + ' (min 8 chars):');
      if (!next) return;
      try {
        await api('/web/mail/accounts/' + m.id, { method: 'PATCH', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ password: next }) });
        toast('Password updated');
      } catch (e) { toast(e.message, 'error'); }
    };
    const del = document.createElement('button');
    del.className = 'btn danger sm'; del.textContent = 'Delete';
    del.onclick = async () => {
      if (prompt('Type ' + m.email + ' to permanently delete:') !== m.email) return;
      try {
        await api('/web/mail/accounts/' + m.id, { method: 'DELETE' });
        toast('Mailbox deleted'); loadMail();
      } catch (e) { toast(e.message, 'error'); }
    };
    right.append(cp, pw, del);
    row.append(right);
    list.appendChild(row);
  }
}

async function loadAdmin() {
  const data = await api('/web/admin/overview');
  const s = data.stats;
  $('admin-stats').innerHTML = `
    <div class="stat"><strong>${s.total_users}</strong><span class="muted">Users</span></div>
    <div class="stat"><strong>${s.active_files}</strong><span class="muted">Active Files</span></div>
    <div class="stat"><strong>${s.total_websites}</strong><span class="muted">Websites</span></div>
    <div class="stat"><strong>${s.total_mailboxes}</strong><span class="muted">Mailboxes</span></div>
    <div class="stat"><strong>${fmtBytes(s.total_bytes)}</strong><span class="muted">Storage</span></div>
    <div class="stat"><strong>${s.total_views}</strong><span class="muted">Total Views</span></div>
  `;
  const cfg = data.settings;
  $('adm-site-name').value = cfg.site_name;
  $('adm-public-url').value = cfg.public_url;
  $('adm-reg-mode').value = cfg.registration_mode;
  $('adm-reg-key').value = cfg.registration_key;
  $('adm-max-mb').value = cfg.max_file_size_mb;
  $('adm-slug-len').value = cfg.slug_length;
  $('adm-retention').value = cfg.retention_days;
  $('adm-extensions').value = cfg.allowed_extensions.join(', ');
  $('adm-st-url').value = cfg.stalwart_api_url || '';
  $('adm-st-token').value = cfg.stalwart_api_token || '';
  $('adm-st-webmail').value = cfg.stalwart_webmail_url || '';
  $('adm-st-excl').value = (cfg.stalwart_excluded_domains || []).join(', ');

  const tbody = $('admin-users-body');
  tbody.innerHTML = '';
  for (const u of data.users) {
    const tr = document.createElement('tr');
    tr.innerHTML = `<td>${u.email}</td><td><span class="pill">${u.role}</span></td><td>${u.file_count}</td><td>${fmtBytes(u.total_bytes)}</td><td>${u.is_banned ? 'Banned' : 'Active'}</td><td></td>`;
    const td = tr.lastElementChild;
    const roleBtn = document.createElement('button');
    roleBtn.className = 'btn sm';
    roleBtn.textContent = u.role === 'admin' ? 'Make User' : 'Make Admin';
    roleBtn.onclick = async () => {
      await api('/web/admin/users/' + u.id, { method: 'PATCH', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ role: u.role === 'admin' ? 'user' : 'admin' }) });
      toast('Updated role'); loadAdmin();
    };
    const banBtn = document.createElement('button');
    banBtn.className = 'btn danger sm';
    banBtn.style.marginLeft = '6px';
    banBtn.textContent = u.is_banned ? 'Unban' : 'Ban';
    banBtn.onclick = async () => {
      try {
        await api('/web/admin/users/' + u.id, { method: 'PATCH', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ is_banned: !u.is_banned }) });
        toast('Updated user status'); loadAdmin();
      } catch (e) { toast(e.message, 'error'); }
    };
    td.append(roleBtn, banBtn);
    tbody.appendChild(tr);
  }

  const auditBody = $('admin-audit-body');
  auditBody.innerHTML = '';
  for (const ev of data.audit_events || []) {
    const tr = document.createElement('tr');
    tr.innerHTML = `<td class="muted">${ev.created_at}</td><td>${ev.actor_email || '—'}</td><td><code>${ev.action}</code></td><td>${ev.detail}</td>`;
    auditBody.appendChild(tr);
  }

  const mailDir = await api('/web/admin/mail');
  $('admin-mail-panel').classList.toggle('hidden', !mailDir.enabled);
  if (mailDir.enabled) {
    const trackedMap = new Map(mailDir.tracked.map((m) => [m.stalwart_account_id, m]));
    const mb = $('admin-mail-body');
    mb.innerHTML = '';
    for (const acc of mailDir.directory) {
      const tr = document.createElement('tr');
      const curOwner = trackedMap.get(acc.id)?.owner_email || '';
      tr.innerHTML = `<td>${acc.email}</td><td>${acc.display_name || '—'}</td><td><input type="text" value="${curOwner}" placeholder="user@domain" style="width:190px;" /></td><td></td>`;
      const input = tr.querySelector('input');
      const btn = document.createElement('button');
      btn.className = 'btn sm'; btn.textContent = 'Assign';
      btn.onclick = async () => {
        try {
          await api('/web/admin/mail/assign', {
            method: 'POST', headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({ stalwart_account_id: acc.id, email: acc.email, display_name: acc.display_name, owner_email: input.value.trim() || null })
          });
          toast('Updated mailbox owner'); loadAdmin();
        } catch (e) { toast(e.message, 'error'); }
      };
      tr.lastElementChild.appendChild(btn);
      mb.appendChild(tr);
    }
  }
}

async function boot() {
  const data = await api('/web/me');
  $('site-title').textContent = data.settings.site_name;
  document.title = data.settings.site_name;
  $('upload-limits').textContent = `Max ${data.settings.max_file_size_mb} MiB · ${data.settings.allowed_extensions.length} allowed file types`;

  me = data.user;
  const signedIn = Boolean(me);
  $('auth-section').classList.toggle('hidden', signedIn);
  $('app-section').classList.toggle('hidden', !signedIn);
  $('btn-logout').classList.toggle('hidden', !signedIn);
  $('user-pill').classList.toggle('hidden', !signedIn);

  if (!signedIn) {
    $('first-run-note').classList.toggle('hidden', data.has_users);
    if (!data.has_users) setAuthMode('register');
    $('reg-key-wrap').classList.toggle('hidden', authMode !== 'register' || !data.has_users || data.settings.registration_mode !== 'key');
    return;
  }

  applyPrefs(me.theme, me.density);
  $('pref-theme').value = me.theme || 'earth-dark';
  $('pref-density').value = me.density || 'comfortable';
  $('user-pill').textContent = `${me.email} (${me.role})`;
  $('acct-server-url').textContent = window.location.origin;
  $('acct-api-key').textContent = me.api_key;
  $('tab-admin').classList.toggle('hidden', me.role !== 'admin');
  $('tab-mail').classList.toggle('hidden', !data.settings.mail_enabled);

  await loadFiles();
  await loadWebsites();
  if (data.settings.mail_enabled) await loadMail();
  if (me.role === 'admin') await loadAdmin();
}

function setAuthMode(mode) {
  authMode = mode;
  $('tab-login').classList.toggle('active', mode === 'login');
  $('tab-reg').classList.toggle('active', mode === 'register');
  $('auth-btn').textContent = mode === 'login' ? 'Sign In' : 'Create Account';
  $('reg-key-wrap').classList.toggle('hidden', mode !== 'register');
}

$('tab-login').onclick = () => setAuthMode('login');
$('tab-reg').onclick = () => setAuthMode('register');

$('auth-form').onsubmit = async (e) => {
  e.preventDefault();
  try {
    await api(authMode === 'login' ? '/web/login' : '/web/register', {
      method: 'POST', headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ email: $('auth-email').value.trim(), password: $('auth-pass').value, reg_key: $('auth-regkey').value.trim() })
    });
    $('auth-pass').value = '';
    toast(authMode === 'login' ? 'Signed in' : 'Account created');
    await boot();
  } catch (err) { toast(err.message, 'error'); }
};

$('btn-logout').onclick = async () => { await api('/web/logout', { method: 'POST' }); await boot(); };
$('btn-copy-key').onclick = async () => { await navigator.clipboard.writeText(me.api_key); toast('API key copied'); };
$('btn-reroll-key').onclick = async () => {
  const res = await api('/web/reroll-key', { method: 'POST' });
  me.api_key = res.api_key; $('acct-api-key').textContent = res.api_key; toast('API key rerolled');
};

async function savePrefs() {
  const theme = $('pref-theme').value;
  const density = $('pref-density').value;
  applyPrefs(theme, density);
  await api('/web/prefs', { method: 'PUT', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ theme, density }) });
  toast('Appearance saved');
}
$('pref-theme').onchange = savePrefs;
$('pref-density').onchange = savePrefs;

document.querySelectorAll('[data-pane]').forEach((btn) => {
  btn.onclick = () => {
    const p = btn.dataset.pane;
    document.querySelectorAll('[data-pane]').forEach((b) => b.classList.toggle('active', b === btn));
    ['files', 'markdown', 'websites', 'mail', 'account', 'admin'].forEach((id) => $('pane-' + id).classList.toggle('hidden', id !== p));
    if (p === 'admin') loadAdmin();
    if (p === 'websites') loadWebsites();
    if (p === 'mail') loadMail();
  };
});

async function uploadFile(file) {
  try {
    const fd = new FormData(); fd.append('f', file);
    const res = await api('/web/upload', { method: 'POST', body: fd });
    toast('Uploaded: ' + res.url); await loadFiles();
  } catch (err) { toast(err.message, 'error'); }
}

const dz = $('dropzone');
dz.onclick = () => $('file-input').click();
$('file-input').onchange = (e) => { if (e.target.files[0]) uploadFile(e.target.files[0]); e.target.value = ''; };
dz.ondragover = (e) => { e.preventDefault(); dz.classList.add('drag'); };
dz.ondragleave = () => dz.classList.remove('drag');
dz.ondrop = (e) => { e.preventDefault(); dz.classList.remove('drag'); if (e.dataTransfer.files[0]) uploadFile(e.dataTransfer.files[0]); };

$('file-search').oninput = renderFiles;
$('show-trash').onchange = loadFiles;
$('btn-refresh-files').onclick = loadFiles;

$('md-source').oninput = renderMdPreview;
$('btn-md-new').onclick = () => {
  editingMdId = null;
  $('md-editor-heading').textContent = 'Create Markdown Document';
  $('md-filename').disabled = false;
  $('md-filename').value = '';
  $('md-source').value = '';
  $('btn-md-save').textContent = 'Publish Markdown';
  renderMdPreview();
};
$('btn-md-save').onclick = async () => {
  try {
    if (editingMdId) {
      await api('/web/markdown/' + editingMdId, {
        method: 'PUT', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ content: $('md-source').value })
      });
      toast('Markdown updated (backup saved)');
    } else {
      const res = await api('/web/markdown', {
        method: 'POST', headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ filename: $('md-filename').value || 'untitled.md', content: $('md-source').value })
      });
      toast('Published: ' + res.url);
      $('btn-md-new').click();
    }
    await loadFiles();
  } catch (err) { toast(err.message, 'error'); }
};

$('website-form').onsubmit = async (e) => {
  e.preventDefault();
  const file = $('ws-zip').files[0];
  if (!file) return;
  try {
    const fd = new FormData();
    fd.append('slug', $('ws-slug').value.trim());
    fd.append('title', $('ws-title').value.trim());
    fd.append('zip', file);
    const res = await api('/web/websites', { method: 'POST', body: fd });
    toast('Published website: ' + res.url);
    $('ws-slug').value = ''; $('ws-title').value = ''; $('ws-zip').value = '';
    await loadWebsites();
  } catch (err) { toast(err.message, 'error'); }
};

$('mail-create-form').onsubmit = async (e) => {
  e.preventDefault();
  try {
    const res = await api('/web/mail/accounts', {
      method: 'POST', headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ local_part: $('mc-local').value.trim(), domain: $('mc-domain').value, display_name: $('mc-display').value.trim(), password: $('mc-pass').value })
    });
    toast('Created mailbox: ' + res.email);
    $('mc-local').value = ''; $('mc-display').value = ''; $('mc-pass').value = '';
    await loadMail();
  } catch (err) { toast(err.message, 'error'); }
};

function openPreviewModal(name, url) {
  $('preview-title').textContent = name;
  $('preview-open-tab').href = url;
  $('preview-frame').src = url;
  $('preview-modal').classList.remove('hidden');
}
function closePreviewModal() {
  $('preview-modal').classList.add('hidden');
  $('preview-frame').src = 'about:blank';
}
$('preview-close').onclick = closePreviewModal;
$('preview-modal').onclick = (e) => { if (e.target === $('preview-modal')) closePreviewModal(); };
window.addEventListener('keydown', (e) => { if (e.key === 'Escape') closePreviewModal(); });

for (const [label, exts] of Object.entries(PRESETS)) {
  const btn = document.createElement('button');
  btn.type = 'button'; btn.className = 'btn sm'; btn.textContent = '+ ' + label;
  btn.onclick = () => {
    const cur = new Set($('adm-extensions').value.split(/[\s,]+/).map((s) => s.trim().toLowerCase()).filter(Boolean));
    const allPresent = exts.every((x) => cur.has(x));
    for (const x of exts) { if (allPresent) cur.delete(x); else cur.add(x); }
    $('adm-extensions').value = Array.from(cur).join(', ');
  };
  $('ext-presets').appendChild(btn);
}

$('btn-adm-check-update').onclick = async () => {
  try {
    const res = await api('/web/admin/check-update');
    if (res.update_available) {
      toast(`Server update v${res.latest_version} is available! (current: v${res.current_version})`);
    } else if (res.latest_version) {
      toast(`Server is up to date (v${res.current_version}).`);
    } else {
      toast(`Server v${res.current_version} (no GitHub releases published yet).`);
    }
  } catch (e) { toast('Update check failed: ' + e.message, 'error'); }
};

$('admin-settings-form').onsubmit = async (e) => {
  e.preventDefault();
  try {
    const exts = $('adm-extensions').value.split(/[\s,]+/).map((s) => s.trim().toLowerCase()).filter(Boolean);
    const excl = $('adm-st-excl').value.split(/[\s,]+/).map((s) => s.trim().toLowerCase()).filter(Boolean);
    await api('/web/admin/settings', {
      method: 'PUT', headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({
        site_name: $('adm-site-name').value.trim(),
        public_url: $('adm-public-url').value.trim(),
        registration_mode: $('adm-reg-mode').value,
        registration_key: $('adm-reg-key').value.trim(),
        max_file_size_mb: Number($('adm-max-mb').value) || 100,
        slug_length: Number($('adm-slug-len').value) || 6,
        retention_days: Number($('adm-retention').value) || 30,
        allowed_extensions: exts,
        stalwart_api_url: $('adm-st-url').value.trim(),
        stalwart_api_token: $('adm-st-token').value.trim(),
        stalwart_webmail_url: $('adm-st-webmail').value.trim(),
        stalwart_excluded_domains: excl
      })
    });
    toast('Server settings saved live!');
    await boot();
  } catch (err) { toast(err.message, 'error'); }
};

boot();
</script>
</body>
</html>
"##;
