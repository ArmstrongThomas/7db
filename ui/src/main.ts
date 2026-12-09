import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { openUrl } from '@tauri-apps/plugin-opener';
import { ServerPanelController } from './server_panel';

interface HotkeyConfig {
  region: string;
  fullscreen: string;
  active_window: string;
  clipboard: string;
  upload_file: string;
  toggle_uploads: string;
}

interface ClientConfig {
  server_url: string;
  email: string | null;
  api_key: string | null;
  capture_format: 'png' | 'jpeg' | 'webp';
  jpeg_quality: number;
  copy_url_to_clipboard: boolean;
  open_url_in_browser: boolean;
  show_notifications: boolean;
  sound_effect: 'alert' | 'classic' | 'off';
  save_local_copy: boolean;
  save_local_dir: string | null;
  fullscreen_all_monitors: boolean;
  uploads_disabled: boolean;
  launch_on_startup: boolean;
  check_updates_on_startup: boolean;
  remember_me: boolean;
  require_biometrics: boolean;
  proxy_url: string | null;
  hotkeys: HotkeyConfig;
}

interface UpdateCheckResult {
  current_version: string;
  latest_version: string | null;
  update_available: boolean;
  release_name: string | null;
  release_url: string | null;
  download_url: string | null;
  notes: string | null;
  published_at: string | null;
}

interface UploadStartedPayload {
  label: string;
  bytes: number | null;
}

interface UploadResponse {
  url: string;
}

interface HistoryItem {
  id: number;
  date: string;
  url: string;
  original_name: string;
  view_count: number;
  thumb_enabled: boolean;
}

interface MonitorInfo {
  id: number;
  name: string;
  width: number;
  height: number;
  is_primary: boolean;
}

interface WindowInfo {
  id: number;
  title: string;
  app_name: string;
  is_focused: boolean;
}

const el = <T extends HTMLElement>(id: string): T => {
  const node = document.getElementById(id);
  if (!node) throw new Error(`Missing element #${id}`);
  return node as T;
};

interface AndroidBiometricBridge {
  isAvailable(): boolean;
  authenticate(): void;
}

declare global {
  interface Window {
    AndroidBiometric?: AndroidBiometricBridge;
  }
}

let currentConfig: ClientConfig | null = null;
let authMode: 'signin' | 'register' = 'signin';
let lastUploadedUrl = '';
let pendingUpdateUrl = '';
let serverPanel: ServerPanelController;
let biometricUnlocked = false;

const toastEl = el<HTMLDivElement>('toast');
let toastTimer: number | undefined;

function showToast(message: string, kind: 'info' | 'success' | 'error' = 'info'): void {
  toastEl.textContent = message;
  toastEl.className = `toast ${kind}`;
  toastEl.classList.remove('hidden');
  window.clearTimeout(toastTimer);
  toastTimer = window.setTimeout(() => toastEl.classList.add('hidden'), 4500);
}

function setActivity(message: string | null): void {
  const bar = el('activity-bar');
  if (!message) {
    bar.classList.add('hidden');
    return;
  }
  el('activity-text').textContent = message;
  bar.classList.remove('hidden');
}

function setLastUpload(url: string): void {
  lastUploadedUrl = url;
  const link = el<HTMLAnchorElement>('last-upload-url');
  link.textContent = url;
  link.href = url;
  el('last-upload').classList.remove('hidden');
}

function showUpdateBanner(res: UpdateCheckResult): void {
  pendingUpdateUrl = res.release_url || res.download_url || '';
  const ver = res.latest_version ? `v${res.latest_version}` : 'a newer release';
  el('update-banner-text').textContent = `Update available: ${ver} (current: v${res.current_version})`;
  const notesEl = el('update-banner-notes');
  const trimmedNotes = (res.notes || '').trim();
  if (trimmedNotes) {
    notesEl.textContent = trimmedNotes;
    notesEl.classList.remove('hidden');
  } else {
    notesEl.classList.add('hidden');
  }
  el('update-banner').classList.remove('hidden');
}

