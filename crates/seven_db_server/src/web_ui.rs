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
<link rel="icon" type="image/svg+xml" href="data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 64 64'%3E%3Crect width='64' height='64' rx='14' fill='%238fbe73'/%3E%3Ctext x='32' y='41' text-anchor='middle' font-family='system-ui,sans-serif' font-weight='800' font-size='24' fill='%23102010'%3E7DB%3C/text%3E%3C/svg%3E" />
<script src="https://cdn.jsdelivr.net/npm/marked/marked.min.js"></script>
<script src="https://cdn.jsdelivr.net/npm/dompurify/dist/purify.min.js"></script>
<style>
:root {
  color-scheme: dark;
  --font-sans: system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif;
  --bg: #181613;
  --bg-alt: #23201b;
  --panel: #25201a;
  --panel-alt: #312a22;
  --border: rgba(198, 173, 136, 0.18);
  --text: #f4ede1;
  --muted: #c8baa3;
  --accent: #8fbe73;
  --accent-ink: #102010;
  --danger: #d76452;
  --grad-1: rgba(92, 112, 70, 0.22);
  --grad-2: rgba(88, 63, 39, 0.26);
  --radius: 10px;
  --pad: 16px;
  --gap: 14px;
}
html[data-theme="earth-light"] {
  color-scheme: light;
  --bg: #f4efe6; --bg-alt: #ebe4d7; --panel: #fffcf7; --panel-alt: #f0e9dc;
  --border: rgba(84, 68, 47, 0.16); --text: #2d261f; --muted: #706150;
  --accent: #567f43; --accent-ink: #ffffff; --danger: #b44f41;
  --grad-1: rgba(139, 169, 103, 0.18); --grad-2: rgba(181, 133, 71, 0.14);
}
html[data-theme="violet-dark"] {
  color-scheme: dark;
  --bg: #17111f; --bg-alt: #22192d; --panel: #251c30; --panel-alt: #2d213a;
  --border: rgba(207, 180, 255, 0.18); --text: #fbf7ff; --muted: #d1c3e6;
  --accent: #f1d94f; --accent-ink: #24180a; --danger: #ff7272;
  --grad-1: rgba(130, 88, 184, 0.24); --grad-2: rgba(255, 214, 74, 0.10);
}
html[data-theme="violet-light"] {
  color-scheme: light;
  --bg: #faf6ff; --bg-alt: #f1e8ff; --panel: #ffffff; --panel-alt: #f2ebfc;
  --border: rgba(92, 62, 135, 0.16); --text: #2d1f3d; --muted: #6d5b84;
  --accent: #7f49c9; --accent-ink: #fffef5; --danger: #ca5169;
  --grad-1: rgba(167, 121, 225, 0.17); --grad-2: rgba(255, 225, 98, 0.12);
}
html[data-theme="contrast-dark"] {
  color-scheme: dark;
  --bg: #050505; --bg-alt: #121212; --panel: #121212; --panel-alt: #1a1a1a;
  --border: rgba(255, 255, 255, 0.25); --text: #ffffff; --muted: #d9d9d9;
  --accent: #00e886; --accent-ink: #000000; --danger: #ff6b6b;
  --grad-1: rgba(255, 255, 255, 0.04); --grad-2: rgba(0, 232, 134, 0.08);
}
html[data-theme="contrast-light"] {
  color-scheme: light;
  --bg: #ffffff; --bg-alt: #f2f2f2; --panel: #ffffff; --panel-alt: #f0f0f0;
  --border: rgba(0, 0, 0, 0.25); --text: #090909; --muted: #383838;
  --accent: #005fcc; --accent-ink: #ffffff; --danger: #a40000;
  --grad-1: rgba(0, 0, 0, 0.02); --grad-2: rgba(0, 95, 204, 0.06);
}
html[data-theme="midnight-violet"] {
  color-scheme: dark;
  --bg: #090b16; --bg-alt: #11152a; --panel: #12162b; --panel-alt: #181e3b;
  --border: rgba(167, 171, 255, 0.18); --text: #f5f5ff; --muted: #aeb4d4;
  --accent: #8b86ff; --accent-ink: #090b16; --danger: #ff6f91;
  --grad-1: rgba(103, 92, 255, 0.18); --grad-2: rgba(99, 230, 210, 0.10);
}
html[data-theme="warm-paper"] {
  color-scheme: light;
  --bg: #f3ede1; --bg-alt: #e9dfcf; --panel: #fffbf3; --panel-alt: #f1e9da;
  --border: rgba(91, 73, 52, 0.17); --text: #342d27; --muted: #73675b;
  --accent: #3f7655; --accent-ink: #ffffff; --danger: #b84f4e;
  --grad-1: rgba(87, 132, 95, 0.12); --grad-2: rgba(214, 155, 69, 0.10);
}
html[data-theme="terminal"] {
  color-scheme: dark;
  --font-sans: "IBM Plex Mono", ui-monospace, SFMono-Regular, Consolas, monospace;
  --bg: #020705; --bg-alt: #06100b; --panel: #05100b; --panel-alt: #091a11;
  --border: rgba(73, 239, 137, 0.22); --text: #dfffea; --muted: #8fb89d;
  --accent: #34f27d; --accent-ink: #001407; --danger: #ff6678;
  --grad-1: rgba(52, 242, 125, 0.08); --grad-2: rgba(199, 255, 88, 0.06);
}
html[data-density="minimal"] { --pad: 10px; --gap: 8px; }
html[data-density="compact"] { --pad: 12px; --gap: 10px; }
html[data-density="spacious"] { --pad: 22px; --gap: 18px; }

* { box-sizing: border-box; }
body {
  margin: 0; min-height: 100vh; color: var(--text); font: 14px/1.5 var(--font-sans);
  background:
    radial-gradient(circle at top left, var(--grad-1), transparent 36%),
    radial-gradient(circle at bottom right, var(--grad-2), transparent 34%),
    linear-gradient(180deg, var(--bg), var(--bg-alt));
}
.hidden { display: none !important; }
.wrap { max-width: 1180px; margin: 0 auto; padding: 18px 20px; display: flex; flex-direction: column; gap: var(--gap); }
header { display: flex; align-items: center; justify-content: space-between; gap: 12px; padding-bottom: 12px; border-bottom: 1px solid var(--border); flex-wrap: wrap; }
.brand { display: flex; align-items: center; gap: 10px; }
.badge { width: 36px; height: 36px; border-radius: 8px; display: grid; place-items: center; background: var(--accent); color: var(--accent-ink); font-weight: 800; }
h1 { margin: 0; font-size: 18px; }
h2 { margin: 0; font-size: 16px; }
h3 { margin: 0; font-size: 14px; }
.muted { color: var(--muted); font-size: 12.5px; margin: 0; }
.row { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
.between { display: flex; align-items: center; justify-content: space-between; gap: 10px; flex-wrap: wrap; }
.panel { background: var(--panel); border: 1px solid var(--border); border-radius: var(--radius); padding: var(--pad); }
.tabs { display: flex; gap: 6px; flex-wrap: wrap; }
.tab { background: transparent; color: var(--muted); border: 1px solid transparent; border-radius: 8px; padding: 7px 14px; font: inherit; font-weight: 600; cursor: pointer; }
.tab.active { background: var(--panel-alt); color: var(--text); border-color: var(--border); }
.btn { border-radius: 8px; padding: 7px 13px; font: inherit; font-weight: 600; cursor: pointer; border: 1px solid var(--border); background: var(--panel-alt); color: var(--text); text-decoration: none; display: inline-flex; align-items: center; gap: 6px; }
.btn.primary { background: var(--accent); color: var(--accent-ink); border-color: var(--accent); }
.btn.danger { background: transparent; color: var(--danger); border-color: rgba(215,100,82,.5); }
.btn.sm { padding: 4px 9px; font-size: 12px; }
.btn:disabled { opacity: .45; cursor: not-allowed; }
.pill { padding: 3px 9px; border-radius: 999px; font-size: 12px; background: var(--panel-alt); border: 1px solid var(--border); color: var(--accent); }
.toast { padding: 10px 14px; border-radius: var(--radius); border: 1px solid var(--border); background: var(--panel-alt); }
.toast.error { border-color: var(--danger); color: var(--danger); }
.toast.ok { border-color: var(--accent); color: var(--accent); }
.grid2 { display: grid; grid-template-columns: repeat(auto-fit, minmax(230px, 1fr)); gap: 12px; }
.card-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(260px, 1fr)); gap: 12px; }
.stats { display: grid; grid-template-columns: repeat(auto-fit, minmax(135px, 1fr)); gap: 10px; }
.stat { background: var(--panel-alt); border: 1px solid var(--border); border-radius: 8px; padding: 12px; }
.stat strong { display: block; font-size: 20px; color: var(--accent); }
label { display: flex; flex-direction: column; gap: 4px; font-size: 12.5px; color: var(--muted); }
input, select, textarea { background: var(--bg); color: var(--text); border: 1px solid var(--border); border-radius: 7px; padding: 8px 10px; font: inherit; }
textarea { min-height: 76px; resize: vertical; }
code { background: var(--bg); padding: 2px 6px; border-radius: 5px; font-size: 12px; }

