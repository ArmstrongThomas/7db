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
.dropzone { border: 1.5px dashed var(--border); border-radius: var(--radius); padding: 14px 18px; text-align: center; cursor: pointer; display: flex; align-items: center; justify-content: center; gap: 10px; flex-wrap: wrap; }
.dropzone.drag { border-color: var(--accent); background: rgba(166,212,125,.08); }
.list { display: flex; flex-direction: column; gap: 8px; }
.item { display: flex; align-items: center; justify-content: space-between; gap: 12px; padding: 10px 12px; background: var(--panel-alt); border: 1px solid var(--border); border-radius: 8px; flex-wrap: wrap; }
.item a { color: var(--accent); text-decoration: none; font-weight: 600; word-break: break-all; }
.browser-toolbar { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
.browser-toolbar input[type="text"] { flex: 1 1 180px; min-width: 140px; }
.browser-toolbar select { min-width: 110px; }
.seg-group { display: inline-flex; border: 1px solid var(--border); border-radius: 8px; overflow: hidden; }
.seg-btn { border: 0; background: var(--bg); color: var(--muted); padding: 6px 10px; font: inherit; font-size: 12px; font-weight: 600; cursor: pointer; }
.seg-btn.active { background: var(--panel-alt); color: var(--accent); }
.file-grid { display: grid; gap: 12px; grid-template-columns: repeat(auto-fill, minmax(210px, 1fr)); }
.file-grid.size-sm { grid-template-columns: repeat(auto-fill, minmax(155px, 1fr)); }
.file-grid.size-lg { grid-template-columns: repeat(auto-fill, minmax(290px, 1fr)); }
.file-grid.view-list { grid-template-columns: 1fr; gap: 8px; }
.file-card { background: var(--panel-alt); border: 1px solid var(--border); border-radius: 10px; overflow: hidden; display: flex; flex-direction: column; transition: border-color .15s ease, transform .15s ease; }
.file-card:hover { border-color: var(--accent); }
.file-grid.view-list .file-card { flex-direction: row; align-items: center; padding: 8px 10px; gap: 12px; }
.thumb-box { position: relative; aspect-ratio: 16 / 10; background: #0e120f; display: grid; place-items: center; overflow: hidden; cursor: pointer; border-bottom: 1px solid var(--border); }
.file-grid.view-list .thumb-box { width: 72px; height: 48px; aspect-ratio: auto; flex-shrink: 0; border-bottom: 0; border-radius: 6px; border: 1px solid var(--border); }
.thumb-box img, .thumb-box video { width: 100%; height: 100%; object-fit: cover; display: block; }
.thumb-tile { display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 4px; width: 100%; height: 100%; font-weight: 800; letter-spacing: .04em; font-size: 15px; }
.thumb-tile small { font-size: 10px; font-weight: 600; opacity: .75; text-transform: uppercase; }
.tile-audio { background: linear-gradient(135deg, #1d2b36, #131c24); color: #7ec8e3; }
.tile-swf { background: linear-gradient(135deg, #3a1d24, #201015); color: #ff8a9b; }
.tile-md { background: linear-gradient(135deg, #1f2e22, #121c15); color: #a6d47d; }
.tile-model { background: linear-gradient(135deg, #2a213b, #161121); color: #c7a6ff; }
.tile-zip { background: linear-gradient(135deg, #332919, #1d170d); color: #f2c97d; }
.tile-doc { background: linear-gradient(135deg, #232a2d, #15191b); color: #b8c9d1; }
.ext-pill { position: absolute; top: 7px; right: 7px; padding: 2px 6px; border-radius: 5px; background: rgba(12,16,13,.82); border: 1px solid rgba(255,255,255,.14); color: #e8efe9; font-size: 10px; font-weight: 700; letter-spacing: .04em; }
.file-grid.view-list .ext-pill { display: none; }
.card-body { padding: 10px 12px; display: flex; flex-direction: column; gap: 6px; min-width: 0; flex: 1; }
.file-grid.view-list .card-body { padding: 0; flex-direction: row; align-items: center; justify-content: space-between; gap: 12px; }
.card-title { font-weight: 600; font-size: 13px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; cursor: pointer; }
.card-title:hover { color: var(--accent); }
.card-meta { font-size: 11.5px; color: var(--muted); display: flex; justify-content: space-between; gap: 8px; }
.card-actions { display: flex; gap: 5px; flex-wrap: wrap; margin-top: 2px; }
.pagination { display: flex; align-items: center; justify-content: space-between; gap: 10px; flex-wrap: wrap; padding-top: 4px; }
.page-btns { display: flex; gap: 4px; flex-wrap: wrap; }
.modal-body { flex: 1; display: grid; place-items: center; overflow: auto; background: #0e120f; position: relative; }
.modal-body img, .modal-body video { max-width: 100%; max-height: 100%; object-fit: contain; }
.modal-body audio { width: min(520px, 90%); }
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
        <span id="upload-limits" class="muted"></span>
      </div>
      <div class="browser-toolbar">
        <input id="file-search" type="text" placeholder="Search filename or slug…" />
        <select id="file-type">
          <option value="all">All types</option>
          <option value="images">Images</option>
          <option value="video">Video</option>
          <option value="audio">Audio</option>
          <option value="documents">Docs &amp; Code</option>
          <option value="archives">Archives</option>
          <option value="models">3D Models</option>
          <option value="flash">Flash (SWF)</option>
        </select>
        <select id="file-sort">
          <option value="newest">Newest</option>
          <option value="oldest">Oldest</option>
          <option value="views">Most viewed</option>
          <option value="largest">Largest</option>
          <option value="name">Name A–Z</option>
        </select>
        <select id="file-limit">
          <option value="12">12 / page</option>
          <option value="24" selected>24 / page</option>
          <option value="48">48 / page</option>
          <option value="100">100 / page</option>
        </select>
        <div class="seg-group" role="group" aria-label="View mode">
          <button id="view-grid" class="seg-btn active" type="button">Grid</button>
          <button id="view-list" class="seg-btn" type="button">List</button>
        </div>
        <div id="size-group" class="seg-group" role="group" aria-label="Thumbnail size">
          <button class="seg-btn" data-size="sm" type="button">S</button>
          <button class="seg-btn active" data-size="md" type="button">M</button>
          <button class="seg-btn" data-size="lg" type="button">L</button>
        </div>
        <label style="flex-direction:row;align-items:center;gap:6px;cursor:pointer;">
          <input id="show-trash" type="checkbox" />
          <span>Trash</span>
        </label>
        <button id="btn-refresh-files" class="btn sm" type="button">Refresh</button>
      </div>
      <div id="file-list" class="file-grid"></div>
      <div id="file-pagination" class="pagination"></div>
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
      <div style="min-width:0;">
        <strong id="preview-title" style="display:block;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;">Preview</strong>
        <span id="preview-meta" class="muted"></span>
      </div>
      <div class="row">
        <button id="preview-prev" class="btn sm" type="button">← Prev</button>
        <button id="preview-next" class="btn sm" type="button">Next →</button>
        <button id="preview-copy" class="btn sm" type="button">Copy</button>
        <a id="preview-dl" class="btn sm" href="#" download>Download</a>
        <a id="preview-open-tab" class="btn primary sm" href="#" target="_blank" rel="noopener">Open Tab</a>
        <button id="preview-close" class="btn sm" type="button">Close</button>
      </div>
    </div>
    <div id="preview-body" class="modal-body"></div>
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
let filesMeta = { total: 0, page: 1, limit: 24, total_pages: 1 };
let viewMode = localStorage.getItem('7db_view') || 'grid';
let thumbSize = localStorage.getItem('7db_size') || 'md';
let previewIndex = -1;
let editingMdId = null;
let searchDebounce = null;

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

const IMG_EXTS = new Set(['png','jpg','jpeg','gif','webp','bmp','ico','avif']);
const VID_EXTS = new Set(['mp4','webm','mov','mkv']);
const AUD_EXTS = new Set(['mp3','wav','ogg','flac','m4a']);
const MODEL_EXTS = new Set(['glb','gltf','obj','stl','ply']);
const ZIP_EXTS = new Set(['zip','tar','gz','7z','rar']);

function buildThumbEl(f) {
  const box = document.createElement('div');
  box.className = 'thumb-box';
  const ext = (f.extension || '').toLowerCase();
  if (IMG_EXTS.has(ext)) {
    const img = document.createElement('img');
    img.src = f.raw_url || (f.url + '?raw=1');
    img.alt = f.original_name;
    img.loading = 'lazy';
    box.appendChild(img);
  } else if (VID_EXTS.has(ext)) {
    const vid = document.createElement('video');
    vid.src = f.raw_url || (f.url + '?raw=1');
    vid.muted = true; vid.loop = true; vid.playsInline = true; vid.preload = 'metadata';
    box.onmouseenter = () => vid.play().catch(() => {});
    box.onmouseleave = () => { vid.pause(); };
    box.appendChild(vid);
  } else {
    const tile = document.createElement('div');
    if (AUD_EXTS.has(ext)) { tile.className = 'thumb-tile tile-audio'; tile.innerHTML = `♪<small>${ext}</small>`; }
    else if (ext === 'swf') { tile.className = 'thumb-tile tile-swf'; tile.innerHTML = `SWF<small>Flash</small>`; }
    else if (ext === 'md') { tile.className = 'thumb-tile tile-md'; tile.innerHTML = `MD<small>Markdown</small>`; }
    else if (MODEL_EXTS.has(ext)) { tile.className = 'thumb-tile tile-model'; tile.innerHTML = `3D<small>${ext}</small>`; }
    else if (ZIP_EXTS.has(ext)) { tile.className = 'thumb-tile tile-zip'; tile.innerHTML = `ZIP<small>Archive</small>`; }
    else { tile.className = 'thumb-tile tile-doc'; tile.innerHTML = `${(ext || 'FILE').toUpperCase()}<small>File</small>`; }
    box.appendChild(tile);
  }
  const badge = document.createElement('span');
  badge.className = 'ext-pill';
  badge.textContent = (ext || 'FILE').toUpperCase();
  box.appendChild(badge);
  return box;
}

function applyGridClasses() {
  const list = $('file-list');
  list.className = 'file-grid' + (viewMode === 'list' ? ' view-list' : ' size-' + thumbSize);
  $('view-grid').classList.toggle('active', viewMode === 'grid');
  $('view-list').classList.toggle('active', viewMode === 'list');
  $('size-group').classList.toggle('hidden', viewMode === 'list');
  document.querySelectorAll('#size-group .seg-btn').forEach((b) => b.classList.toggle('active', b.dataset.size === thumbSize));
}

function renderPagination() {
  const bar = $('file-pagination');
  bar.innerHTML = '';
  if (!filesMeta.total) return;
  const start = (filesMeta.page - 1) * filesMeta.limit + 1;
  const end = Math.min(filesMeta.total, filesMeta.page * filesMeta.limit);
  const info = document.createElement('span');
  info.className = 'muted';
  info.textContent = `Showing ${start}–${end} of ${filesMeta.total} files`;
  bar.appendChild(info);

  if (filesMeta.total_pages <= 1) return;
  const btns = document.createElement('div');
  btns.className = 'page-btns';
  const mkBtn = (label, targetPage, active = false, disabled = false) => {
    const b = document.createElement('button');
    b.type = 'button';
    b.className = 'btn sm' + (active ? ' primary' : '');
    b.textContent = label;
    b.disabled = disabled;
    b.onclick = () => { filesMeta.page = targetPage; loadFiles(); window.scrollTo({ top: 0, behavior: 'smooth' }); };
    return b;
  };
  btns.appendChild(mkBtn('« Prev', filesMeta.page - 1, false, filesMeta.page <= 1));
  const lo = Math.max(1, filesMeta.page - 2);
  const hi = Math.min(filesMeta.total_pages, filesMeta.page + 2);
  for (let p = lo; p <= hi; p++) btns.appendChild(mkBtn(String(p), p, p === filesMeta.page));
  btns.appendChild(mkBtn('Next »', filesMeta.page + 1, false, filesMeta.page >= filesMeta.total_pages));
  bar.appendChild(btns);
}

function renderFiles() {
  applyGridClasses();
  const list = $('file-list');
  list.innerHTML = '';
  if (!allFiles.length) {
    list.innerHTML = '<p class="muted">No files matched your filters.</p>';
    renderPagination();
    return;
  }
  allFiles.forEach((f, idx) => {
    const card = document.createElement('article');
    card.className = 'file-card';
    const thumb = buildThumbEl(f);
    thumb.onclick = () => openPreviewAt(idx);

    const body = document.createElement('div');
    body.className = 'card-body';

    const infoWrap = document.createElement('div');
    infoWrap.style.minWidth = '0';
    const title = document.createElement('div');
    title.className = 'card-title';
    title.title = f.original_name;
    title.textContent = f.original_name;
    title.onclick = () => openPreviewAt(idx);

    const meta = document.createElement('div');
    meta.className = 'card-meta';
    meta.innerHTML = `<span>${fmtBytes(f.size_bytes)} · ${f.view_count} views</span><span>${(f.created_at || '').slice(0, 10)}${f.deleted_at ? ' · TRASH' : ''}</span>`;
    infoWrap.append(title, meta);

    const actions = document.createElement('div');
    actions.className = 'card-actions';
    if (!f.deleted_at) {
      const prev = document.createElement('button');
      prev.className = 'btn sm'; prev.textContent = 'Preview'; prev.onclick = () => openPreviewAt(idx);
      const cp = document.createElement('button');
      cp.className = 'btn sm'; cp.textContent = 'Copy';
      cp.onclick = async () => { await navigator.clipboard.writeText(f.url); toast('Link copied!'); };
      const del = document.createElement('button');
      del.className = 'btn danger sm'; del.textContent = 'Delete';
      del.onclick = async () => { await api('/web/files/' + f.id + '/delete', { method: 'POST' }); toast('Moved to trash'); loadFiles(); };
      actions.append(prev, cp, del);
    } else {
      const rest = document.createElement('button');
      rest.className = 'btn sm'; rest.textContent = 'Restore';
      rest.onclick = async () => { await api('/web/files/' + f.id + '/restore', { method: 'POST' }); toast('Restored'); loadFiles(); };
      const purge = document.createElement('button');
      purge.className = 'btn danger sm'; purge.textContent = 'Purge';
      purge.onclick = async () => { await api('/web/files/' + f.id, { method: 'DELETE' }); toast('Permanently deleted'); loadFiles(); };
      actions.append(rest, purge);
    }

    body.append(infoWrap, actions);
    card.append(thumb, body);
    list.appendChild(card);
  });
  renderPagination();
}

async function loadMarkdownLibrary() {
  const data = await api('/web/files?type=markdown&limit=100&page=1');
  const mdFiles = data.files || [];
  const mdList = $('md-list');
  mdList.innerHTML = '';
  if (!mdFiles.length) {
    mdList.innerHTML = '<p class="muted">No Markdown files yet. Create one above!</p>';
    return;
  }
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

async function loadFiles() {
  const params = new URLSearchParams({
    include_deleted: $('show-trash').checked ? 'true' : 'false',
    search: $('file-search').value.trim(),
    type: $('file-type').value,
    sort: $('file-sort').value,
    page: String(filesMeta.page),
    limit: $('file-limit').value
  });
  const data = await api('/web/files?' + params.toString());
  allFiles = data.files || [];
  filesMeta = { total: data.total || 0, page: data.page || 1, limit: data.limit || 24, total_pages: data.total_pages || 1 };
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
  await loadMarkdownLibrary();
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
    if (p === 'markdown') loadMarkdownLibrary();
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

$('file-search').oninput = () => {
  clearTimeout(searchDebounce);
  searchDebounce = setTimeout(() => { filesMeta.page = 1; loadFiles(); }, 220);
};
$('file-type').onchange = () => { filesMeta.page = 1; loadFiles(); };
$('file-sort').onchange = () => { filesMeta.page = 1; loadFiles(); };
$('file-limit').onchange = () => { filesMeta.page = 1; loadFiles(); };
$('show-trash').onchange = () => { filesMeta.page = 1; loadFiles(); };
$('btn-refresh-files').onclick = loadFiles;
$('view-grid').onclick = () => { viewMode = 'grid'; localStorage.setItem('7db_view', 'grid'); applyGridClasses(); };
$('view-list').onclick = () => { viewMode = 'list'; localStorage.setItem('7db_view', 'list'); applyGridClasses(); };
document.querySelectorAll('#size-group .seg-btn').forEach((b) => {
  b.onclick = () => { thumbSize = b.dataset.size; localStorage.setItem('7db_size', thumbSize); applyGridClasses(); };
});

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

function openPreviewAt(idx) {
  if (idx < 0 || idx >= allFiles.length) return;
  previewIndex = idx;
  const f = allFiles[idx];
  const ext = (f.extension || '').toLowerCase();
  const raw = f.raw_url || (f.url + '?raw=1');
  $('preview-title').textContent = f.original_name;
  $('preview-meta').textContent = `${fmtBytes(f.size_bytes)} · ${f.view_count} views · ${f.created_at} (${idx + 1}/${allFiles.length})`;
  $('preview-open-tab').href = f.url;
  $('preview-dl').href = f.download_url || (f.url + '?download=1');
  $('preview-prev').disabled = idx <= 0;
  $('preview-next').disabled = idx >= allFiles.length - 1;
  $('preview-copy').onclick = async () => { await navigator.clipboard.writeText(f.url); toast('Link copied!'); };

  const body = $('preview-body');
  body.innerHTML = '';
  if (IMG_EXTS.has(ext)) {
    const img = document.createElement('img'); img.src = raw; img.alt = f.original_name; body.appendChild(img);
  } else if (VID_EXTS.has(ext)) {
    const v = document.createElement('video'); v.src = raw; v.controls = true; v.autoplay = true; v.playsInline = true; body.appendChild(v);
  } else if (AUD_EXTS.has(ext)) {
    const a = document.createElement('audio'); a.src = raw; a.controls = true; a.autoplay = true; body.appendChild(a);
  } else {
    const fr = document.createElement('iframe'); fr.className = 'modal-frame'; fr.src = f.url; body.appendChild(fr);
  }
  $('preview-modal').classList.remove('hidden');
}
function closePreviewModal() {
  previewIndex = -1;
  $('preview-modal').classList.add('hidden');
  $('preview-body').innerHTML = '';
}
$('preview-prev').onclick = () => openPreviewAt(previewIndex - 1);
$('preview-next').onclick = () => openPreviewAt(previewIndex + 1);
$('preview-close').onclick = closePreviewModal;
$('preview-modal').onclick = (e) => { if (e.target === $('preview-modal')) closePreviewModal(); };
window.addEventListener('keydown', (e) => {
  if (previewIndex < 0) return;
  if (e.key === 'Escape') closePreviewModal();
  else if (e.key === 'ArrowLeft' && previewIndex > 0) openPreviewAt(previewIndex - 1);
  else if (e.key === 'ArrowRight' && previewIndex < allFiles.length - 1) openPreviewAt(previewIndex + 1);
});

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