function switchTab(target: string): void {
  document.querySelectorAll<HTMLButtonElement>('.nav-tab').forEach((b) => {
    b.classList.toggle('active', b.dataset.pane === target);
  });
  document.querySelectorAll('.pane').forEach((p) => {
    p.classList.toggle('hidden', p.id !== `pane-${target}`);
  });
  if (target === 'history') {
    void refreshHistory(false);
  } else if (target === 'markdown') {
    void serverPanel?.loadMarkdownLibrary(false);
  } else if (target === 'websites') {
    void serverPanel?.loadWebsites(false);
  } else if (target === 'mail') {
    void serverPanel?.loadMail(false);
  } else if (target === 'admin') {
    void serverPanel?.loadAdmin(false);
  }
}

function renderAuthState(cfg: ClientConfig): void {
  currentConfig = cfg;
  const signedIn = Boolean(cfg.api_key && cfg.api_key.trim().length > 0);

  el('auth-view').classList.toggle('hidden', signedIn);
  el('main-view').classList.toggle('hidden', !signedIn);
  el('btn-signout').classList.toggle('hidden', !signedIn);
  el('btn-account').classList.toggle('hidden', !signedIn);
  el('btn-toggle-pause').classList.toggle('hidden', !signedIn);
  el('btn-toggle-pause').textContent = cfg.uploads_disabled ? 'Resume' : 'Pause';
  el('paused-banner').classList.toggle('hidden', !signedIn || !cfg.uploads_disabled);

  const pill = el('account-pill');
  if (signedIn) {
    pill.textContent = cfg.email || 'Signed in';
    pill.classList.remove('hidden');
  } else {
    pill.classList.add('hidden');
  }

  el<HTMLInputElement>('auth-server').value = cfg.server_url;
  if (cfg.email) {
    el<HTMLInputElement>('auth-email').value = cfg.email;
  }

  el('kbd-region').textContent = cfg.hotkeys.region || 'Unset';
  el('kbd-fullscreen').textContent = cfg.hotkeys.fullscreen || 'Unset';
  el('kbd-window').textContent = cfg.hotkeys.active_window || 'Unset';
  el('kbd-clipboard').textContent = cfg.hotkeys.clipboard || 'Unset';
  el('kbd-upload-file').textContent = cfg.hotkeys.upload_file || 'Unset';

  el<HTMLInputElement>('set-server').value = cfg.server_url;
  el<HTMLInputElement>('set-proxy').value = cfg.proxy_url || '';
  el<HTMLSelectElement>('set-format').value = cfg.capture_format;
  el<HTMLInputElement>('set-quality').value = String(cfg.jpeg_quality);
  el<HTMLSelectElement>('set-sound').value = cfg.sound_effect || 'alert';
  el<HTMLInputElement>('set-hk-region').value = cfg.hotkeys.region;
  el<HTMLInputElement>('set-hk-fullscreen').value = cfg.hotkeys.fullscreen;
  el<HTMLInputElement>('set-hk-window').value = cfg.hotkeys.active_window;
  el<HTMLInputElement>('set-hk-clipboard').value = cfg.hotkeys.clipboard;
  el<HTMLInputElement>('set-hk-file').value = cfg.hotkeys.upload_file;
  el<HTMLInputElement>('set-hk-toggle').value = cfg.hotkeys.toggle_uploads;
  el<HTMLInputElement>('set-copy').checked = cfg.copy_url_to_clipboard;
  el<HTMLInputElement>('set-open-browser').checked = cfg.open_url_in_browser;
  el<HTMLInputElement>('set-notify').checked = cfg.show_notifications;
  el<HTMLInputElement>('set-fullscreen-all').checked = cfg.fullscreen_all_monitors;
  el<HTMLInputElement>('set-startup').checked = cfg.launch_on_startup;
  el<HTMLInputElement>('set-check-updates').checked = cfg.check_updates_on_startup;
  el<HTMLInputElement>('set-remember-me').checked = cfg.remember_me ?? true;
  el<HTMLInputElement>('set-biometrics').checked = Boolean(cfg.require_biometrics);
  el<HTMLInputElement>('auth-remember').checked = cfg.remember_me ?? true;
  el<HTMLInputElement>('set-save-local').checked = cfg.save_local_copy;
  el<HTMLInputElement>('set-save-dir').value = cfg.save_local_dir || '';

  const hasBio = Boolean(window.AndroidBiometric && window.AndroidBiometric.isAvailable());
  el('set-biometrics-row').classList.toggle('hidden', !hasBio);
  if (signedIn && cfg.require_biometrics && hasBio && !biometricUnlocked) {
    el('biometric-lock').classList.remove('hidden');
    window.AndroidBiometric?.authenticate();
  } else {
    el('biometric-lock').classList.add('hidden');
  }

  if (signedIn) {
    void refreshTargets();
    void serverPanel?.detectCapabilities().then(() => refreshHistory());
  }
}