/* File Browser */
.dropzone { border: 1.5px dashed var(--border); border-radius: var(--radius); padding: 13px 16px; text-align: center; cursor: pointer; display: flex; align-items: center; justify-content: center; gap: 10px; flex-wrap: wrap; }
.dropzone.drag { border-color: var(--accent); }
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
.file-card { background: var(--panel-alt); border: 1px solid var(--border); border-radius: 10px; overflow: hidden; display: flex; flex-direction: column; transition: border-color .15s ease; }
.file-card:hover { border-color: var(--accent); }
.file-grid.view-list .file-card { flex-direction: row; align-items: center; padding: 8px 10px; gap: 12px; }
.thumb-box { position: relative; aspect-ratio: 16 / 10; background: rgba(0,0,0,.35); display: grid; place-items: center; overflow: hidden; cursor: pointer; border-bottom: 1px solid var(--border); }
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
.ext-pill { position: absolute; top: 7px; right: 7px; padding: 2px 6px; border-radius: 5px; background: rgba(12,16,13,.82); border: 1px solid rgba(255,255,255,.14); color: #f4ede1; font-size: 10px; font-weight: 700; }
.file-grid.view-list .ext-pill { display: none; }
.card-body { padding: 10px 12px; display: flex; flex-direction: column; gap: 6px; min-width: 0; flex: 1; }
.file-grid.view-list .card-body { padding: 0; flex-direction: row; align-items: center; justify-content: space-between; gap: 12px; }
.card-title { font-weight: 600; font-size: 13px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; cursor: pointer; }
.card-title:hover { color: var(--accent); }
.card-meta { font-size: 11.5px; color: var(--muted); display: flex; justify-content: space-between; gap: 8px; }
.card-actions { display: flex; gap: 5px; flex-wrap: wrap; margin-top: 2px; }
.pagination { display: flex; align-items: center; justify-content: space-between; gap: 10px; flex-wrap: wrap; padding-top: 4px; }
.page-btns { display: flex; gap: 4px; flex-wrap: wrap; }

/* Theme Swatch Cards */
.theme-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(165px, 1fr)); gap: 10px; }
.theme-card { padding: 10px 12px; border-radius: 9px; border: 1.5px solid var(--border); background: var(--panel-alt); cursor: pointer; text-align: left; color: var(--text); font: inherit; display: flex; flex-direction: column; gap: 8px; }
.theme-card.active { border-color: var(--accent); box-shadow: 0 0 0 1px var(--accent); }
.swatches { display: flex; gap: 6px; }
.swatch-dot { width: 18px; height: 18px; border-radius: 50%; border: 1px solid rgba(128,128,128,.35); }

