use std::fs::File;
use std::path::Path;

use serde::Serialize;
use zip::ZipArchive;

use crate::db::FileRecord;

#[derive(Debug, Clone, Serialize)]
pub struct ZipEntryInfo {
    pub path: String,
    pub size: u64,
    pub compressed_size: u64,
    pub is_dir: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ZipManifest {
    pub ok: bool,
    pub count: usize,
    pub truncated: bool,
    pub total_uncompressed: u64,
    pub total_compressed: u64,
    pub entries: Vec<ZipEntryInfo>,
}

pub fn build_archive_manifest(path: &Path, ext: &str) -> Result<ZipManifest, String> {
    if ext.eq_ignore_ascii_case("7z") {
        return build_7z_manifest(path);
    }
    build_zip_manifest(path)
}

pub fn build_7z_manifest(path: &Path) -> Result<ZipManifest, String> {
    let mut file = File::open(path).map_err(|e| format!("Failed to open .7z archive: {e}"))?;
    let len = file
        .metadata()
        .map_err(|e| format!("Failed to read .7z metadata: {e}"))?
        .len();
    let archive = sevenz_rust::Archive::read(&mut file, len, &[])
        .map_err(|e| format!("Invalid .7z archive: {e}"))?;

    let total_entries = archive.files.len();
    let max_entries = 2000usize;
    let truncated = total_entries > max_entries;
    let limit = total_entries.min(max_entries);

    let mut entries = Vec::with_capacity(limit);
    let mut total_uncompressed = 0u64;

    for f in archive.files.iter().take(limit) {
        let size = f.size();
        total_uncompressed = total_uncompressed.saturating_add(size);
        entries.push(ZipEntryInfo {
            path: f.name().to_string(),
            size,
            compressed_size: 0,
            is_dir: f.is_directory(),
        });
    }

    Ok(ZipManifest {
        ok: true,
        count: total_entries,
        truncated,
        total_uncompressed,
        total_compressed: len,
        entries,
    })
}

pub fn build_zip_manifest(path: &Path) -> Result<ZipManifest, String> {
    let file = File::open(path).map_err(|e| format!("Failed to open archive: {e}"))?;
    let mut archive = ZipArchive::new(file).map_err(|e| format!("Invalid ZIP archive: {e}"))?;

    let total_entries = archive.len();
    let max_entries = 2000usize;
    let truncated = total_entries > max_entries;
    let limit = total_entries.min(max_entries);

    let mut entries = Vec::with_capacity(limit);
    let mut total_uncompressed = 0u64;
    let mut total_compressed = 0u64;

    for i in 0..limit {
        let entry = archive
            .by_index(i)
            .map_err(|e| format!("Failed to read ZIP entry: {e}"))?;
        let size = entry.size();
        let compressed_size = entry.compressed_size();
        total_uncompressed = total_uncompressed.saturating_add(size);
        total_compressed = total_compressed.saturating_add(compressed_size);
        entries.push(ZipEntryInfo {
            path: entry.name().to_string(),
            size,
            compressed_size,
            is_dir: entry.is_dir(),
        });
    }

    Ok(ZipManifest {
        ok: true,
        count: total_entries,
        truncated,
        total_uncompressed,
        total_compressed,
        entries,
    })
}

pub fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn format_size(bytes: i64) -> String {
    let b = bytes.max(0) as f64;
    if b >= 1024.0 * 1024.0 * 1024.0 {
        format!("{:.2} GiB", b / (1024.0 * 1024.0 * 1024.0))
    } else if b >= 1024.0 * 1024.0 {
        format!("{:.2} MiB", b / (1024.0 * 1024.0))
    } else if b >= 1024.0 {
        format!("{:.1} KiB", b / 1024.0)
    } else {
        format!("{} B", bytes.max(0))
    }
}

pub fn is_code_or_text_ext(ext: &str) -> bool {
    matches!(
        ext,
        "txt"
            | "log"
            | "ini"
            | "cfg"
            | "conf"
            | "json"
            | "csv"
            | "xml"
            | "yaml"
            | "yml"
            | "toml"
            | "rs"
            | "ts"
            | "tsx"
            | "js"
            | "jsx"
            | "py"
            | "php"
            | "c"
            | "cpp"
            | "h"
            | "hpp"
            | "cs"
            | "go"
            | "java"
            | "kt"
            | "sh"
            | "bash"
            | "ps1"
            | "bat"
            | "css"
            | "html"
            | "htm"
            | "sql"
    )
}

pub fn render_preview_page(
    file: &FileRecord,
    embed: bool,
    chromeless: bool,
    can_edit: bool,
    allow_inline_html: bool,
) -> String {
    let ext = file.extension.as_str();
    match ext {
        "swf" => render_swf_page(file, embed, chromeless),
        "md" => render_markdown_page(file, embed, can_edit),
        "glb" | "gltf" | "obj" | "stl" | "ply" => render_model_page(file, embed),
        "zip" | "7z" => render_zip_page(file, embed),
        "pdf" => render_pdf_page(file, embed),
        _ if is_code_or_text_ext(ext) => render_code_page(file, embed, can_edit, allow_inline_html),
        _ => render_media_or_fallback_page(file, embed),
    }
}

const SHARED_CSS: &str = r#"
:root { color-scheme: dark; --bg:#181613; --panel:#23201b; --panel-alt:#312a22; --border:rgba(198,173,136,0.18); --text:#f4ede1; --muted:#c8baa3; --accent:#8fbe73; --accent-ink:#102010; }
* { box-sizing:border-box; }
html, body { height:100%; margin:0; }
body { display:flex; flex-direction:column; background:var(--bg); color:var(--text); font:14px/1.5 system-ui,-apple-system,sans-serif; }
header { display:flex; align-items:center; justify-content:space-between; gap:12px; padding:10px 18px; border-bottom:1px solid var(--border); background:var(--panel); flex-wrap:wrap; flex-shrink:0; }
.subbar { display:flex; align-items:center; justify-content:flex-end; gap:8px; padding:8px 14px; border-bottom:1px solid var(--border); background:var(--panel); flex-wrap:wrap; flex-shrink:0; }
h1 { margin:0; font-size:15px; overflow-wrap:anywhere; }
.meta { color:var(--muted); font-size:12px; }
.actions { display:flex; align-items:center; gap:8px; flex-wrap:wrap; }
.btn { padding:5px 10px; border-radius:7px; text-decoration:none; font:inherit; font-size:12.5px; font-weight:600; background:var(--panel-alt); color:var(--text); border:1px solid var(--border); cursor:pointer; }
.btn.primary { background:var(--accent); color:var(--accent-ink); border-color:var(--accent); }
.btn.active { border-color:var(--accent); color:var(--accent); }
main { flex:1; min-height:0; display:flex; flex-direction:column; }
.powered-footer { display:flex; align-items:center; justify-content:center; gap:8px; padding:6px 14px; border-top:1px solid var(--border); background:var(--panel); color:var(--muted); font-size:11.5px; flex-shrink:0; flex-wrap:wrap; }
.powered-footer a { color:var(--muted); text-decoration:none; }
.powered-footer a:hover { color:var(--accent); text-decoration:underline; }
"#;

fn powered_footer_html(embed: bool) -> &'static str {
    if embed {
        ""
    } else {
        r#"<footer class="powered-footer"><span>Powered by <a href="https://github.com/ArmstrongThomas/7db" target="_blank" rel="noopener">7DataBin</a></span><span>·</span><a href="https://7db.pw/tommy/" target="_blank" rel="noopener">Built by Tommy</a></footer>"#
    }
}

fn header_html(file: &FileRecord, extra_controls: &str, embed: bool) -> String {
    if embed {
        if extra_controls.trim().is_empty() {
            return String::new();
        }
        return format!(r#"<div class="subbar">{extra_controls}</div>"#);
    }
    let title = html_escape(&file.original_name);
    let raw_url = format!("/{}.{}?raw=1", file.slug, file.extension);
    let dl_url = format!("/{}.{}?download=1", file.slug, file.extension);
    let size = format_size(file.size_bytes);
    format!(
        r#"<header>
  <div>
    <h1>{title}</h1>
    <div class="meta">{size} · {} views · {}</div>
  </div>
  <div class="actions">
    {extra_controls}
    <a class="btn" href="{raw_url}">Raw File</a>
    <a class="btn primary" href="{dl_url}">Download</a>
  </div>
</header>"#,
        file.view_count + 1,
        html_escape(&file.created_at)
    )
}

fn render_swf_page(file: &FileRecord, embed: bool, chromeless: bool) -> String {
    let title = html_escape(&file.original_name);
    let raw_url = format!("/{}.{}?raw=1", file.slug, file.extension);
    if chromeless {
        return format!(
            r#"<!doctype html>
<html lang="en"><head>
<meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>{title}</title>
<style>html,body{{margin:0;padding:0;width:100%;height:100%;background:#000;overflow:hidden;}}ruffle-player{{width:100%;height:100%;display:block;}}</style>
<script src="https://unpkg.com/@ruffle-rs/ruffle"></script>
</head><body>
<script>
window.addEventListener('DOMContentLoaded', () => {{
  const ruffle = window.RufflePlayer && window.RufflePlayer.newest();
  if (!ruffle) return;
  const player = ruffle.createPlayer();
  document.body.appendChild(player);
  player.load({{ url: '{raw_url}' }});
}});
</script>
</body></html>"#
        );
    }
    let controls = r#"<button class="btn active" id="mode-fit" type="button">Fit</button>
    <button class="btn" id="mode-orig" type="button">Original</button>
    <button class="btn" id="mode-fill" type="button">Fill</button>
    <button class="btn" id="btn-fs" type="button">Fullscreen</button>"#;
    let hdr = header_html(file, controls, embed);
    let ftr = powered_footer_html(embed);

    format!(
        r#"<!doctype html>
<html lang="en"><head>
<meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>{title} · Flash Player</title>
<style>{SHARED_CSS}
#stage {{ flex:1; min-height:0; display:flex; align-items:center; justify-content:center; padding:12px; background:#0d0c0a; overflow:hidden; }}
#player-box {{ width:100%; height:100%; max-width:960px; max-height:100%; display:flex; align-items:center; justify-content:center; }}
#player-box.orig {{ width:auto; height:auto; }}
#player-box.fill {{ max-width:none; width:100%; height:100%; }}
ruffle-player {{ width:100%; height:100%; border-radius:6px; overflow:hidden; }}
</style>
<script src="https://unpkg.com/@ruffle-rs/ruffle"></script>
</head><body>
{hdr}
<main id="stage"><div id="player-box"></div></main>
{ftr}
<script>
window.addEventListener('DOMContentLoaded', () => {{
  const box = document.getElementById('player-box');
  const ruffle = window.RufflePlayer && window.RufflePlayer.newest();
  if (!ruffle) {{ box.innerHTML = '<p class="meta">Could not load Ruffle player.</p>'; return; }}
  const player = ruffle.createPlayer();
  box.appendChild(player);
  player.load({{ url: '{raw_url}' }});
  const setMode = (mode, syncUrl = true) => {{
    const norm = mode === 'orig' ? 'original' : (mode === 'fill' || mode === 'original' ? mode : 'fit');
    box.className = norm === 'original' ? 'orig' : (norm === 'fill' ? 'fill' : '');
    const btnId = norm === 'original' ? 'mode-orig' : (norm === 'fill' ? 'mode-fill' : 'mode-fit');
    ['mode-fit','mode-orig','mode-fill'].forEach(id => document.getElementById(id).classList.toggle('active', id === btnId));
    if (syncUrl && window.history && window.history.replaceState) {{
      const u = new URL(window.location.href);
      if (norm === 'fit') u.searchParams.delete('view');
      else u.searchParams.set('view', norm);
      window.history.replaceState(null, '', u.toString());
    }}
  }};
  const initialView = (new URLSearchParams(window.location.search).get('view') || 'fit').toLowerCase();
  setMode(initialView, false);
  document.getElementById('mode-fit').onclick = () => setMode('fit');
  document.getElementById('mode-orig').onclick = () => setMode('original');
  document.getElementById('mode-fill').onclick = () => setMode('fill');
  document.getElementById('btn-fs').onclick = () => player.requestFullscreen && player.requestFullscreen();
}});
</script>
</body></html>"#
    )
}

fn render_markdown_page(file: &FileRecord, embed: bool, can_edit: bool) -> String {
    let title = html_escape(&file.original_name);
    let raw_url = format!("/{}.{}?raw=1", file.slug, file.extension);
    let toc_active = if embed { "" } else { " active" };
    let edit_btn = if can_edit {
        format!(
            r#"<a class="btn primary" href="/#markdown?edit={}" target="_top">Edit</a>"#,
            file.id
        )
    } else {
        String::new()
    };
    let controls = format!(
        r#"{edit_btn}
    <button class="btn{toc_active}" id="btn-toc" type="button" title="Toggle Table of Contents">TOC</button>
    <button class="btn active" id="btn-formatted" type="button">Preview</button>
    <button class="btn" id="btn-raw" type="button">Source</button>
    <button class="btn" id="btn-font-dec" type="button" title="Smaller text">A-</button>
    <button class="btn" id="btn-font-inc" type="button" title="Larger text">A+</button>
    <button class="btn" id="btn-copy" type="button">Copy</button>"#
    );
    let hdr = header_html(file, &controls, embed);
    let ftr = powered_footer_html(embed);
    let toc_hidden = if embed { " hidden" } else { "" };

    format!(
        r#"<!doctype html>
<html lang="en"><head>
<meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>{title} · Markdown</title>
<style>{SHARED_CSS}
main {{ flex-direction:row; align-items:stretch; overflow:hidden; }}
#toc-panel {{ width:260px; flex-shrink:0; border-right:1px solid var(--border); background:var(--panel); padding:14px 12px; overflow-y:auto; display:flex; flex-direction:column; gap:8px; }}
#toc-panel.hidden {{ display:none !important; }}
.toc-title {{ font-size:11.5px; font-weight:700; text-transform:uppercase; letter-spacing:.06em; color:var(--muted); padding:0 6px; }}
#toc-list {{ list-style:none; margin:0; padding:0; display:flex; flex-direction:column; gap:2px; }}
.toc-link {{ display:block; padding:4px 8px; border-radius:6px; color:var(--muted); text-decoration:none; font-size:12.5px; line-height:1.35; overflow:hidden; text-overflow:ellipsis; white-space:nowrap; }}
.toc-link:hover {{ background:var(--panel-alt); color:var(--text); }}
.toc-link.active {{ background:var(--panel-alt); color:var(--accent); font-weight:600; }}
.toc-l2 {{ padding-left:16px; }}
.toc-l3 {{ padding-left:26px; font-size:12px; }}
.toc-l4, .toc-l5, .toc-l6 {{ padding-left:36px; font-size:11.5px; }}
#doc-scroll {{ flex:1; min-width:0; overflow-y:auto; padding:20px 18px; display:flex; justify-content:center; align-items:flex-start; scroll-behavior:smooth; }}
.doc {{ width:min(860px, 100%); background:var(--panel); border:1px solid var(--border); border-radius:10px; padding:24px 28px; font-size:15px; line-height:1.7; }}
.doc h1,.doc h2,.doc h3,.doc h4,.doc h5,.doc h6 {{ position:relative; scroll-margin-top:18px; }}
.doc h1,.doc h2,.doc h3 {{ margin-top:1.35em; border-bottom:1px solid var(--border); padding-bottom:.25em; }}
.heading-anchor {{ opacity:0; margin-left:8px; color:var(--muted); text-decoration:none; font-weight:400; font-size:.82em; transition:opacity .12s ease; }}
.doc h1:hover .heading-anchor,.doc h2:hover .heading-anchor,.doc h3:hover .heading-anchor,.doc h4:hover .heading-anchor,.doc h5:hover .heading-anchor,.doc h6:hover .heading-anchor,.heading-anchor:focus {{ opacity:1; color:var(--accent); }}
.doc pre {{ background:#110f0d; padding:14px; border-radius:8px; overflow-x:auto; border:1px solid var(--border); }}
.doc code {{ background:#110f0d; padding:2px 5px; border-radius:4px; font-family:ui-monospace,SFMono-Regular,Consolas,monospace; font-size:.9em; }}
.doc pre code {{ background:none; padding:0; }}
.doc blockquote {{ margin:1em 0; padding:4px 14px; border-left:3px solid var(--accent); color:var(--muted); }}
.doc a {{ color:var(--accent); }}
.doc img {{ max-width:100%; border-radius:6px; }}
.doc table {{ width:100%; border-collapse:collapse; margin:1em 0; }}
.doc th,.doc td {{ border:1px solid var(--border); padding:8px; }}
#raw-view {{ white-space:pre-wrap; word-break:break-word; font-family:ui-monospace,SFMono-Regular,Consolas,monospace; margin:0; }}
.hidden {{ display:none !important; }}
@media (max-width: 820px) {{
  #toc-panel {{ position:fixed; inset:56px auto 0 0; z-index:40; box-shadow:0 16px 40px rgba(0,0,0,.55); }}
}}
</style>
<script src="https://cdn.jsdelivr.net/npm/marked/marked.min.js"></script>
<script src="https://cdn.jsdelivr.net/npm/dompurify/dist/purify.min.js"></script>
</head><body>
{hdr}
<main>
  <aside id="toc-panel" class="{toc_hidden}">
    <div class="toc-title">Table of Contents</div>
    <ul id="toc-list"></ul>
  </aside>
  <div id="doc-scroll">
    <article class="doc">
      <div id="md-view">Loading Markdown…</div>
      <pre id="raw-view" class="hidden"></pre>
    </article>
  </div>
</main>
{ftr}
<script>
let rawText = '';
let fontSize = 15;
let headings = [];
const mdView = document.getElementById('md-view');
const rawView = document.getElementById('raw-view');
const doc = document.querySelector('.doc');
const docScroll = document.getElementById('doc-scroll');
const tocPanel = document.getElementById('toc-panel');
const tocList = document.getElementById('toc-list');
const btnToc = document.getElementById('btn-toc');

function slugify(str) {{
  return (str || '')
    .toLowerCase()
    .trim()
    .replace(/[^\w\s-]/g, '')
    .replace(/[\s_-]+/g, '-')
    .replace(/^-+|-+$/g, '') || 'section';
}}

function scrollToHash() {{
  const rawHash = window.location.hash.replace(/^#/, '');
  if (!rawHash) return;
  const decoded = decodeURIComponent(rawHash);
  const target = document.getElementById(decoded) || document.getElementById(slugify(decoded));
  if (target) {{
    target.scrollIntoView({{ behavior: 'smooth', block: 'start' }});
  }}
}}

function buildTocAndAnchors() {{
  const seen = new Map();
  headings = Array.from(mdView.querySelectorAll('h1,h2,h3,h4,h5,h6'));
  tocList.innerHTML = '';
  if (!headings.length) {{
    tocPanel.classList.add('hidden');
    btnToc.classList.remove('active');
    return;
  }}
  for (const h of headings) {{
    const base = slugify(h.textContent);
    const count = (seen.get(base) || 0) + 1;
    seen.set(base, count);
    const id = count === 1 ? base : `${{base}}-${{count}}`;
    h.id = id;

    const anchor = document.createElement('a');
    anchor.className = 'heading-anchor';
    anchor.href = '#' + id;
    anchor.title = 'Copy link to section';
    anchor.textContent = '#';
    anchor.onclick = (e) => {{
      e.preventDefault();
      window.history.replaceState(null, '', '#' + id);
      h.scrollIntoView({{ behavior: 'smooth', block: 'start' }});
      if (navigator.clipboard) {{
        navigator.clipboard.writeText(window.location.href).then(() => {{
          anchor.textContent = '✓';
          setTimeout(() => {{ anchor.textContent = '#'; }}, 1200);
        }}).catch(() => {{}});
      }}
    }};
    h.appendChild(anchor);

    const lvl = Number(h.tagName.slice(1));
    const li = document.createElement('li');
    const a = document.createElement('a');
    a.className = `toc-link toc-l${{lvl}}`;
    a.href = '#' + id;
    a.dataset.target = id;
    a.textContent = h.textContent.replace(/#$/, '').trim();
    a.onclick = (e) => {{
      e.preventDefault();
      window.history.replaceState(null, '', '#' + id);
      h.scrollIntoView({{ behavior: 'smooth', block: 'start' }});
      updateActiveToc(id);
    }};
    li.appendChild(a);
    tocList.appendChild(li);
  }}
  updateActiveToc(headings[0].id);
}}

function updateActiveToc(activeId) {{
  tocList.querySelectorAll('.toc-link').forEach((a) => {{
    a.classList.toggle('active', a.dataset.target === activeId);
  }});
}}

docScroll.addEventListener('scroll', () => {{
  if (!headings.length) return;
  const top = docScroll.getBoundingClientRect().top + 48;
  let current = headings[0].id;
  for (const h of headings) {{
    if (h.getBoundingClientRect().top <= top) current = h.id;
    else break;
  }}
  updateActiveToc(current);
}}, {{ passive: true }});

fetch('{raw_url}').then(r => r.text()).then(text => {{
  rawText = text;
  rawView.textContent = text;
  if (window.marked && window.DOMPurify) {{
    mdView.innerHTML = DOMPurify.sanitize(marked.parse(text));
    buildTocAndAnchors();
  }} else {{
    mdView.textContent = text;
  }}
  if ((new URLSearchParams(window.location.search).get('view') || '').toLowerCase() === 'raw') {{
    document.getElementById('btn-raw').click();
  }} else {{
    scrollToHash();
  }}
}});

window.addEventListener('hashchange', scrollToHash);

btnToc.onclick = () => {{
  const hidden = tocPanel.classList.toggle('hidden');
  btnToc.classList.toggle('active', !hidden);
}};
document.getElementById('btn-formatted').onclick = () => {{
  mdView.classList.remove('hidden'); rawView.classList.add('hidden');
  document.getElementById('btn-formatted').classList.add('active');
  document.getElementById('btn-raw').classList.remove('active');
}};
document.getElementById('btn-raw').onclick = () => {{
  mdView.classList.add('hidden'); rawView.classList.remove('hidden');
  document.getElementById('btn-raw').classList.add('active');
  document.getElementById('btn-formatted').classList.remove('active');
}};
document.getElementById('btn-font-dec').onclick = () => {{ fontSize = Math.max(12, fontSize - 1); doc.style.fontSize = fontSize + 'px'; }};
document.getElementById('btn-font-inc').onclick = () => {{ fontSize = Math.min(24, fontSize + 1); doc.style.fontSize = fontSize + 'px'; }};
document.getElementById('btn-copy').onclick = () => {{
  navigator.clipboard.writeText(rawText);
  const b = document.getElementById('btn-copy');
  b.textContent = 'Copied!';
  setTimeout(() => {{ b.textContent = 'Copy'; }}, 1200);
}};
</script>
</body></html>"#
    )
}

fn render_model_page(file: &FileRecord, embed: bool) -> String {
    let title = html_escape(&file.original_name);
    let raw_url = format!("/{}.{}?raw=1", file.slug, file.extension);
    let ext = html_escape(&file.extension);
    let controls = r#"<button class="btn" id="model-reset" type="button">Reset View</button>"#;
    let hdr = header_html(file, controls, embed);

    format!(
        r#"<!doctype html>
<html lang="en"><head>
<meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>{title} · 3D Viewer</title>
<style>{SHARED_CSS}
#model-stage {{ flex:1; position:relative; min-height:0; background:#181613; overflow:hidden; }}
#model-status {{ position:absolute; inset:0; display:grid; place-items:center; color:var(--muted); pointer-events:none; }}
footer {{ padding:7px 16px; border-top:1px solid var(--border); background:var(--panel); color:var(--muted); font-size:12px; flex-shrink:0; }}
</style>
<script type="importmap">{{"imports":{{"three":"https://cdn.jsdelivr.net/npm/three@0.170.0/build/three.module.js","three/addons/":"https://cdn.jsdelivr.net/npm/three@0.170.0/examples/jsm/"}}}}</script>
</head><body>
{hdr}
<main id="model-stage"><div id="model-status">Loading 3D model…</div></main>
<footer>Drag to rotate · Scroll or pinch to zoom · Right-drag to pan</footer>
<script type="module">
import * as THREE from 'three';
import {{ OrbitControls }} from 'three/addons/controls/OrbitControls.js';
import {{ GLTFLoader }} from 'three/addons/loaders/GLTFLoader.js';
import {{ OBJLoader }} from 'three/addons/loaders/OBJLoader.js';
import {{ STLLoader }} from 'three/addons/loaders/STLLoader.js';
import {{ PLYLoader }} from 'three/addons/loaders/PLYLoader.js';

const stage = document.getElementById('model-stage');
const status = document.getElementById('model-status');
const scene = new THREE.Scene();
scene.background = new THREE.Color(0x181613);

const camera = new THREE.PerspectiveCamera(45, stage.clientWidth / Math.max(1, stage.clientHeight), 0.01, 2000);
const renderer = new THREE.WebGLRenderer({{ antialias: true }});
renderer.setPixelRatio(window.devicePixelRatio);
renderer.setSize(stage.clientWidth, stage.clientHeight);
stage.appendChild(renderer.domElement);

const controls = new OrbitControls(camera, renderer.domElement);
controls.enableDamping = true;

scene.add(new THREE.AmbientLight(0xffffff, 0.85));
const dir1 = new THREE.DirectionalLight(0xffffff, 1.2);
dir1.position.set(5, 10, 7);
scene.add(dir1);
const dir2 = new THREE.DirectionalLight(0x8fbe73, 0.45);
dir2.position.set(-5, -4, -6);
scene.add(dir2);

let initialPos = new THREE.Vector3(0, 1.5, 4);
function frameObject(obj) {{
  const box = new THREE.Box3().setFromObject(obj);
  const size = box.getSize(new THREE.Vector3());
  const center = box.getCenter(new THREE.Vector3());
  obj.position.sub(center);
  const maxDim = Math.max(size.x, size.y, size.z, 0.001);
  const dist = maxDim * 1.8;
  initialPos.set(dist * 0.7, dist * 0.5, dist);
  camera.position.copy(initialPos);
  camera.near = maxDim / 100;
  camera.far = maxDim * 100;
  camera.updateProjectionMatrix();
  controls.target.set(0, 0, 0);
  controls.update();
}}

const source = '{raw_url}';
const fmt = '{ext}';
const defaultMat = new THREE.MeshStandardMaterial({{ color: 0xc9d6cb, roughness: 0.5, metalness: 0.1 }});

try {{
  let obj;
  if (fmt === 'glb' || fmt === 'gltf') {{
    const gltf = await new GLTFLoader().loadAsync(source);
    obj = gltf.scene;
  }} else if (fmt === 'obj') {{
    obj = await new OBJLoader().loadAsync(source);
  }} else if (fmt === 'stl') {{
    const geo = await new STLLoader().loadAsync(source);
    geo.computeVertexNormals();
    obj = new THREE.Mesh(geo, defaultMat);
  }} else if (fmt === 'ply') {{
    const geo = await new PLYLoader().loadAsync(source);
    geo.computeVertexNormals();
    obj = new THREE.Mesh(geo, defaultMat);
  }}
  if (obj) {{
    scene.add(obj);
    frameObject(obj);
    status.remove();
  }}
}} catch (err) {{
  status.textContent = 'Failed to load model: ' + err;
}}

document.getElementById('model-reset').onclick = () => {{
  camera.position.copy(initialPos);
  controls.target.set(0, 0, 0);
  controls.update();
}};

window.addEventListener('resize', () => {{
  camera.aspect = stage.clientWidth / Math.max(1, stage.clientHeight);
  camera.updateProjectionMatrix();
  renderer.setSize(stage.clientWidth, stage.clientHeight);
}});

(function animate() {{
  requestAnimationFrame(animate);
  controls.update();
  renderer.render(scene, camera);
}})();
</script>
</body></html>"#
    )
}

fn render_zip_page(file: &FileRecord, embed: bool) -> String {
    let title = html_escape(&file.original_name);
    let manifest_url = format!("/{}.{}?manifest=1", file.slug, file.extension);
    let hdr = header_html(file, "", embed);

    format!(
        r#"<!doctype html>
<html lang="en"><head>
<meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>{title} · Archive Browser</title>
<style>{SHARED_CSS}
main {{ align-items:center; padding:18px 16px; overflow:auto; }}
.box {{ width:min(920px, 100%); background:var(--panel); border:1px solid var(--border); border-radius:10px; padding:16px; display:flex; flex-direction:column; gap:12px; }}
.top {{ display:flex; align-items:center; justify-content:space-between; gap:10px; flex-wrap:wrap; }}
input {{ background:var(--bg); color:var(--text); border:1px solid var(--border); border-radius:7px; padding:7px 10px; font:inherit; width:240px; }}
table {{ width:100%; border-collapse:collapse; font-size:13px; }}
th, td {{ text-align:left; padding:7px 10px; border-bottom:1px solid var(--border); }}
th {{ color:var(--muted); }}
td.num {{ text-align:right; color:var(--muted); white-space:nowrap; }}
td.path {{ font-family:ui-monospace,SFMono-Regular,Consolas,monospace; word-break:break-all; }}
</style>
</head><body>
{hdr}
<main>
  <div class="box">
    <div class="top">
      <div id="zip-summary" class="meta">Reading archive contents…</div>
      <input id="zip-filter" type="text" placeholder="Filter archive paths…" />
    </div>
    <div style="overflow-x:auto;">
      <table>
        <thead><tr><th>Path</th><th class="num">Size</th><th class="num">Compressed</th></tr></thead>
        <tbody id="zip-rows"></tbody>
      </table>
    </div>
  </div>
</main>
<script>
const fmt = (n) => n >= 1048576 ? (n/1048576).toFixed(2)+' MiB' : n >= 1024 ? (n/1024).toFixed(1)+' KiB' : n+' B';
let entries = [];
function render() {{
  const q = document.getElementById('zip-filter').value.trim().toLowerCase();
  const tbody = document.getElementById('zip-rows');
  tbody.innerHTML = '';
  for (const e of entries) {{
    if (q && !e.path.toLowerCase().includes(q)) continue;
    const tr = document.createElement('tr');
    tr.innerHTML = `<td class="path">${{e.is_dir ? '📁 ' : '📄 '}}${{e.path.replace(/</g,'&lt;')}}</td><td class="num">${{e.is_dir ? '—' : fmt(e.size)}}</td><td class="num">${{e.is_dir || !e.compressed_size ? '—' : fmt(e.compressed_size)}}</td>`;
    tbody.appendChild(tr);
  }}
}}
document.getElementById('zip-filter').oninput = render;
fetch('{manifest_url}').then(r => r.json()).then(data => {{
  if (!data.ok) {{ document.getElementById('zip-summary').textContent = data.error || 'Could not read archive.'; return; }}
  entries = data.entries || [];
  document.getElementById('zip-summary').textContent = `${{data.count}} entries · ${{fmt(data.total_uncompressed)}} uncompressed (${{fmt(data.total_compressed)}} archive)${{data.truncated ? ' · showing first 2,000' : ''}}`;
  render();
}}).catch(err => {{ document.getElementById('zip-summary').textContent = 'Error: ' + err; }});
</script>
</body></html>"#
    )
}

fn render_pdf_page(file: &FileRecord, embed: bool) -> String {
    let title = html_escape(&file.original_name);
    let raw_url = format!("/{}.{}?raw=1", file.slug, file.extension);
    let hdr = header_html(file, "", embed);
    format!(
        r#"<!doctype html>
<html lang="en"><head>
<meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>{title} · PDF</title>
<style>{SHARED_CSS}
iframe {{ flex:1; width:100%; height:100%; border:0; background:#1c1915; }}
</style>
</head><body>
{hdr}
<main><iframe src="{raw_url}" title="{title}"></iframe></main>
</body></html>"#
    )
}

fn render_code_page(
    file: &FileRecord,
    embed: bool,
    can_edit: bool,
    allow_inline_html: bool,
) -> String {
    let title = html_escape(&file.original_name);
    let raw_url = format!("/{}.{}?raw=1", file.slug, file.extension);
    let is_html = matches!(file.extension.as_str(), "html" | "htm");
    let edit_btn = if can_edit {
        format!(
            r#"<a class="btn primary" href="/#files?edit={}" target="_top">Edit</a>"#,
            file.id
        )
    } else {
        String::new()
    };
    let html_btns = if is_html {
        let render_label = if allow_inline_html {
            "Rendered"
        } else {
            "Sandboxed Preview"
        };
        format!(
            r#"<button class="btn active" id="btn-html-render" type="button">{render_label}</button>
    <button class="btn" id="btn-html-source" type="button">Source</button>"#
        )
    } else {
        String::new()
    };
    let controls = format!(
        r#"{edit_btn}
    {html_btns}
    <button class="btn" id="btn-wrap" type="button">Wrap</button>
    <button class="btn" id="btn-copy" type="button">Copy</button>"#
    );
    let hdr = header_html(file, &controls, embed);
    let ftr = powered_footer_html(embed);
    let sandbox_attr = if allow_inline_html {
        ""
    } else {
        r#" sandbox="allow-scripts""#
    };
    let render_pane = if is_html {
        format!(
            r#"<iframe id="html-frame" src="{raw_url}"{sandbox_attr} title="{title}"></iframe>"#
        )
    } else {
        String::new()
    };
    let code_hidden = if is_html { " hidden" } else { "" };

    format!(
        r#"<!doctype html>
<html lang="en"><head>
<meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>{title}</title>
<style>{SHARED_CSS}
main {{ padding:0; align-items:stretch; overflow:hidden; position:relative; }}
#html-frame {{ flex:1; width:100%; height:100%; border:0; background:#ffffff; }}
#code-wrap {{ flex:1; padding:14px; display:flex; justify-content:center; align-items:flex-start; overflow:auto; }}
.code-box {{ width:min(1040px, 100%); background:var(--panel); border:1px solid var(--border); border-radius:10px; overflow:auto; }}
pre {{ margin:0; padding:16px 20px; font:13px/1.6 ui-monospace,SFMono-Regular,Consolas,monospace; white-space:pre; }}
pre.wrap {{ white-space:pre-wrap; word-break:break-word; }}
.hidden {{ display:none !important; }}
</style>
</head><body>
{hdr}
<main>
  {render_pane}
  <div id="code-wrap" class="{code_hidden}"><div class="code-box"><pre id="code">Loading…</pre></div></div>
</main>
{ftr}
<script>
const pre = document.getElementById('code');
const codeWrap = document.getElementById('code-wrap');
const htmlFrame = document.getElementById('html-frame');
let text = '';
fetch('{raw_url}').then(r => r.text()).then(t => {{ text = t; pre.textContent = t; }});
document.getElementById('btn-wrap').onclick = (e) => {{
  const wrapped = pre.classList.toggle('wrap');
  e.target.classList.toggle('active', wrapped);
}};
document.getElementById('btn-copy').onclick = () => {{
  navigator.clipboard.writeText(text);
  const b = document.getElementById('btn-copy');
  b.textContent = 'Copied!';
  setTimeout(() => {{ b.textContent = 'Copy'; }}, 1200);
}};
const btnRender = document.getElementById('btn-html-render');
const btnSource = document.getElementById('btn-html-source');
if (btnRender && btnSource && htmlFrame) {{
  const showSource = () => {{
    htmlFrame.classList.add('hidden');
    codeWrap.classList.remove('hidden');
    btnSource.classList.add('active');
    btnRender.classList.remove('active');
  }};
  const showRender = () => {{
    htmlFrame.classList.remove('hidden');
    codeWrap.classList.add('hidden');
    btnRender.classList.add('active');
    btnSource.classList.remove('active');
  }};
  btnRender.onclick = showRender;
  btnSource.onclick = showSource;
  if ((new URLSearchParams(window.location.search).get('view') || '').toLowerCase() === 'source') {{
    showSource();
  }}
}}
</script>
</body></html>"#
    )
}

fn render_media_or_fallback_page(file: &FileRecord, embed: bool) -> String {
    let title = html_escape(&file.original_name);
    let raw_url = format!("/{}.{}?raw=1", file.slug, file.extension);
    let dl_url = format!("/{}.{}?download=1", file.slug, file.extension);
    let hdr = header_html(file, "", embed);
    let ftr = powered_footer_html(embed);

    let media = if file.mime_type.starts_with("image/") && file.extension != "svg" {
        format!(
            r#"<img id="img-preview" src="{raw_url}" alt="{title}" title="Click to toggle 100% zoom" />"#
        )
    } else if file.mime_type.starts_with("video/") {
        format!(r#"<video src="{raw_url}" controls playsinline preload="metadata"></video>"#)
    } else if file.mime_type.starts_with("audio/") {
        format!(r#"<audio src="{raw_url}" controls preload="metadata" style="width:min(540px,90vw);"></audio>"#)
    } else {
        format!(
            r#"<div class="doc-card"><p>Preview not embedded for <code>.{}</code> files.</p><a class="btn primary" href="{dl_url}">Download {title}</a></div>"#,
            html_escape(&file.extension)
        )
    };

    format!(
        r#"<!doctype html>
<html lang="en"><head>
<meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>{title}</title>
<style>{SHARED_CSS}
main {{ align-items:center; justify-content:center; padding:18px; overflow:hidden; }}
img, video {{ max-width:100%; max-height:100%; object-fit:contain; border-radius:6px; }}
img {{ cursor:zoom-in; }}
img.zoomed {{ max-width:none; max-height:none; cursor:zoom-out; }}
.doc-card {{ padding:28px; border-radius:10px; border:1px solid var(--border); background:var(--panel); text-align:center; }}
</style>
</head><body>
{hdr}
<main>{media}</main>
{ftr}
<script>
const img = document.getElementById('img-preview');
if (img) img.onclick = () => {{
  const z = img.classList.toggle('zoomed');
  document.querySelector('main').style.overflow = z ? 'auto' : 'hidden';
}};
</script>
</body></html>"#
    )
}