async function refreshTargets(): Promise<void> {
  try {
    const monitors = await invoke<MonitorInfo[]>('list_monitors_cmd');
    const monSelect = el<HTMLSelectElement>('select-monitor');
    monSelect.innerHTML = '';
    for (const m of monitors) {
      const opt = document.createElement('option');
      opt.value = String(m.id);
      opt.textContent = `${m.name} (${m.width}×${m.height})${m.is_primary ? ' · Primary' : ''}`;
      if (m.is_primary) opt.selected = true;
      monSelect.appendChild(opt);
    }

    const windows = await invoke<WindowInfo[]>('list_windows_cmd');
    const winSelect = el<HTMLSelectElement>('select-window');
    winSelect.innerHTML = '<option value="">Active window</option>';
    for (const w of windows) {
      const opt = document.createElement('option');
      opt.value = String(w.id);
      const label = w.app_name ? `${w.title} (${w.app_name})` : w.title;
      opt.textContent = label.slice(0, 72);
      winSelect.appendChild(opt);
    }
  } catch {
    // Non-desktop (Android) environments: hide desktop-only capture/hotkey UI and adapt labels.
    document.querySelector('.capture-grid')?.classList.add('hidden');
    document.querySelector('.target-bar')?.classList.add('hidden');
    el('btn-toggle-pause').classList.add('hidden');
    el('kbd-upload-file').classList.add('hidden');
    const captureTab = document.querySelector<HTMLButtonElement>('.nav-tab[data-pane="capture"]');
    if (captureTab) captureTab.textContent = 'Upload';
    const dzP = document.querySelector('#dropzone p');
    if (dzP) {
      dzP.innerHTML = '<strong>Tap to choose a file</strong> to upload to your server';
    }
    el('dropzone').onclick = () => el('file-input').click();
  }
}