/* Entity Cards (Markdown / Websites) */
.entity-card { background: var(--panel-alt); border: 1px solid var(--border); border-radius: 10px; padding: 14px; display: flex; flex-direction: column; gap: 8px; overflow: hidden; }
.entity-card a { color: var(--accent); text-decoration: none; font-weight: 700; word-break: break-all; }
.site-card { padding: 0; gap: 0; }
.site-thumb { position: relative; aspect-ratio: 16 / 10; background: #100e0c; overflow: hidden; border-bottom: 1px solid var(--border); cursor: pointer; container-type: inline-size; }
.site-thumb iframe { position: absolute; top: 0; left: 0; width: 1280px; height: 800px; border: 0; transform: scale(0.28); transform: scale(calc(100cqi / 1280px)); transform-origin: top left; pointer-events: none; background: #fff; }
.site-thumb-badge { position: absolute; bottom: 6px; right: 6px; padding: 2px 7px; border-radius: 5px; background: rgba(16, 14, 12, 0.84); border: 1px solid rgba(255, 255, 255, 0.14); color: #f4ede1; font-size: 10.5px; font-weight: 700; }
.site-thumb-refresh { position: absolute; top: 6px; right: 6px; padding: 2px 7px; border-radius: 5px; background: rgba(16, 14, 12, 0.82); border: 1px solid rgba(255, 255, 255, 0.18); color: #f4ede1; font-size: 11px; font-weight: 700; cursor: pointer; z-index: 2; }
.site-thumb-refresh:hover { border-color: var(--accent); color: var(--accent); }
.site-card-body { padding: 12px 14px; display: flex; flex-direction: column; gap: 8px; }
.mail-filters { display: flex; align-items: center; gap: 6px; flex-wrap: wrap; }
.mail-chip { padding: 4px 10px; border-radius: 999px; font-size: 12px; font-weight: 600; border: 1px solid var(--border); background: var(--bg); color: var(--muted); cursor: pointer; }
.mail-chip.active { background: var(--accent); color: var(--accent-ink); border-color: var(--accent); }
.mail-table-wrap { overflow-x: auto; border: 1px solid var(--border); border-radius: 9px; background: var(--bg); }
.mail-table-wrap table td { vertical-align: middle; }
.mail-note { max-width: 280px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }

/* Admin Extension Category Cards */
.ext-cat-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(240px, 1fr)); gap: 10px; }
.ext-cat-card { background: var(--panel-alt); border: 1px solid var(--border); border-radius: 9px; padding: 12px; display: flex; flex-direction: column; gap: 8px; }
.ext-chip-wrap { display: flex; flex-wrap: wrap; gap: 5px; }
.ext-chip { display: inline-flex; align-items: center; gap: 4px; padding: 3px 8px; border-radius: 999px; font-size: 11.5px; font-weight: 600; border: 1px solid var(--border); background: var(--bg); color: var(--muted); cursor: pointer; }
.ext-chip.on { border-color: var(--accent); color: var(--accent); background: rgba(143,190,115,.12); }

/* Tables */
table { width: 100%; border-collapse: collapse; font-size: 13px; }
th, td { text-align: left; padding: 8px; border-bottom: 1px solid var(--border); }
th { color: var(--muted); font-weight: 600; }

/* Modals (Fixed flex-fit viewport!) */
.modal-backdrop { position: fixed; inset: 0; background: rgba(0,0,0,.78); display: flex; align-items: center; justify-content: center; z-index: 100; padding: 16px; }
.modal-card { width: min(1120px, 96vw); height: min(800px, 92vh); background: var(--panel); border: 1px solid var(--border); border-radius: 12px; display: flex; flex-direction: column; overflow: hidden; }
.modal-card.compact { width: min(520px, 95vw); height: auto; max-height: 90vh; }
.modal-head { display: flex; align-items: center; justify-content: space-between; gap: 10px; padding: 10px 14px; border-bottom: 1px solid var(--border); flex-shrink: 0; flex-wrap: wrap; }
.modal-body { flex: 1; min-height: 0; min-width: 0; display: flex; align-items: center; justify-content: center; overflow: hidden; background: #0e0d0b; position: relative; }
.modal-body.padded { padding: 16px; display: flex; flex-direction: column; align-items: stretch; justify-content: flex-start; overflow: auto; background: var(--panel); gap: 12px; }
.modal-body img, .modal-body video { max-width: 100%; max-height: 100%; width: auto; height: auto; object-fit: contain; display: block; }
.modal-body audio { width: min(520px, 90%); }
.modal-frame { width: 100%; height: 100%; flex: 1; border: 0; display: block; background: var(--bg); }
.md-split { display: grid; grid-template-columns: 1fr 1fr; gap: 12px; flex: 1; min-height: 0; }
@media (max-width: 760px) { .md-split { grid-template-columns: 1fr; } }
.md-preview { background: var(--bg); border: 1px solid var(--border); border-radius: 7px; padding: 14px 18px; overflow: auto; }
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

    <!-- Markdown Library Pane (Clean Library First + Modal Editor) -->
    <section id="pane-markdown" class="panel hidden" style="display:flex;flex-direction:column;gap:14px;">
      <div class="between">
        <div>
          <h2>Markdown Library</h2>
          <p class="muted">Create, preview, and edit Markdown documents with automatic revision backups.</p>
        </div>
        <div class="row">
          <input id="md-search" type="text" placeholder="Filter Markdown…" style="width:200px;" />
          <button id="btn-open-md-create" class="btn primary" type="button">+ New Markdown</button>
        </div>
      </div>
      <div id="md-list" class="card-grid"></div>
    </section>

    <!-- Hosted Websites Pane (Cards First + Modal Publisher) -->
    <section id="pane-websites" class="panel hidden" style="display:flex;flex-direction:column;gap:14px;">
      <div class="between">
        <div>
          <h2>Hosted Websites</h2>
          <p class="muted">Publish static websites from ZIP packages, served at <code>/&lt;slug&gt;/</code>.</p>
        </div>
        <div class="row">
          <button id="btn-refresh-websites" class="btn sm" type="button">Refresh</button>
          <button id="btn-open-ws-modal" class="btn primary" type="button">+ Publish Website</button>
        </div>
      </div>
      <div id="website-list" class="card-grid"></div>
    </section>

    <!-- Stalwart Mail Pane (Cards First + Modal Creator) -->
    <section id="pane-mail" class="panel hidden" style="display:flex;flex-direction:column;gap:14px;">
      <div class="between">
        <div>
          <h2>Your Mailboxes</h2>
          <p class="muted">Manage your Stalwart email accounts and open Webmail.</p>
        </div>
        <div class="row">
          <a id="btn-open-webmail" class="btn hidden" href="#" target="_blank" rel="noopener">Open Webmail</a>
          <button id="btn-open-mail-modal" class="btn primary" type="button">+ Create Mailbox</button>
        </div>
      </div>
      <div id="mail-domain-chips" class="mail-filters"></div>
      <div id="mail-list"></div>
    </section>

    <!-- Account & Theme Pane -->
    <section id="pane-account" class="hidden" style="display:flex;flex-direction:column;gap:var(--gap);">
      <div class="panel" style="display:flex;flex-direction:column;gap:12px;">
        <h2>Theme &amp; Density</h2>
        <div id="theme-cards" class="theme-grid"></div>
        <div class="row" style="margin-top:4px;">
          <span class="muted">Layout Density:</span>
          <div id="density-group" class="seg-group">
            <button class="seg-btn" data-density="minimal" type="button">Minimal</button>
            <button class="seg-btn" data-density="compact" type="button">Compact</button>
            <button class="seg-btn active" data-density="comfortable" type="button">Comfortable</button>
            <button class="seg-btn" data-density="spacious" type="button">Spacious</button>
          </div>
        </div>
      </div>

      <div class="panel" style="display:flex;flex-direction:column;gap:10px;">
        <h2>Desktop &amp; Mobile Client Connection</h2>
        <p class="muted">Sign into the 7DataBin desktop or Android client with this Server URL and your account credentials.</p>
        <div class="row"><span class="muted">Server URL:</span><code id="acct-server-url"></code></div>
        <div class="row">
          <span class="muted">API Key:</span>
          <code id="acct-api-key"></code>
          <button id="btn-copy-key" class="btn sm" type="button">Copy</button>
          <button id="btn-reroll-key" class="btn danger sm" type="button">Reroll Key</button>
        </div>
      </div>
    </section>

    <!-- Admin Panel Pane (Sub-Tabbed, Clean & Scalable) -->
    <section id="pane-admin" class="hidden" style="display:flex;flex-direction:column;gap:var(--gap);">
      <div id="admin-stats" class="stats"></div>

      <nav class="tabs" id="admin-subtabs">
        <button class="tab active" data-apane="general" type="button">General &amp; Mail</button>
        <button class="tab" data-apane="extensions" type="button">Allowed File Types</button>
        <button class="tab" data-apane="users" type="button">Users</button>
        <button id="atab-maildir" class="tab hidden" data-apane="maildir" type="button">Mail Directory</button>
        <button class="tab" data-apane="audit" type="button">Audit Log</button>
      </nav>

      <!-- Admin: General & Stalwart -->
      <form id="apane-general" class="panel" style="display:flex;flex-direction:column;gap:14px;">
        <div class="between">
          <h2>Server Settings</h2>
          <div class="row">
            <button id="btn-adm-check-update" class="btn sm" type="button">Check Server Updates</button>
            <button id="btn-adm-install-update" class="btn primary sm hidden" type="button">Install Server Update</button>
          </div>
        </div>
        <div id="adm-update-notes" class="panel hidden" style="padding:10px 12px;background:var(--bg);font-size:12.5px;white-space:pre-wrap;max-height:140px;overflow:auto;"></div>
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
        <hr style="border:0;border-top:1px solid var(--border);width:100%;" />
        <h3>Websites &amp; Flat HTML Safeguards</h3>
        <div class="grid2">
          <label class="row" style="flex-direction:row;align-items:center;gap:8px;cursor:pointer;color:var(--text);">
            <input id="adm-allow-html" type="checkbox" style="width:auto;" />
            <span>Render uploaded <code>.html</code>/<code>.htm</code> files as live webpages (keep off on untrusted public hosts)</span>
          </label>
          <label class="row" style="flex-direction:row;align-items:center;gap:8px;cursor:pointer;color:var(--text);">
            <input id="adm-ws-php" type="checkbox" style="width:auto;" />
            <span>Allow PHP execution (<code>.php</code> / <code>index.php</code>) in hosted websites</span>
          </label>
          <label><span>PHP-CGI Binary Path</span><input id="adm-ws-php-bin" type="text" placeholder="php-cgi (or C:\php\php-cgi.exe)" /></label>
        </div>
        <hr style="border:0;border-top:1px solid var(--border);width:100%;" />
        <h3>Stalwart Mail Integration (Optional)</h3>
        <div class="grid2">
          <label><span>Stalwart JMAP URL</span><input id="adm-st-url" type="url" placeholder="https://mail.example.com/jmap" /></label>
          <label><span>Stalwart API Token</span><input id="adm-st-token" type="password" placeholder="Bearer token" /></label>
          <label><span>Webmail URL</span><input id="adm-st-webmail" type="url" placeholder="https://webmail.example.com" /></label>
          <label><span>Excluded Domains (comma-separated)</span><input id="adm-st-excl" type="text" placeholder="mail.example.com" /></label>
        </div>
        <div><button class="btn primary" type="submit">Save General Settings</button></div>
      </form>

      <!-- Admin: Allowed File Types (Interactive Category Cards + Pills) -->
      <div id="apane-extensions" class="panel hidden" style="display:flex;flex-direction:column;gap:14px;">
        <div class="between">
          <div>
            <h2>Allowed File Types</h2>
            <p class="muted">Click any extension pill to toggle it on/off, or toggle an entire category.</p>
          </div>
          <div class="row">
            <input id="adm-custom-ext" type="text" placeholder="Add custom ext (e.g. psd)" style="width:185px;" />
            <button id="btn-add-ext" class="btn sm" type="button">+ Add</button>
            <button id="btn-save-exts" class="btn primary" type="button">Save File Policy</button>
          </div>
        </div>
        <div id="ext-category-cards" class="ext-cat-grid"></div>
      </div>

      <!-- Admin: Users (Searchable & Paginated) -->
      <div id="apane-users" class="panel hidden" style="display:flex;flex-direction:column;gap:12px;">
        <div class="between">
          <h2>Users</h2>
          <div class="row">
            <input id="adm-user-search" type="text" placeholder="Search email…" style="width:200px;" />
            <select id="adm-user-role-filter">
              <option value="all">All roles</option>
              <option value="admin">Admins</option>
              <option value="user">Users</option>
              <option value="banned">Banned</option>
            </select>
          </div>
        </div>
        <div style="overflow-x:auto;">
          <table>
            <thead><tr><th>Email</th><th>Role</th><th>Files</th><th>Storage</th><th>Status</th><th>Actions</th></tr></thead>
            <tbody id="admin-users-body"></tbody>
          </table>
        </div>
        <div id="adm-users-pagination" class="pagination"></div>
      </div>

      <!-- Admin: Mail Ownership -->
      <div id="apane-maildir" class="panel hidden" style="display:flex;flex-direction:column;gap:12px;">
        <h2>Stalwart Mail Ownership Directory</h2>
        <div style="overflow-x:auto;">
          <table>
            <thead><tr><th>Mailbox</th><th>Display Name</th><th>Assigned Owner</th><th>Action</th></tr></thead>
            <tbody id="admin-mail-body"></tbody>
          </table>
        </div>
      </div>

      <!-- Admin: Audit Log (Searchable & Paginated) -->
      <div id="apane-audit" class="panel hidden" style="display:flex;flex-direction:column;gap:12px;">
        <div class="between">
          <h2>Audit Log</h2>
          <input id="adm-audit-search" type="text" placeholder="Filter action or actor…" style="width:220px;" />
        </div>
        <div style="overflow-x:auto;">
          <table>
            <thead><tr><th>Time</th><th>Actor</th><th>Action</th><th>Detail</th></tr></thead>
            <tbody id="admin-audit-body"></tbody>
          </table>
        </div>
      </div>
    </section>
  </main>

  <footer class="muted" style="text-align:center;padding:10px 0 4px;border-top:1px solid var(--border);font-size:12px;">
    Powered by <a href="https://github.com/ArmstrongThomas/7db" target="_blank" rel="noopener" style="color:var(--muted);text-decoration:underline;">7DataBin</a>
    · <a href="https://7db.pw/tommy/" target="_blank" rel="noopener" style="color:var(--muted);text-decoration:underline;">Built by Tommy</a>
  </footer>
</div>

<!-- Lightbox File Preview Modal -->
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
        <button id="preview-edit" class="btn primary sm hidden" type="button">Edit</button>
        <button id="preview-copy" class="btn sm" type="button">Copy</button>
        <a id="preview-dl" class="btn sm" href="#" download>Download</a>
        <a id="preview-open-tab" class="btn primary sm" href="#" target="_blank" rel="noopener">Open Tab</a>
        <button id="preview-close" class="btn sm" type="button">Close</button>
      </div>
    </div>
    <div id="preview-body" class="modal-body"></div>
  </div>
</div>

<!-- Plaintext / Code Editor Modal -->
<div id="text-modal" class="modal-backdrop hidden">
  <div class="modal-card">
    <div class="modal-head">
      <strong id="text-modal-title">Edit File</strong>
      <div class="row">
        <button id="btn-text-save" class="btn primary sm" type="button">Save Changes</button>
        <button id="btn-text-close" class="btn sm" type="button">Close</button>
      </div>
    </div>
    <div class="modal-body padded">
      <textarea id="text-source" style="flex:1;height:100%;min-height:380px;font-family:ui-monospace,SFMono-Regular,Consolas,monospace;font-size:13px;line-height:1.55;"></textarea>
    </div>
  </div>
</div>

<!-- Markdown Editor Modal -->
<div id="md-modal" class="modal-backdrop hidden">
  <div class="modal-card">
    <div class="modal-head">
      <strong id="md-modal-title">New Markdown Document</strong>
      <div class="row">
        <input id="md-filename" type="text" placeholder="notes.md" style="width:220px;" />
        <button id="btn-md-save" class="btn primary sm" type="button">Publish</button>
        <button id="btn-md-close" class="btn sm" type="button">Close</button>
      </div>
    </div>
    <div class="modal-body padded">
      <div class="md-split">
        <textarea id="md-source" style="height:100%;min-height:360px;font-family:ui-monospace,Consolas,monospace;" placeholder="# Write Markdown here…"></textarea>
        <div id="md-live-preview" class="md-preview"></div>
      </div>
    </div>
  </div>
</div>

<!-- Publish Website Modal -->
<div id="ws-modal" class="modal-backdrop hidden">
  <form id="website-form" class="modal-card compact">
    <div class="modal-head">
      <strong>Publish Static Website (.zip)</strong>
      <button id="btn-ws-close" class="btn sm" type="button">Close</button>
    </div>
    <div class="modal-body padded">
      <p class="muted">ZIP archive up to 2,000 files / 100 MiB extracted. Served at <code>/&lt;slug&gt;/</code>.</p>
      <label><span>Site Slug (optional, e.g. my-gallery)</span><input id="ws-slug" type="text" placeholder="auto-generated if blank" /></label>
      <label><span>Title (optional)</span><input id="ws-title" type="text" placeholder="My Site" /></label>
      <label><span>ZIP Package</span><input id="ws-zip" type="file" accept=".zip" required /></label>
      <div class="row" style="justify-content:flex-end;">
        <button class="btn primary" type="submit">Publish Website</button>
      </div>
    </div>
  </form>
</div>

<!-- Create Mailbox Modal -->
<div id="mail-modal" class="modal-backdrop hidden">
  <form id="mail-create-form" class="modal-card compact">
    <div class="modal-head">
      <strong>Create Stalwart Mailbox</strong>
      <button id="btn-mail-close" class="btn sm" type="button">Close</button>
    </div>
    <div class="modal-body padded">
      <label><span>Local Part (before @)</span><input id="mc-local" type="text" placeholder="alex" required /></label>
      <label><span>Domain</span><select id="mc-domain" required></select></label>
      <label><span>Display Name</span><input id="mc-display" type="text" placeholder="Alex" /></label>
      <label><span>Password (min 8 chars)</span><input id="mc-pass" type="password" minlength="8" required /></label>
      <div class="row" style="justify-content:flex-end;">
        <button class="btn primary" type="submit">Create Mailbox</button>
      </div>
    </div>
  </form>
</div>

<script>
const $ = (id) => document.getElementById(id);
const esc = (s) => String(s ?? '').replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;').replace(/'/g, '&#39;');

const THEMES = [
  { id: 'earth-dark', name: 'Earth Dark', colors: ['#181613', '#312a22', '#8fbe73'] },
  { id: 'earth-light', name: 'Earth Light', colors: ['#f4efe6', '#fffcf7', '#567f43'] },
  { id: 'violet-dark', name: 'Violet Dark', colors: ['#17111f', '#2d213a', '#f1d94f'] },
  { id: 'violet-light', name: 'Violet Light', colors: ['#faf6ff', '#f2ebfc', '#7f49c9'] },
  { id: 'midnight-violet', name: 'Midnight Violet', colors: ['#090b16', '#181e3b', '#8b86ff'] },
  { id: 'warm-paper', name: 'Warm Paper', colors: ['#f3ede1', '#fffbf3', '#3f7655'] },
  { id: 'terminal', name: 'Terminal', colors: ['#020705', '#091a11', '#34f27d'] },
  { id: 'contrast-dark', name: 'Contrast Dark', colors: ['#050505', '#1a1a1a', '#00e886'] },
  { id: 'contrast-light', name: 'Contrast Light', colors: ['#ffffff', '#f0f0f0', '#005fcc'] },
];

const EXT_CATEGORIES = {
  Images: ['png','jpg','jpeg','gif','webp','svg','bmp','ico','avif'],
  Video: ['mp4','webm','mov','mkv'],
  Audio: ['mp3','wav','ogg','flac','m4a'],
  Documents: ['txt','md','pdf','json','csv','log','xml','yaml','yml'],
  Archives: ['zip','7z','tar','gz','rar'],
  '3D Models': ['glb','gltf','obj','stl','ply'],
  Flash: ['swf'],
  Code: ['rs','ts','js','py','php','c','cpp','h','go','sh','ps1','css','html']
};

const IMG_EXTS = new Set(['png','jpg','jpeg','gif','webp','bmp','ico','avif']);
const VID_EXTS = new Set(['mp4','webm','mov','mkv']);
const AUD_EXTS = new Set(['mp3','wav','ogg','flac','m4a']);
const MODEL_EXTS = new Set(['glb','gltf','obj','stl','ply']);
const ZIP_EXTS = new Set(['zip','7z','tar','gz','rar']);

let me = null;
let authMode = 'login';
let allFiles = [];
let allMdFiles = [];
let filesMeta = { total: 0, page: 1, limit: 24, total_pages: 1 };
let viewMode = localStorage.getItem('7db_view') || 'grid';
let thumbSize = localStorage.getItem('7db_size') || 'md';
let previewIndex = -1;
let editingMdId = null;
let searchDebounce = null;
let adminData = null;
let adminExts = new Set();
let adminUsersPage = 1;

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
  document.querySelectorAll('.theme-card').forEach((c) => c.classList.toggle('active', c.dataset.theme === (theme || 'earth-dark')));
  document.querySelectorAll('#density-group .seg-btn').forEach((b) => b.classList.toggle('active', b.dataset.density === (density || 'comfortable')));
}

function buildThemeCards() {
  const grid = $('theme-cards');
  grid.innerHTML = '';
  for (const t of THEMES) {
    const card = document.createElement('button');
    card.type = 'button';
    card.className = 'theme-card';
    card.dataset.theme = t.id;
    card.innerHTML = `<div class="swatches">${t.colors.map((c) => `<span class="swatch-dot" style="background:${c}"></span>`).join('')}</div><strong>${t.name}</strong>`;
    card.onclick = async () => {
      const density = document.documentElement.dataset.density || 'comfortable';
      applyPrefs(t.id, density);
      await api('/web/prefs', { method: 'PUT', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ theme: t.id, density }) });
      toast('Theme set to ' + t.name);
    };
    grid.appendChild(card);
  }
  document.querySelectorAll('#density-group .seg-btn').forEach((b) => {
    b.onclick = async () => {
      const theme = document.documentElement.dataset.theme || 'earth-dark';
      applyPrefs(theme, b.dataset.density);
      await api('/web/prefs', { method: 'PUT', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ theme, density: b.dataset.density }) });
      toast('Density updated');
    };
  });
}

function renderMdPreview() {
  const src = $('md-source').value;
  if (window.marked && window.DOMPurify) $('md-live-preview').innerHTML = DOMPurify.sanitize(marked.parse(src));
  else $('md-live-preview').textContent = src;
}

function buildThumbEl(f) {
  const box = document.createElement('div');
  box.className = 'thumb-box';
  const ext = (f.extension || '').toLowerCase();
  if (IMG_EXTS.has(ext)) {
    const img = document.createElement('img');
    img.src = f.raw_url || (f.url + '?raw=1'); img.alt = f.original_name; img.loading = 'lazy';
    box.appendChild(img);
  } else if (VID_EXTS.has(ext)) {
    const vid = document.createElement('video');
    vid.src = f.raw_url || (f.url + '?raw=1');
    vid.muted = true; vid.loop = true; vid.playsInline = true; vid.preload = 'metadata';
    box.onmouseenter = () => vid.play().catch(() => {});
    box.onmouseleave = () => vid.pause();
    box.appendChild(vid);
  } else {
    const tile = document.createElement('div');
    if (AUD_EXTS.has(ext)) { tile.className = 'thumb-tile tile-audio'; tile.innerHTML = `♪<small>${ext}</small>`; }
    else if (ext === 'swf') { tile.className = 'thumb-tile tile-swf'; tile.innerHTML = `SWF<small>Flash</small>`; }
    else if (ext === 'md') { tile.className = 'thumb-tile tile-md'; tile.innerHTML = `MD<small>Markdown</small>`; }
    else if (MODEL_EXTS.has(ext)) { tile.className = 'thumb-tile tile-model'; tile.innerHTML = `3D<small>${ext}</small>`; }
    else if (ZIP_EXTS.has(ext)) { tile.className = 'thumb-tile tile-zip'; tile.innerHTML = `${ext.toUpperCase()}<small>Archive</small>`; }
    else { tile.className = 'thumb-tile tile-doc'; tile.innerHTML = `${(ext || 'FILE').toUpperCase()}<small>File</small>`; }
    box.appendChild(tile);
  }
  const badge = document.createElement('span');
  badge.className = 'ext-pill'; badge.textContent = (ext || 'FILE').toUpperCase();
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
  const mk = (label, p, active = false, disabled = false) => {
    const b = document.createElement('button');
    b.type = 'button'; b.className = 'btn sm' + (active ? ' primary' : '');
    b.textContent = label; b.disabled = disabled;
    b.onclick = () => { filesMeta.page = p; loadFiles(); window.scrollTo({ top: 0, behavior: 'smooth' }); };
    return b;
  };
  btns.appendChild(mk('« Prev', filesMeta.page - 1, false, filesMeta.page <= 1));
  for (let p = Math.max(1, filesMeta.page - 2); p <= Math.min(filesMeta.total_pages, filesMeta.page + 2); p++) {
    btns.appendChild(mk(String(p), p, p === filesMeta.page));
  }
  btns.appendChild(mk('Next »', filesMeta.page + 1, false, filesMeta.page >= filesMeta.total_pages));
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
    title.className = 'card-title'; title.title = f.original_name; title.textContent = f.original_name;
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

function renderMdLibrary() {
  const q = $('md-search').value.trim().toLowerCase();
  const list = $('md-list');
  list.innerHTML = '';
  const items = allMdFiles.filter((f) => !q || f.original_name.toLowerCase().includes(q));
  if (!items.length) {
    list.innerHTML = '<p class="muted">No Markdown documents yet. Click <strong>+ New Markdown</strong> to create one.</p>';
    return;
  }
  for (const f of items) {
    const card = document.createElement('div');
    card.className = 'entity-card';
    card.innerHTML = `<a href="${esc(f.url)}" target="_blank" rel="noopener">${esc(f.original_name)}</a><p class="muted">${fmtBytes(f.size_bytes)} · ${f.view_count} views · ${esc((f.created_at || '').slice(0, 10))}</p>`;
    const row = document.createElement('div');
    row.className = 'row';
    const prevBtn = document.createElement('button');
    prevBtn.className = 'btn sm'; prevBtn.textContent = 'Preview';
    prevBtn.onclick = () => openPreviewFile(f);
    const editBtn = document.createElement('button');
    editBtn.className = 'btn primary sm'; editBtn.textContent = 'Edit';
    editBtn.onclick = async () => {
      const doc = await api('/web/markdown/' + f.id);
      editingMdId = doc.id;
      $('md-modal-title').textContent = 'Editing ' + doc.original_name;
      $('md-filename').value = doc.original_name; $('md-filename').disabled = true;
      $('md-source').value = doc.content; $('btn-md-save').textContent = 'Save Changes';
      renderMdPreview();
      $('md-modal').classList.remove('hidden');
    };
    const cp = document.createElement('button');
    cp.className = 'btn sm'; cp.textContent = 'Copy Link';
    cp.onclick = async () => { await navigator.clipboard.writeText(f.url); toast('Link copied!'); };
    row.append(prevBtn, editBtn, cp);
    card.appendChild(row);
    list.appendChild(card);
  }
}

async function loadMarkdownLibrary() {
  const data = await api('/web/files?type=markdown&limit=100&page=1');
  allMdFiles = data.files || [];
  renderMdLibrary();
}

async function loadWebsites() {
  const sites = await api('/web/websites');
  const list = $('website-list');
  list.innerHTML = '';
  if (!sites.length) {
    list.innerHTML = '<p class="muted">No hosted websites yet. Click <strong>+ Publish Website</strong> to upload a ZIP package.</p>';
    return;
  }
  for (const s of sites) {
    const card = document.createElement('div');
    card.className = 'entity-card site-card';

    const thumb = document.createElement('div');
    thumb.className = 'site-thumb';
    thumb.title = 'Click to preview ' + s.slug + '/';
    const iframe = document.createElement('iframe');
    iframe.src = s.url;
    iframe.loading = 'lazy';
    iframe.tabIndex = -1;
    iframe.setAttribute('sandbox', 'allow-scripts allow-same-origin');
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
      iframe.src = s.url + sep + '_t=' + Date.now();
    };
    thumb.append(iframe, refThumb, badge);
    thumb.onclick = () => openPreviewFile({
      original_name: (s.title || s.slug) + ' (Website)',
      extension: 'html',
      size_bytes: s.total_bytes,
      view_count: s.file_count,
      created_at: (s.updated_at || '').slice(0, 10),
      url: s.url,
      raw_url: s.url,
      download_url: s.url
    });

    const body = document.createElement('div');
    body.className = 'site-card-body';
    body.innerHTML = `<a href="${esc(s.url)}" target="_blank" rel="noopener">${esc(s.title || (s.slug + '/'))}</a><p class="muted">${s.file_count} files · ${fmtBytes(s.total_bytes)} · updated ${esc((s.updated_at || '').slice(0, 10))}</p>`;

    const row = document.createElement('div');
    row.className = 'row';
    const openA = document.createElement('a');
    openA.className = 'btn primary sm'; openA.href = s.url; openA.target = '_blank'; openA.rel = 'noopener'; openA.textContent = 'Open';
    const dlA = document.createElement('a');
    dlA.className = 'btn sm'; dlA.href = '/web/websites/' + encodeURIComponent(s.slug) + '/download'; dlA.download = s.slug + '.zip'; dlA.textContent = 'Download ZIP';
    const upd = document.createElement('button');
    upd.className = 'btn sm'; upd.textContent = 'Update ZIP';
    upd.onclick = () => { $('ws-slug').value = s.slug; $('ws-title').value = s.title; $('ws-modal').classList.remove('hidden'); };
    const ren = document.createElement('button');
    ren.className = 'btn sm'; ren.textContent = 'Rename';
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
    del.className = 'btn danger sm'; del.textContent = 'Delete';
    del.onclick = async () => {
      if (!confirm('Delete website ' + s.slug + '?')) return;
      await api('/web/websites/' + encodeURIComponent(s.slug), { method: 'DELETE' });
      toast('Website deleted'); loadWebsites();
    };
    row.append(openA, dlA, upd, ren, del);
    body.appendChild(row);
    card.append(thumb, body);
    list.appendChild(card);
  }
}