async function refreshHistory(force = true): Promise<void> {
  if (serverPanel?.supported) {
    try {
      await serverPanel.loadFiles(force);
      return;
    } catch {
      // Fall back to legacy /api/hist if server panel call fails
    }
  }
  const container = el('history-list');
  try {
    const items = await invoke<HistoryItem[]>('fetch_history');
    container.innerHTML = '';
    if (items.length === 0) {
      container.innerHTML = '<p class="muted">No recent uploads yet.</p>';
      return;
    }
    for (const item of items) {
      const row = document.createElement('div');
      row.className = 'history-row';

      const meta = document.createElement('div');
      meta.className = 'history-meta';
      const name = document.createElement('span');
      name.className = 'history-name';
      name.textContent = item.original_name || item.url;
      const sub = document.createElement('span');
      sub.className = 'history-sub';
      sub.textContent = `${item.date} · ${item.view_count} views`;
      meta.append(name, sub);

      const actions = document.createElement('div');
      actions.className = 'history-actions';

      const copyBtn = document.createElement('button');
      copyBtn.className = 'btn btn-ghost';
      copyBtn.type = 'button';
      copyBtn.textContent = 'Copy';
      copyBtn.onclick = async () => {
        await navigator.clipboard.writeText(item.url);
        showToast('Link copied to clipboard.', 'success');
      };

      const openBtn = document.createElement('button');
      openBtn.className = 'btn btn-ghost';
      openBtn.type = 'button';
      openBtn.textContent = 'Open';
      openBtn.onclick = () => void openUrl(item.url);

      const delBtn = document.createElement('button');
      delBtn.className = 'btn btn-danger';
      delBtn.type = 'button';
      delBtn.textContent = 'Delete';
      delBtn.onclick = async () => {
        try {
          await invoke<HistoryItem[]>('delete_upload', { fileId: item.id });
          showToast('Upload deleted.', 'info');
          await refreshHistory();
        } catch (err) {
          showToast(String(err), 'error');
        }
      };

      actions.append(copyBtn, openBtn, delBtn);
      row.append(meta, actions);
      container.appendChild(row);
    }
  } catch (err) {
    container.innerHTML = `<p class="muted">Could not load history: ${String(err)}</p>`;
  }
}

async function uploadSelectedFile(file: File): Promise<void> {
  try {
    setActivity(`Uploading ${file.name}…`);
    const bytes = Array.from(new Uint8Array(await file.arrayBuffer()));
    const resp = await invoke<UploadResponse>('upload_file_bytes', {
      filename: file.name,
      bytes,
      mimeType: file.type || null,
    });
    setLastUpload(resp.url);
    showToast(`Uploaded: ${resp.url}`, 'success');
    await refreshHistory();
  } catch (err) {
    setActivity(null);
    showToast(String(err), 'error');
  }
}