let allMailboxes = [];
let activeMailDomain = 'all';

function renderMailList() {
  const chips = $('mail-domain-chips');
  chips.innerHTML = '';
  const counts = new Map();
  for (const m of allMailboxes) {
    const dom = (m.email.split('@')[1] || '').toLowerCase();
    counts.set(dom, (counts.get(dom) || 0) + 1);
  }
  if (counts.size > 1) {
    const mkChip = (val, label) => {
      const b = document.createElement('button');
      b.type = 'button';
      b.className = 'mail-chip' + (activeMailDomain === val ? ' active' : '');
      b.textContent = label;
      b.onclick = () => { activeMailDomain = val; renderMailList(); };
      return b;
    };
    chips.appendChild(mkChip('all', `All (${allMailboxes.length})`));
    for (const [dom, cnt] of Array.from(counts.entries()).sort()) {
      chips.appendChild(mkChip(dom, `@${dom} (${cnt})`));
    }
  }

  const list = $('mail-list');
  list.innerHTML = '';
  const items = allMailboxes.filter((m) => {
    if (activeMailDomain === 'all') return true;
    return (m.email.split('@')[1] || '').toLowerCase() === activeMailDomain;
  });
  if (!items.length) {
    list.innerHTML = '<p class="muted">No mailboxes assigned to your account yet.</p>';
    return;
  }
  const wrap = document.createElement('div');
  wrap.className = 'mail-table-wrap';
  const tbl = document.createElement('table');
  tbl.innerHTML = '<thead><tr><th>Mailbox</th><th>Display Name</th><th>Created</th><th style="text-align:right;">Actions</th></tr></thead><tbody></tbody>';
  const tbody = tbl.querySelector('tbody');
  for (const m of items) {
    const tr = document.createElement('tr');
    const note = (m.display_name || '—').replace(/^Created via 7DataBin by .+$/, '—');
    tr.innerHTML = `<td><strong>${esc(m.email)}</strong></td><td class="muted mail-note" title="${esc(m.display_name || '')}">${esc(note)}</td><td class="muted">${esc((m.created_at || '').slice(0, 10))}</td><td><div class="row" style="justify-content:flex-end;"></div></td>`;
    const act = tr.querySelector('td:last-child .row');
    const cp = document.createElement('button');
    cp.className = 'btn sm'; cp.textContent = 'Copy';
    cp.onclick = async () => { await navigator.clipboard.writeText(m.email); toast('Copied ' + m.email); };
    const pw = document.createElement('button');
    pw.className = 'btn sm'; pw.textContent = 'Password';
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
      try { await api('/web/mail/accounts/' + m.id, { method: 'DELETE' }); toast('Mailbox deleted'); loadMail(); }
      catch (e) { toast(e.message, 'error'); }
    };
    act.append(cp, pw, del);
    tbody.appendChild(tr);
  }
  wrap.appendChild(tbl);
  list.appendChild(wrap);
}