function wireEvents(): void {
  const tabSignIn = el('tab-signin');
  const tabRegister = el('tab-register');
  const regKeyRow = el('reg-key-row');
  const authSubmit = el<HTMLButtonElement>('auth-submit');

  const setAuthMode = (mode: 'signin' | 'register') => {
    authMode = mode;
    tabSignIn.classList.toggle('active', mode === 'signin');
    tabRegister.classList.toggle('active', mode === 'register');
    regKeyRow.classList.toggle('hidden', mode === 'signin');
    authSubmit.textContent = mode === 'signin' ? 'Sign In' : 'Create Account';
  };

  tabSignIn.onclick = () => setAuthMode('signin');
  tabRegister.onclick = () => setAuthMode('register');

  el<HTMLFormElement>('auth-form').onsubmit = async (ev) => {
    ev.preventDefault();
    const serverUrl = el<HTMLInputElement>('auth-server').value.trim();
    const email = el<HTMLInputElement>('auth-email').value.trim();
    const password = el<HTMLInputElement>('auth-password').value;
    const regKey = el<HTMLInputElement>('auth-regkey').value.trim();
    const rememberMe = el<HTMLInputElement>('auth-remember').checked;

    authSubmit.disabled = true;
    try {
      const cfg =
        authMode === 'signin'
          ? await invoke<ClientConfig>('sign_in', { serverUrl, email, password, rememberMe })
          : await invoke<ClientConfig>('register_account', { serverUrl, email, password, regKey, rememberMe });
      biometricUnlocked = true;
      el<HTMLInputElement>('auth-password').value = '';
      renderAuthState(cfg);
      showToast(authMode === 'signin' ? 'Signed in.' : 'Account created and signed in.', 'success');
    } catch (err) {
      showToast(String(err), 'error');
    } finally {
      authSubmit.disabled = false;
    }
  };

  el('btn-signout').onclick = async () => {
    biometricUnlocked = false;
    const cfg = await invoke<ClientConfig>('sign_out');
    renderAuthState(cfg);
    showToast('Signed out.', 'info');
  };

  el('btn-biometric-unlock').onclick = () => {
    el('biometric-lock-status').textContent = 'Waiting for biometric confirmation…';
    window.AndroidBiometric?.authenticate();
  };
  el('btn-biometric-signout').onclick = async () => {
    biometricUnlocked = false;
    el('biometric-lock').classList.add('hidden');
    const cfg = await invoke<ClientConfig>('sign_out');
    renderAuthState(cfg);
  };

  el('btn-account').onclick = () => {
    const base = (currentConfig?.server_url || 'https://7db.pw').replace(/\/+$/, '');
    void openUrl(`${base}/dashboard.php`);
  };

  const togglePause = async () => {
    const cfg = await invoke<ClientConfig>('toggle_uploads_disabled');
    renderAuthState(cfg);
  };
  el('btn-toggle-pause').onclick = () => void togglePause();
  el('btn-resume-uploads').onclick = () => void togglePause();

  el('btn-cancel-upload').onclick = async () => {
    await invoke<boolean>('cancel_active_upload');
  };

  el('btn-download-update').onclick = async () => {
    const btn = el<HTMLButtonElement>('btn-download-update');
    btn.disabled = true;
    btn.textContent = 'Downloading…';
    try {
      const msg = await invoke<string>('install_update');
      showToast(msg, 'success');
    } catch (err) {
      showToast(`Auto-update failed: ${String(err)}`, 'error');
      if (pendingUpdateUrl) void openUrl(pendingUpdateUrl);
    } finally {
      btn.disabled = false;
      btn.textContent = 'Install Update';
    }
  };
  el('btn-open-release').onclick = () => {
    if (pendingUpdateUrl) void openUrl(pendingUpdateUrl);
  };
  el('btn-dismiss-update').onclick = () => {
    el('update-banner').classList.add('hidden');
  };

  el('btn-check-updates').onclick = async () => {
    const btn = el<HTMLButtonElement>('btn-check-updates');
    btn.disabled = true;
    try {
      const res = await invoke<UpdateCheckResult>('check_for_updates');
      if (res.update_available) {
        showUpdateBanner(res);
        showToast(`Update v${res.latest_version} is available!`, 'success');
      } else if (res.latest_version) {
        showToast(`You're up to date (v${res.current_version}).`, 'info');
      } else {
        showToast(`You're on v${res.current_version} (no GitHub releases published yet).`, 'info');
      }
    } catch (err) {
      showToast(`Update check failed: ${String(err)}`, 'error');
    } finally {
      btn.disabled = false;
    }
  };

  document.querySelectorAll<HTMLButtonElement>('.nav-tab').forEach((btn) => {
    btn.onclick = () => {
      if (btn.dataset.pane) switchTab(btn.dataset.pane);
    };
  });

  const selectedMonitorId = (): number | null => {
    const val = el<HTMLSelectElement>('select-monitor').value;
    return val ? Number(val) : null;
  };

  const selectedWindowId = (): number | null => {
    const val = el<HTMLSelectElement>('select-window').value;
    return val ? Number(val) : null;
  };

  el('btn-capture-region').onclick = async () => {
    try {
      await invoke('start_region_capture', {
        hideMainWindow: true,
      });
    } catch (err) {
      showToast(String(err), 'error');
    }
  };

  el('btn-capture-fullscreen').onclick = async () => {
    try {
      const resp = await invoke<UploadResponse>('capture_fullscreen_and_upload', {
        monitorId: currentConfig?.fullscreen_all_monitors ? null : selectedMonitorId(),
        hideMainWindow: true,
      });
      setLastUpload(resp.url);
      showToast(`Uploaded: ${resp.url}`, 'success');
    } catch (err) {
      showToast(String(err), 'error');
    }
  };

  el('btn-capture-window').onclick = async () => {
    try {
      const resp = await invoke<UploadResponse>('capture_window_and_upload', {
        windowId: selectedWindowId(),
        hideMainWindow: true,
      });
      setLastUpload(resp.url);
      showToast(`Uploaded: ${resp.url}`, 'success');
    } catch (err) {
      showToast(String(err), 'error');
    }
  };

  el('btn-upload-clipboard').onclick = async () => {
    try {
      const resp = await invoke<UploadResponse>('upload_clipboard');
      setLastUpload(resp.url);
      showToast(`Uploaded: ${resp.url}`, 'success');
    } catch (err) {
      showToast(String(err), 'error');
    }
  };

  el('btn-refresh-targets').onclick = () => void refreshTargets();
  el('btn-refresh-history').onclick = () => void refreshHistory();

  el('btn-copy-last').onclick = async () => {
    if (!lastUploadedUrl) return;
    await navigator.clipboard.writeText(lastUploadedUrl);
    showToast('Copied URL to clipboard.', 'success');
  };

  el('btn-open-last').onclick = () => {
    if (lastUploadedUrl) void openUrl(lastUploadedUrl);
  };

  const fileInput = el<HTMLInputElement>('file-input');
  el('btn-pick-file').onclick = async () => {
    try {
      const resp = await invoke<UploadResponse | null>('pick_and_upload_file');
      if (resp) {
        setLastUpload(resp.url);
        showToast(`Uploaded: ${resp.url}`, 'success');
      }
    } catch {
      fileInput.click();
    }
  };
  fileInput.onchange = () => {
    const file = fileInput.files?.[0];
    if (file) void uploadSelectedFile(file);
    fileInput.value = '';
  };

  const dropzone = el('dropzone');
  dropzone.ondragover = (ev) => {
    ev.preventDefault();
    dropzone.classList.add('dragover');
  };
  dropzone.ondragleave = () => dropzone.classList.remove('dragover');
  dropzone.ondrop = (ev) => {
    ev.preventDefault();
    dropzone.classList.remove('dragover');
    const file = ev.dataTransfer?.files?.[0];
    if (file) void uploadSelectedFile(file);
  };

  el('btn-test-sound').onclick = () => {
    const effect = el<HTMLSelectElement>('set-sound').value as ClientConfig['sound_effect'];
    void invoke('test_sound', { effect });
  };

  el('btn-browse-save-dir').onclick = async () => {
    try {
      const folder = await invoke<string | null>('pick_save_directory');
      if (folder) {
        el<HTMLInputElement>('set-save-dir').value = folder;
      }
    } catch (err) {
      showToast(String(err), 'error');
    }
  };

  el<HTMLInputElement>('set-context-menu').onchange = async (ev) => {
    const input = ev.currentTarget as HTMLInputElement;
    try {
      const state = await invoke<boolean>('set_context_menu_enabled', {
        enabled: input.checked,
      });
      input.checked = state;
      showToast(
        state
          ? 'Added "Upload to 7DataBin" to right-click menu.'
          : 'Removed right-click menu entry.',
        'success',
      );
    } catch (err) {
      input.checked = !input.checked;
      showToast(String(err), 'error');
    }
  };

  el<HTMLFormElement>('settings-form').onsubmit = async (ev) => {
    ev.preventDefault();
    if (!currentConfig) return;
    const rawProxy = el<HTMLInputElement>('set-proxy').value.trim();
    const rawSaveDir = el<HTMLInputElement>('set-save-dir').value.trim();
    const updated: ClientConfig = {
      ...currentConfig,
      server_url: el<HTMLInputElement>('set-server').value.trim(),
      proxy_url: rawProxy.length > 0 ? rawProxy : null,
      capture_format: el<HTMLSelectElement>('set-format').value as ClientConfig['capture_format'],
      jpeg_quality: Number(el<HTMLInputElement>('set-quality').value) || 90,
      copy_url_to_clipboard: el<HTMLInputElement>('set-copy').checked,
      open_url_in_browser: el<HTMLInputElement>('set-open-browser').checked,
      show_notifications: el<HTMLInputElement>('set-notify').checked,
      sound_effect: el<HTMLSelectElement>('set-sound').value as ClientConfig['sound_effect'],
      save_local_copy: el<HTMLInputElement>('set-save-local').checked,
      save_local_dir: rawSaveDir.length > 0 ? rawSaveDir : null,
      fullscreen_all_monitors: el<HTMLInputElement>('set-fullscreen-all').checked,
      launch_on_startup: el<HTMLInputElement>('set-startup').checked,
      check_updates_on_startup: el<HTMLInputElement>('set-check-updates').checked,
      remember_me: el<HTMLInputElement>('set-remember-me').checked,
      require_biometrics: el<HTMLInputElement>('set-biometrics').checked,
      hotkeys: {
        region: el<HTMLInputElement>('set-hk-region').value.trim(),
        fullscreen: el<HTMLInputElement>('set-hk-fullscreen').value.trim(),
        active_window: el<HTMLInputElement>('set-hk-window').value.trim(),
        clipboard: el<HTMLInputElement>('set-hk-clipboard').value.trim(),
        upload_file: el<HTMLInputElement>('set-hk-file').value.trim(),
        toggle_uploads: el<HTMLInputElement>('set-hk-toggle').value.trim(),
      },
    };
    try {
      const saved = await invoke<ClientConfig>('save_config', { config: updated });
      renderAuthState(saved);
      showToast('Settings saved.', 'success');
    } catch (err) {
      showToast(String(err), 'error');
    }
  };
}