async function loadMail() {
  const data = await api('/web/mail/overview');
  if (!data.enabled) return;
  if (data.webmail_url) { $('btn-open-webmail').href = data.webmail_url; $('btn-open-webmail').classList.remove('hidden'); }
  const domSel = $('mc-domain');
  domSel.innerHTML = '';
  for (const d of data.domains) {
    const opt = document.createElement('option'); opt.value = d.name; opt.textContent = '@' + d.name; domSel.appendChild(opt);
  }
  allMailboxes = data.mailboxes || [];
  renderMailList();
}

function renderExtensionCards() {
  const grid = $('ext-category-cards');
  grid.innerHTML = '';
  const known = new Set();
  const buildCard = (cat, exts) => {
    const card = document.createElement('div');
    card.className = 'ext-cat-card';
    const allOn = exts.every((x) => adminExts.has(x));
    const head = document.createElement('div');
    head.className = 'between';
    head.innerHTML = `<strong>${cat}</strong>`;
    const toggle = document.createElement('button');
    toggle.type = 'button'; toggle.className = 'btn sm';
    toggle.textContent = allOn ? 'Disable All' : 'Enable All';
    toggle.onclick = () => {
      for (const x of exts) { if (allOn) adminExts.delete(x); else adminExts.add(x); }
      renderExtensionCards();
    };
    head.appendChild(toggle);
    const wrap = document.createElement('div');
    wrap.className = 'ext-chip-wrap';
    for (const x of exts) {
      known.add(x);
      const chip = document.createElement('button');
      chip.type = 'button';
      chip.className = 'ext-chip' + (adminExts.has(x) ? ' on' : '');
      chip.textContent = '.' + x;
      chip.onclick = () => { if (adminExts.has(x)) adminExts.delete(x); else adminExts.add(x); renderExtensionCards(); };
      wrap.appendChild(chip);
    }
    card.append(head, wrap);
    grid.appendChild(card);
  };
  for (const [cat, exts] of Object.entries(EXT_CATEGORIES)) buildCard(cat, exts);
  const custom = Array.from(adminExts).filter((x) => !known.has(x));
  if (custom.length) buildCard('Custom', custom);
}

function renderAdminUsers() {
  if (!adminData) return;
  const q = $('adm-user-search').value.trim().toLowerCase();
  const rf = $('adm-user-role-filter').value;
  const filtered = adminData.users.filter((u) => {
    if (q && !u.email.toLowerCase().includes(q)) return false;
    if (rf === 'admin' && u.role !== 'admin') return false;
    if (rf === 'user' && u.role !== 'user') return false;
    if (rf === 'banned' && !u.is_banned) return false;
    return true;
  });
  const perPage = 15;
  const totalPages = Math.max(1, Math.ceil(filtered.length / perPage));
  adminUsersPage = Math.min(adminUsersPage, totalPages);
  const slice = filtered.slice((adminUsersPage - 1) * perPage, adminUsersPage * perPage);

  const tbody = $('admin-users-body');
  tbody.innerHTML = '';
  for (const u of slice) {
    const tr = document.createElement('tr');
    tr.innerHTML = `<td>${esc(u.email)}</td><td><span class="pill">${esc(u.role)}</span></td><td>${u.file_count}</td><td>${fmtBytes(u.total_bytes)}</td><td>${u.is_banned ? 'Banned' : 'Active'}</td><td></td>`;
    const td = tr.lastElementChild;
    const roleBtn = document.createElement('button');
    roleBtn.className = 'btn sm'; roleBtn.textContent = u.role === 'admin' ? 'Make User' : 'Make Admin';
    roleBtn.onclick = async () => {
      await api('/web/admin/users/' + u.id, { method: 'PATCH', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ role: u.role === 'admin' ? 'user' : 'admin' }) });
      toast('Updated role'); loadAdmin();
    };
    const banBtn = document.createElement('button');
    banBtn.className = 'btn danger sm'; banBtn.style.marginLeft = '6px'; banBtn.textContent = u.is_banned ? 'Unban' : 'Ban';
    banBtn.onclick = async () => {
      try {
        await api('/web/admin/users/' + u.id, { method: 'PATCH', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ is_banned: !u.is_banned }) });
        toast('Updated user status'); loadAdmin();
      } catch (e) { toast(e.message, 'error'); }
    };
    td.append(roleBtn, banBtn);
    tbody.appendChild(tr);
  }
  const bar = $('adm-users-pagination');
  bar.innerHTML = `<span class="muted">${filtered.length} users (page ${adminUsersPage} of ${totalPages})</span>`;
  if (totalPages > 1) {
    const btns = document.createElement('div'); btns.className = 'page-btns';
    const prev = document.createElement('button'); prev.className = 'btn sm'; prev.textContent = '« Prev'; prev.disabled = adminUsersPage <= 1; prev.onclick = () => { adminUsersPage--; renderAdminUsers(); };
    const next = document.createElement('button'); next.className = 'btn sm'; next.textContent = 'Next »'; next.disabled = adminUsersPage >= totalPages; next.onclick = () => { adminUsersPage++; renderAdminUsers(); };
    btns.append(prev, next); bar.appendChild(btns);
  }
}

function renderAdminAudit() {
  if (!adminData) return;
  const q = $('adm-audit-search').value.trim().toLowerCase();
  const body = $('admin-audit-body');
  body.innerHTML = '';
  for (const ev of adminData.audit_events || []) {
    if (q && !ev.action.toLowerCase().includes(q) && !(ev.actor_email || '').toLowerCase().includes(q) && !ev.detail.toLowerCase().includes(q)) continue;
    const tr = document.createElement('tr');
    tr.innerHTML = `<td class="muted">${esc(ev.created_at)}</td><td>${esc(ev.actor_email || '—')}</td><td><code>${esc(ev.action)}</code></td><td>${esc(ev.detail)}</td>`;
    body.appendChild(tr);
  }
}

async function loadAdmin() {
  adminData = await api('/web/admin/overview');
  const s = adminData.stats;
  $('admin-stats').innerHTML = `
    <div class="stat"><strong>${s.total_users}</strong><span class="muted">Users</span></div>
    <div class="stat"><strong>${s.active_files}</strong><span class="muted">Active Files</span></div>
    <div class="stat"><strong>${s.total_websites}</strong><span class="muted">Websites</span></div>
    <div class="stat"><strong>${s.total_mailboxes}</strong><span class="muted">Mailboxes</span></div>
    <div class="stat"><strong>${fmtBytes(s.total_bytes)}</strong><span class="muted">Storage</span></div>
    <div class="stat"><strong>${s.total_views}</strong><span class="muted">Total Views</span></div>
  `;
  const cfg = adminData.settings;
  $('adm-site-name').value = cfg.site_name;
  $('adm-public-url').value = cfg.public_url;
  $('adm-reg-mode').value = cfg.registration_mode;
  $('adm-reg-key').value = cfg.registration_key;
  $('adm-max-mb').value = cfg.max_file_size_mb;
  $('adm-slug-len').value = cfg.slug_length;
  $('adm-retention').value = cfg.retention_days;
  $('adm-st-url').value = cfg.stalwart_api_url || '';
  $('adm-st-token').value = cfg.stalwart_api_token || '';
  $('adm-st-webmail').value = cfg.stalwart_webmail_url || '';
  $('adm-st-excl').value = (cfg.stalwart_excluded_domains || []).join(', ');
  $('adm-ws-php').checked = Boolean(cfg.website_php_enabled);
  $('adm-ws-php-bin').value = cfg.website_php_bin || 'php-cgi';
  $('adm-allow-html').checked = Boolean(cfg.allow_inline_html);

  adminExts = new Set(cfg.allowed_extensions || []);
  renderExtensionCards();
  renderAdminUsers();
  renderAdminAudit();

  const mailDir = await api('/web/admin/mail');
  $('atab-maildir').classList.toggle('hidden', !mailDir.enabled);
  if (mailDir.enabled) {
    const trackedMap = new Map(mailDir.tracked.map((m) => [m.stalwart_account_id, m]));
    const mb = $('admin-mail-body');
    mb.innerHTML = '';
    for (const acc of mailDir.directory) {
      const tr = document.createElement('tr');
      const curOwner = trackedMap.get(acc.id)?.owner_email || '';
      tr.innerHTML = `<td>${esc(acc.email)}</td><td>${esc(acc.display_name || '—')}</td><td><input type="text" value="${esc(curOwner)}" placeholder="user@domain" style="width:190px;" /></td><td></td>`;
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

async function saveAdminSettingsPayload() {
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
      allowed_extensions: Array.from(adminExts),
      stalwart_api_url: $('adm-st-url').value.trim(),
      stalwart_api_token: $('adm-st-token').value.trim(),
      stalwart_webmail_url: $('adm-st-webmail').value.trim(),
      stalwart_excluded_domains: excl,
      website_php_enabled: $('adm-ws-php').checked,
      website_php_bin: $('adm-ws-php-bin').value.trim() || 'php-cgi',
      allow_inline_html: $('adm-allow-html').checked
    })
  });
  toast('Server settings saved live!');
  await boot();
}

const EDITABLE_TEXT_EXTS = new Set([
  'md','txt','log','json','csv','xml','yaml','yml','toml','rs','ts','tsx','js','jsx','py','php',
  'c','cpp','h','hpp','cs','go','java','kt','sh','bash','ps1','bat','css','html','htm','sql'
]);
let editingTextId = null;

async function openMarkdownEditorById(id) {
  try {
    const doc = await api('/web/markdown/' + id);
    editingMdId = doc.id;
    $('md-modal-title').textContent = 'Editing ' + doc.original_name;
    $('md-filename').value = doc.original_name; $('md-filename').disabled = true;
    $('md-source').value = doc.content; $('btn-md-save').textContent = 'Save Changes';
    renderMdPreview();
    $('md-modal').classList.remove('hidden');
  } catch (e) { toast(e.message, 'error'); }
}

async function openTextEditorById(id) {
  try {
    const doc = await api('/web/text/' + id);
    editingTextId = doc.id;
    $('text-modal-title').textContent = 'Editing ' + doc.original_name;
    $('text-source').value = doc.content;
    $('text-modal').classList.remove('hidden');
  } catch (e) { toast(e.message, 'error'); }
}

function openPreviewFile(f, idx = -1, total = 0) {
  previewIndex = idx;
  const ext = (f.extension || '').toLowerCase();
  const raw = f.raw_url || (f.url + '?raw=1');
  $('preview-title').textContent = f.original_name;
  const pos = idx >= 0 && total > 0 ? ` (${idx + 1}/${total})` : '';
  $('preview-meta').textContent = `${fmtBytes(f.size_bytes)} · ${f.view_count} views · ${f.created_at}${pos}`;
  $('preview-open-tab').href = f.url;
  $('preview-dl').href = f.download_url || (f.url + '?download=1');
  $('preview-prev').disabled = idx <= 0;
  $('preview-next').disabled = idx < 0 || idx >= total - 1;
  $('preview-copy').onclick = async () => { await navigator.clipboard.writeText(f.url); toast('Link copied!'); };

  const editBtn = $('preview-edit');
  if (f.id && EDITABLE_TEXT_EXTS.has(ext) && !f.deleted_at) {
    editBtn.classList.remove('hidden');
    editBtn.onclick = () => {
      closePreviewModal();
      if (ext === 'md') openMarkdownEditorById(f.id);
      else openTextEditorById(f.id);
    };
  } else {
    editBtn.classList.add('hidden');
  }

  const body = $('preview-body');
  body.innerHTML = '';
  if (IMG_EXTS.has(ext)) {
    const img = document.createElement('img'); img.src = raw; img.alt = f.original_name; body.appendChild(img);
  } else if (VID_EXTS.has(ext)) {
    const v = document.createElement('video'); v.src = raw; v.controls = true; v.autoplay = true; v.playsInline = true; body.appendChild(v);
  } else if (AUD_EXTS.has(ext)) {
    const a = document.createElement('audio'); a.src = raw; a.controls = true; a.autoplay = true; body.appendChild(a);
  } else {
    const fr = document.createElement('iframe');
    fr.className = 'modal-frame';
    fr.src = f.url + '?embed=1';
    body.appendChild(fr);
  }
  $('preview-modal').classList.remove('hidden');
}

function openPreviewAt(idx) {
  if (idx < 0 || idx >= allFiles.length) return;
  openPreviewFile(allFiles[idx], idx, allFiles.length);
}

function closePreviewModal() {
  previewIndex = -1;
  $('preview-modal').classList.add('hidden');
  $('preview-body').innerHTML = '';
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
  $('user-pill').textContent = `${me.email} (${me.role})`;
  $('acct-server-url').textContent = window.location.origin;
  $('acct-api-key').textContent = me.api_key;
  $('tab-admin').classList.toggle('hidden', me.role !== 'admin');
  $('tab-mail').classList.toggle('hidden', !data.settings.mail_enabled);

  await loadFiles();
  loadedTabs.files = true;
  loadedTabs.markdown = false;
  loadedTabs.websites = false;
  loadedTabs.mail = false;
  loadedTabs.admin = false;
  syncRouteFromLocation();
}

function setAuthMode(mode) {
  authMode = mode;
  $('tab-login').classList.toggle('active', mode === 'login');
  $('tab-reg').classList.toggle('active', mode === 'register');
  $('auth-btn').textContent = mode === 'login' ? 'Sign In' : 'Create Account';
  $('reg-key-wrap').classList.toggle('hidden', mode !== 'register');
}

buildThemeCards();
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

let activeAdminSub = 'general';
const loadedTabs = { files: false, markdown: false, websites: false, mail: false, admin: false };

function activateAdminPane(sub, updateHash = true) {
  const valid = ['general', 'extensions', 'users', 'maildir', 'audit'];
  if (!valid.includes(sub)) sub = 'general';
  if (sub === 'maildir' && $('atab-maildir').classList.contains('hidden')) sub = 'general';
  activeAdminSub = sub;
  document.querySelectorAll('[data-apane]').forEach((b) => b.classList.toggle('active', b.dataset.apane === sub));
  valid.forEach((id) => $('apane-' + id).classList.toggle('hidden', id !== sub));
  if (updateHash && window.history && window.history.replaceState) {
    const targetHash = sub === 'general' ? '#admin' : `#admin/${sub}`;
    if (window.location.hash !== targetHash) window.history.replaceState(null, '', targetHash);
  }
}