async function init(): Promise<void> {
  serverPanel = new ServerPanelController(showToast);
  wireEvents();
  await listen<UploadStartedPayload>('upload-started', (event) => {
    setActivity(event.payload.label);
  });
  await listen<UploadResponse>('upload-complete', (event) => {
    setActivity(null);
    setLastUpload(event.payload.url);
    showToast(`Uploaded: ${event.payload.url}`, 'success');
    void refreshHistory();
  });
  await listen<string>('upload-error', (event) => {
    setActivity(null);
    showToast(event.payload, 'error');
  });
  await listen('upload-canceled', () => {
    setActivity(null);
    showToast('Upload canceled.', 'info');
  });
  await listen<ClientConfig>('config-updated', (event) => {
    renderAuthState(event.payload);
  });
  await listen<string>('navigate-tab', (event) => {
    switchTab(event.payload);
  });
  await listen<UpdateCheckResult>('update-available', (event) => {
    showUpdateBanner(event.payload);
  });

  // Android BiometricPrompt result bridge
  window.addEventListener('android-biometric', (ev) => {
    const detail = (ev as CustomEvent<{ ok: boolean; error?: string }>).detail;
    if (detail?.ok) {
      biometricUnlocked = true;
      el('biometric-lock').classList.add('hidden');
    } else if (detail?.error) {
      el('biometric-lock-status').textContent = detail.error;
    }
  });

  // Android ACTION_SEND share-sheet bridge
  window.addEventListener('android-share', (ev) => {
    const detail = (ev as CustomEvent<{ filename: string; mimeType?: string; bytes: number[] }>).detail;
    if (!detail?.bytes?.length) return;
    void (async () => {
      try {
        setActivity(`Uploading ${detail.filename}…`);
        const resp = await invoke<UploadResponse>('upload_file_bytes', {
          filename: detail.filename,
          bytes: detail.bytes,
          mimeType: detail.mimeType ?? null,
        });
        setLastUpload(resp.url);
        showToast(`Uploaded: ${resp.url}`, 'success');
      } catch (err) {
        setActivity(null);
        showToast(String(err), 'error');
      }
    })();
  });

  try {
    const defaultSaveDir = await invoke<string>('get_default_save_dir');
    if (defaultSaveDir) {
      el<HTMLInputElement>('set-save-dir').placeholder = `Default: ${defaultSaveDir}`;
    }
    const ctxEnabled = await invoke<boolean>('get_context_menu_enabled');
    el<HTMLInputElement>('set-context-menu').checked = ctxEnabled;
  } catch {
    // Ignore on non-desktop targets
  }

  const cfg = await invoke<ClientConfig>('get_config');
  renderAuthState(cfg);
}

void init();