function activatePane(p, updateHash = true) {
  if (p === 'settings' || p === 'themes') p = 'account';
  if (p === 'mail_accounts') p = 'mail';
  const valid = ['files', 'markdown', 'websites', 'mail', 'account', 'admin'];
  if (!valid.includes(p)) p = 'files';
  if (p === 'admin' && $('tab-admin').classList.contains('hidden')) p = 'files';
  if (p === 'mail' && $('tab-mail').classList.contains('hidden')) p = 'files';

  document.querySelectorAll('[data-pane]').forEach((b) => b.classList.toggle('active', b.dataset.pane === p));
  valid.forEach((id) => $('pane-' + id).classList.toggle('hidden', id !== p));

  if (updateHash && window.history && window.history.replaceState) {
    const targetHash = p === 'admin' && activeAdminSub !== 'general' ? `#admin/${activeAdminSub}` : `#${p}`;
    if (window.location.hash !== targetHash) window.history.replaceState(null, '', targetHash);
  }
  if (p === 'admin' && !loadedTabs.admin) { loadedTabs.admin = true; loadAdmin(); }
  if (p === 'websites' && !loadedTabs.websites) { loadedTabs.websites = true; loadWebsites(); }
  if (p === 'mail' && !loadedTabs.mail) { loadedTabs.mail = true; loadMail(); }
  if (p === 'markdown' && !loadedTabs.markdown) { loadedTabs.markdown = true; loadMarkdownLibrary(); }
}

function syncRouteFromLocation() {
  if (!me) return;
  const rawHash = window.location.hash.replace(/^#\/?/, '');
  if (rawHash) {
    const [routePart, queryPart] = rawHash.split('?');
    const [pane, sub] = routePart.toLowerCase().split('/');
    activatePane(pane, false);
    if (pane === 'admin' && sub) activateAdminPane(sub, false);
    if (queryPart) {
      const params = new URLSearchParams(queryPart);
      const editId = Number(params.get('edit'));
      if (editId > 0) {
        if (pane === 'markdown') openMarkdownEditorById(editId);
        else openTextEditorById(editId);
      }
    }
    return;
  }
  const path = window.location.pathname.replace(/^\/+|\/+$/g, '').toLowerCase();
  if (path === 'markdown') activatePane('markdown', false);
  else if (path === 'websites' || path === 'websites.php') activatePane('websites', false);
  else if (path === 'mail_accounts') activatePane('mail', false);
  else if (path === 'admin') activatePane('admin', false);
}

window.addEventListener('hashchange', syncRouteFromLocation);

document.querySelectorAll('[data-pane]').forEach((btn) => {
  btn.onclick = () => activatePane(btn.dataset.pane, true);
});

document.querySelectorAll('[data-apane]').forEach((btn) => {
  btn.onclick = () => activateAdminPane(btn.dataset.apane, true);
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

$('file-search').oninput = () => { clearTimeout(searchDebounce); searchDebounce = setTimeout(() => { filesMeta.page = 1; loadFiles(); }, 220); };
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

// Markdown modal
$('md-search').oninput = renderMdLibrary;
$('md-source').oninput = renderMdPreview;
$('btn-open-md-create').onclick = () => {
  editingMdId = null;
  $('md-modal-title').textContent = 'New Markdown Document';
  $('md-filename').disabled = false; $('md-filename').value = '';
  $('md-source').value = ''; $('btn-md-save').textContent = 'Publish';
  renderMdPreview();
  $('md-modal').classList.remove('hidden');
};
$('btn-md-close').onclick = () => $('md-modal').classList.add('hidden');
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
    }
    $('md-modal').classList.add('hidden');
    await loadMarkdownLibrary();
  } catch (err) { toast(err.message, 'error'); }
};

// Website modal
$('btn-refresh-websites').onclick = () => { loadedTabs.websites = true; loadWebsites(); };
$('btn-open-ws-modal').onclick = () => { $('ws-slug').value = ''; $('ws-title').value = ''; $('ws-zip').value = ''; $('ws-modal').classList.remove('hidden'); };
$('btn-ws-close').onclick = () => $('ws-modal').classList.add('hidden');
$('website-form').onsubmit = async (e) => {
  e.preventDefault();
  const file = $('ws-zip').files[0]; if (!file) return;
  try {
    const fd = new FormData();
    fd.append('slug', $('ws-slug').value.trim()); fd.append('title', $('ws-title').value.trim()); fd.append('zip', file);
    const res = await api('/web/websites', { method: 'POST', body: fd });
    toast('Published website: ' + res.url);
    $('ws-modal').classList.add('hidden');
    await loadWebsites();
  } catch (err) { toast(err.message, 'error'); }
};

// Mail modal
$('btn-open-mail-modal').onclick = () => $('mail-modal').classList.remove('hidden');
$('btn-mail-close').onclick = () => $('mail-modal').classList.add('hidden');
$('mail-create-form').onsubmit = async (e) => {
  e.preventDefault();
  try {
    const res = await api('/web/mail/accounts', {
      method: 'POST', headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ local_part: $('mc-local').value.trim(), domain: $('mc-domain').value, display_name: $('mc-display').value.trim(), password: $('mc-pass').value })
    });
    toast('Created mailbox: ' + res.email);
    $('mc-local').value = ''; $('mc-display').value = ''; $('mc-pass').value = '';
    $('mail-modal').classList.add('hidden');
    await loadMail();
  } catch (err) { toast(err.message, 'error'); }
};

// Admin controls
$('apane-general').onsubmit = async (e) => { e.preventDefault(); try { await saveAdminSettingsPayload(); } catch (err) { toast(err.message, 'error'); } };
$('btn-save-exts').onclick = async () => { try { await saveAdminSettingsPayload(); } catch (err) { toast(err.message, 'error'); } };
$('btn-add-ext').onclick = () => {
  const val = $('adm-custom-ext').value.trim().replace(/^\.+/, '').toLowerCase();
  if (!val || !/^[a-z0-9]+$/.test(val)) { toast('Enter alphanumeric extension only', 'error'); return; }
  adminExts.add(val); $('adm-custom-ext').value = ''; renderExtensionCards();
};
$('adm-user-search').oninput = () => { adminUsersPage = 1; renderAdminUsers(); };
$('adm-user-role-filter').onchange = () => { adminUsersPage = 1; renderAdminUsers(); };
$('adm-audit-search').oninput = renderAdminAudit;
$('btn-adm-check-update').onclick = async () => {
  try {
    const res = await api('/web/admin/check-update');
    const notesBox = $('adm-update-notes');
    const installBtn = $('btn-adm-install-update');
    if (res.update_available) {
      toast(`Server update v${res.latest_version} available (current v${res.current_version})!`);
      installBtn.textContent = `Install v${res.latest_version}`;
      installBtn.classList.remove('hidden');
      if (res.notes && res.notes.trim()) {
        notesBox.textContent = res.notes.trim();
        notesBox.classList.remove('hidden');
      }
    } else if (res.latest_version) {
      toast(`Server is up to date (v${res.current_version}).`);
      installBtn.classList.add('hidden');
      notesBox.classList.add('hidden');
    } else {
      toast(`Server v${res.current_version} (no GitHub releases published yet).`);
    }
  } catch (e) { toast('Update check failed: ' + e.message, 'error'); }
};
$('btn-adm-install-update').onclick = async () => {
  if (!confirm('Download and install the latest server binary and restart now?')) return;
  const btn = $('btn-adm-install-update');
  btn.disabled = true; btn.textContent = 'Updating…';
  try {
    const res = await api('/web/admin/install-update', { method: 'POST' });
    toast(res.message || 'Server updated! Reloading…');
    setTimeout(() => window.location.reload(), 3500);
  } catch (e) {
    toast('Server update failed: ' + e.message, 'error');
    btn.disabled = false; btn.textContent = 'Install Server Update';
  }
};

// Plaintext / Code editor modal
$('btn-text-close').onclick = () => $('text-modal').classList.add('hidden');
$('btn-text-save').onclick = async () => {
  if (!editingTextId) return;
  try {
    await api('/web/text/' + editingTextId, {
      method: 'PUT', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ content: $('text-source').value })
    });
    toast('File saved (backup created)');
    $('text-modal').classList.add('hidden');
    await loadFiles();
  } catch (err) { toast(err.message, 'error'); }
};

// Preview modal controls
$('preview-prev').onclick = () => openPreviewAt(previewIndex - 1);
$('preview-next').onclick = () => openPreviewAt(previewIndex + 1);
$('preview-close').onclick = closePreviewModal;
$('preview-modal').onclick = (e) => { if (e.target === $('preview-modal')) closePreviewModal(); };
window.addEventListener('keydown', (e) => {
  if (e.key === 'Escape') {
    closePreviewModal();
    $('md-modal').classList.add('hidden');
    $('text-modal').classList.add('hidden');
    $('ws-modal').classList.add('hidden');
    $('mail-modal').classList.add('hidden');
  } else if (previewIndex >= 0) {
    if (e.key === 'ArrowLeft' && previewIndex > 0) openPreviewAt(previewIndex - 1);
    else if (e.key === 'ArrowRight' && previewIndex < allFiles.length - 1) openPreviewAt(previewIndex + 1);
  }
});

boot();
</script>
</body>
</html>
"##;
