mod capture_flow;
#[cfg(desktop)]
mod context_menu;
mod sound;

use std::path::PathBuf;
use std::sync::Mutex;

use seven_db_core::{
    check_github_release, download_asset_bytes, ApiClient, ClientConfig, HistoryItem, SoundEffect,
    UpdateCheckResult, UploadResponse, DEFAULT_UPDATE_REPO,
};
use tauri::{AppHandle, Emitter, Manager, State};

#[cfg(desktop)]
use capture_flow::{
    cancel_active_upload_flow, cancel_region_flow, capture_fullscreen_flow,
    capture_region_for_annotation_flow, capture_window_flow, complete_region_flow,
    default_save_directory, desktop_list_monitors, desktop_list_windows, ensure_region_overlays,
    finish_upload_and_notify, pick_and_upload_file_flow, pick_folder_dialog, start_region_flow,
    upload_annotated_region_flow, upload_clipboard_flow, upload_file_path_flow, ActiveUploadState,
    AnnotatedCropPayload, RegionOverlayState, TRAY_ID,
};
#[cfg(desktop)]
use seven_db_capture::{MonitorInfo, WindowInfo};
#[cfg(desktop)]
use sound::play_upload_sound;
#[cfg(desktop)]
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
#[cfg(desktop)]
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
#[cfg(desktop)]
use tauri::WindowEvent;
#[cfg(desktop)]
use tauri_plugin_autostart::ManagerExt as AutostartExt;
#[cfg(desktop)]
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};
#[cfg(desktop)]
use tauri_plugin_notification::NotificationExt;
#[cfg(desktop)]
use tauri_plugin_opener::OpenerExt;

pub struct AppState {
    pub config: Mutex<ClientConfig>,
    pub config_path: Mutex<Option<PathBuf>>,
    pub api_client: Mutex<Option<(String, Option<String>, ApiClient)>>,
    #[cfg(desktop)]
    pub region_overlays: Mutex<RegionOverlayState>,
    #[cfg(desktop)]
    pub active_upload: Mutex<ActiveUploadState>,
    #[cfg(desktop)]
    pub tray_disable_item: Mutex<Option<CheckMenuItem<tauri::Wry>>>,
}

impl AppState {
    pub fn persist_config(&self, cfg: &ClientConfig) -> Result<(), String> {
        let mut to_write = cfg.clone();
        if !to_write.remember_me {
            to_write.api_key = None;
        }
        let path_opt = self.config_path.lock().map_err(|e| e.to_string())?.clone();
        if let Some(path) = path_opt {
            to_write.save_to_path(&path).map_err(|e| e.to_string())
        } else {
            to_write.save_default().map_err(|e| e.to_string())
        }
    }
    /// Returns a pooled/cached `ApiClient` keyed by `(server_url, proxy_url)`,
    /// reusing HTTP/2 + TLS sessions across commands instead of re-initializing per request.
    pub fn get_api_client(&self, cfg: &ClientConfig) -> Result<ApiClient, String> {
        let mut guard = self.api_client.lock().map_err(|e| e.to_string())?;
        if let Some((url, proxy, client)) = guard.as_ref() {
            if url == &cfg.server_url && proxy == &cfg.proxy_url {
                return Ok(client.clone());
            }
        }
        let client = ApiClient::with_proxy(&cfg.server_url, cfg.proxy_url.as_deref())
            .map_err(|e| e.to_string())?;
        *guard = Some((cfg.server_url.clone(), cfg.proxy_url.clone(), client.clone()));
        Ok(client)
    }
}

#[cfg(desktop)]
fn sync_autostart(app: &AppHandle, enabled: bool) {
    let autolaunch = app.autolaunch();
    if enabled {
        let _ = autolaunch.enable();
    } else {
        let _ = autolaunch.disable();
    }
}

#[cfg(desktop)]
fn sync_tray_disable_checked(state: &AppState, disabled: bool) {
    if let Ok(guard) = state.tray_disable_item.lock() {
        if let Some(item) = guard.as_ref() {
            let _ = item.set_checked(disabled);
        }
    }
}

#[tauri::command]
fn get_config(state: State<'_, AppState>) -> Result<ClientConfig, String> {
    let cfg = state.config.lock().map_err(|e| e.to_string())?;
    Ok(cfg.clone())
}

#[tauri::command]
fn get_default_save_dir() -> String {
    #[cfg(desktop)]
    {
        default_save_directory().to_string_lossy().into_owned()
    }
    #[cfg(not(desktop))]
    {
        String::new()
    }
}

#[tauri::command]
fn save_config(
    app: AppHandle,
    state: State<'_, AppState>,
    config: ClientConfig,
) -> Result<ClientConfig, String> {
    state.persist_config(&config)?;
    {
        let mut guard = state.config.lock().map_err(|e| e.to_string())?;
        *guard = config.clone();
    }
    #[cfg(desktop)]
    {
        let _ = register_desktop_hotkeys(&app, &config);
        sync_autostart(&app, config.launch_on_startup);
        sync_tray_disable_checked(&state, config.uploads_disabled);
    }
    let _ = app.emit("config-updated", &config);
    Ok(config)
}

#[tauri::command]
fn toggle_uploads_disabled(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<ClientConfig, String> {
    let mut cfg = state.config.lock().map_err(|e| e.to_string())?.clone();
    cfg.uploads_disabled = !cfg.uploads_disabled;
    state.persist_config(&cfg)?;
    *state.config.lock().map_err(|e| e.to_string())? = cfg.clone();

    #[cfg(desktop)]
    {
        sync_tray_disable_checked(&state, cfg.uploads_disabled);
        if cfg.show_notifications {
            let body = if cfg.uploads_disabled {
                "Uploads and capture hotkeys are paused."
            } else {
                "Uploads and capture hotkeys are active."
            };
            let _ = app
                .notification()
                .builder()
                .title("7DataBin")
                .body(body)
                .show();
        }
    }

    let _ = app.emit("config-updated", &cfg);
    Ok(cfg)
}

#[tauri::command]
fn test_sound(effect: SoundEffect) {
    #[cfg(desktop)]
    play_upload_sound(effect);
    #[cfg(not(desktop))]
    let _ = effect;
}

#[tauri::command]
async fn check_for_updates(state: State<'_, AppState>) -> Result<UpdateCheckResult, String> {
    let proxy = state
        .config
        .lock()
        .map_err(|e| e.to_string())?
        .proxy_url
        .clone();
    check_github_release(
        DEFAULT_UPDATE_REPO,
        env!("CARGO_PKG_VERSION"),
        proxy.as_deref(),
    )
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
async fn install_update(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let proxy = state
        .config
        .lock()
        .map_err(|e| e.to_string())?
        .proxy_url
        .clone();
    let res = check_github_release(
        DEFAULT_UPDATE_REPO,
        env!("CARGO_PKG_VERSION"),
        proxy.as_deref(),
    )
    .await
    .map_err(|e| e.to_string())?;

    let download_url = res
        .download_url
        .ok_or_else(|| "No compatible installer found for this platform.".to_string())?;
    let asset_name = res
        .asset_name
        .unwrap_or_else(|| "7DataBin-update".to_string());

    // On Android (or if only the release page URL matched), open the direct APK / release URL
    // so the OS handles download + installation natively.
    #[cfg(not(desktop))]
    {
        use tauri_plugin_opener::OpenerExt;
        app.opener()
            .open_url(&download_url, None::<&str>)
            .map_err(|e| e.to_string())?;
        return Ok("Opened APK download in Android installer.".to_string());
    }

    #[cfg(desktop)]
    {
        let lower = asset_name.to_ascii_lowercase();
        let is_direct_installer = lower.ends_with(".exe")
            || lower.ends_with(".msi")
            || lower.ends_with(".appimage")
            || lower.ends_with(".deb")
            || lower.ends_with(".rpm")
            || lower.ends_with(".dmg");
        if !is_direct_installer {
            let _ = app.opener().open_url(&download_url, None::<&str>);
            return Ok("Opened release page in browser.".to_string());
        }

        let bytes = download_asset_bytes(&download_url, proxy.as_deref())
            .await
            .map_err(|e| format!("Failed downloading update: {e}"))?;

        let update_dir = std::env::temp_dir().join("7DataBin-update");
        std::fs::create_dir_all(&update_dir).map_err(|e| e.to_string())?;
        let target_path = update_dir.join(&asset_name);
        tokio::fs::write(&target_path, &bytes)
            .await
            .map_err(|e| format!("Failed saving update installer: {e}"))?;

        #[cfg(target_os = "windows")]
        {
            if lower.ends_with(".msi") {
                std::process::Command::new("msiexec")
                    .arg("/i")
                    .arg(&target_path)
                    .spawn()
                    .map_err(|e| format!("Failed to launch MSI installer: {e}"))?;
            } else {
                std::process::Command::new(&target_path)
                    .spawn()
                    .map_err(|e| format!("Failed to launch installer: {e}"))?;
            }
            let app_exit = app.clone();
            tauri::async_runtime::spawn(async move {
                tokio::time::sleep(std::time::Duration::from_millis(450)).await;
                app_exit.exit(0);
            });
            return Ok(format!("Launching {asset_name}…"));
        }

        #[cfg(target_os = "linux")]
        {
            use std::os::unix::fs::PermissionsExt;
            if lower.ends_with(".appimage") {
                let _ = std::fs::set_permissions(&target_path, std::fs::Permissions::from_mode(0o755));
                if let Ok(cur_appimage) = std::env::var("APPIMAGE") {
                    let cur_path = PathBuf::from(&cur_appimage);
                    let staged = cur_path.with_extension("AppImage.new");
                    if std::fs::copy(&target_path, &staged).is_ok() {
                        let _ = std::fs::set_permissions(&staged, std::fs::Permissions::from_mode(0o755));
                        if std::fs::rename(&staged, &cur_path).is_ok() {
                            let _ = std::process::Command::new(&cur_path).spawn();
                            let app_exit = app.clone();
                            tauri::async_runtime::spawn(async move {
                                tokio::time::sleep(std::time::Duration::from_millis(450)).await;
                                app_exit.exit(0);
                            });
                            return Ok("Updated AppImage and restarting…".to_string());
                        }
                    }
                }
            }
            let _ = std::process::Command::new("xdg-open").arg(&target_path).spawn();
            return Ok(format!("Downloaded {asset_name} — opening installer…"));
        }

        #[cfg(target_os = "macos")]
        {
            let _ = std::process::Command::new("open").arg(&target_path).spawn();
            return Ok(format!("Opened {asset_name}."));
        }
    }
}

#[tauri::command]
async fn sign_in(
    state: State<'_, AppState>,
    server_url: String,
    email: String,
    password: String,
    remember_me: Option<bool>,
) -> Result<ClientConfig, String> {
    let proxy = state
        .config
        .lock()
        .map_err(|e| e.to_string())?
        .proxy_url
        .clone();
    let client = ApiClient::with_proxy(&server_url, proxy.as_deref()).map_err(|e| e.to_string())?;
    let auth = client
        .auth(email.trim(), &password)
        .await
        .map_err(|e| e.to_string())?;

    let mut cfg = state.config.lock().map_err(|e| e.to_string())?.clone();
    cfg.server_url = server_url.trim().to_string();
    cfg.email = Some(email.trim().to_string());
    cfg.api_key = Some(auth.api_key);
    cfg.remember_me = remember_me.unwrap_or(true);
    state.persist_config(&cfg)?;

    *state.config.lock().map_err(|e| e.to_string())? = cfg.clone();
    Ok(cfg)
}

#[tauri::command]
async fn register_account(
    state: State<'_, AppState>,
    server_url: String,
    email: String,
    password: String,
    reg_key: String,
    remember_me: Option<bool>,
) -> Result<ClientConfig, String> {
    let proxy = state
        .config
        .lock()
        .map_err(|e| e.to_string())?
        .proxy_url
        .clone();
    let client = ApiClient::with_proxy(&server_url, proxy.as_deref()).map_err(|e| e.to_string())?;
    let auth = client
        .register(email.trim(), &password, reg_key.trim())
        .await
        .map_err(|e| e.to_string())?;

    let mut cfg = state.config.lock().map_err(|e| e.to_string())?.clone();
    cfg.server_url = server_url.trim().to_string();
    cfg.email = Some(email.trim().to_string());
    cfg.api_key = Some(auth.api_key);
    cfg.remember_me = remember_me.unwrap_or(true);
    state.persist_config(&cfg)?;

    *state.config.lock().map_err(|e| e.to_string())? = cfg.clone();
    Ok(cfg)
}

#[tauri::command]
fn sign_out(state: State<'_, AppState>) -> Result<ClientConfig, String> {
    let mut cfg = state.config.lock().map_err(|e| e.to_string())?.clone();
    cfg.api_key = None;
    state.persist_config(&cfg)?;
    *state.config.lock().map_err(|e| e.to_string())? = cfg.clone();
    Ok(cfg)
}

#[tauri::command]
async fn fetch_history(state: State<'_, AppState>) -> Result<Vec<HistoryItem>, String> {
    let cfg = state.config.lock().map_err(|e| e.to_string())?.clone();
    let api_key = cfg
        .api_key
        .as_deref()
        .filter(|k| !k.trim().is_empty())
        .ok_or_else(|| "Not signed in".to_string())?;
    let client = state.get_api_client(&cfg)?;
    client.history(api_key).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn server_web_request(
    state: State<'_, AppState>,
    method: String,
    path: String,
    body: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    let trimmed_path = path.trim_start_matches('/');
    if !trimmed_path.starts_with("web/") || trimmed_path.contains("..") {
        return Err("Invalid server panel API path".to_string());
    }
    let cfg = state.config.lock().map_err(|e| e.to_string())?.clone();
    let api_key = cfg
        .api_key
        .as_deref()
        .filter(|k| !k.trim().is_empty())
        .ok_or_else(|| "Not signed in".to_string())?;
    let client = state.get_api_client(&cfg)?;
    let res = client
        .web_request_str(api_key, &method, trimmed_path, body)
        .await
        .map_err(|e| e.to_string())?;

    // If the user rerolled their API key via the native panel, persist the new key immediately.
    if trimmed_path == "web/reroll-key" {
        if let Some(new_key) = res.get("api_key").and_then(|v| v.as_str()) {
            let mut updated = state.config.lock().map_err(|e| e.to_string())?.clone();
            updated.api_key = Some(new_key.to_string());
            let _ = updated.save_default();
            *state.config.lock().map_err(|e| e.to_string())? = updated;
        }
    }
    Ok(res)
}

#[tauri::command]
async fn server_publish_website(
    state: State<'_, AppState>,
    slug: String,
    title: String,
    zip_filename: String,
    zip_bytes: Vec<u8>,
) -> Result<serde_json::Value, String> {
    let cfg = state.config.lock().map_err(|e| e.to_string())?.clone();
    let api_key = cfg
        .api_key
        .as_deref()
        .filter(|k| !k.trim().is_empty())
        .ok_or_else(|| "Not signed in".to_string())?;
    let client = state.get_api_client(&cfg)?;
    client
        .web_publish_website(api_key, &slug, &title, &zip_filename, zip_bytes)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn server_download_website(
    app: AppHandle,
    state: State<'_, AppState>,
    slug: String,
) -> Result<Option<String>, String> {
    let cfg = state.config.lock().map_err(|e| e.to_string())?.clone();
    let api_key = cfg
        .api_key
        .as_deref()
        .filter(|k| !k.trim().is_empty())
        .ok_or_else(|| "Not signed in".to_string())?;
    let client = state.get_api_client(&cfg)?;
    let bytes = client
        .web_download_bytes(api_key, &format!("web/websites/{slug}/download"))
        .await
        .map_err(|e| e.to_string())?;

    #[cfg(desktop)]
    {
        use tauri_plugin_dialog::DialogExt;
        let default_name = format!("{slug}.zip");
        let picked = tokio::task::spawn_blocking(move || {
            app.dialog()
                .file()
                .set_file_name(&default_name)
                .add_filter("ZIP Archive", &["zip"])
                .blocking_save_file()
        })
        .await
        .map_err(|e| e.to_string())?;
        let Some(file_path) = picked else {
            return Ok(None);
        };
        let path = file_path
            .into_path()
            .map_err(|e| format!("Invalid save path: {e}"))?;
        tokio::fs::write(&path, bytes)
            .await
            .map_err(|e| format!("Failed writing ZIP: {e}"))?;
        Ok(Some(path.display().to_string()))
    }

    #[cfg(not(desktop))]
    {
        let dir = app
            .path()
            .download_dir()
            .or_else(|_| app.path().app_data_dir())
            .map_err(|e| e.to_string())?;
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join(format!("{slug}.zip"));
        std::fs::write(&path, bytes).map_err(|e| e.to_string())?;
        Ok(Some(path.display().to_string()))
    }
}

#[tauri::command]
async fn delete_upload(
    state: State<'_, AppState>,
    file_id: u64,
) -> Result<Vec<HistoryItem>, String> {
    let cfg = state.config.lock().map_err(|e| e.to_string())?.clone();
    let api_key = cfg
        .api_key
        .as_deref()
        .filter(|k| !k.trim().is_empty())
        .ok_or_else(|| "Not signed in".to_string())?;
    let client = state.get_api_client(&cfg)?;
    client
        .delete(api_key, file_id)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn upload_file_bytes(
    app: AppHandle,
    state: State<'_, AppState>,
    filename: String,
    bytes: Vec<u8>,
    mime_type: Option<String>,
) -> Result<UploadResponse, String> {
    let cfg = state.config.lock().map_err(|e| e.to_string())?.clone();
    #[cfg(desktop)]
    {
        finish_upload_and_notify(
            &app,
            &cfg,
            &state.active_upload,
            &filename,
            bytes,
            mime_type.as_deref(),
        )
        .await
    }
    #[cfg(not(desktop))]
    {
        use tauri_plugin_clipboard_manager::ClipboardExt;
        use tauri_plugin_opener::OpenerExt;

        let api_key = cfg
            .api_key
            .as_deref()
            .filter(|k| !k.trim().is_empty())
            .ok_or_else(|| "Not signed in".to_string())?;
        let client = ApiClient::with_proxy(&cfg.server_url, cfg.proxy_url.as_deref())
            .map_err(|e| e.to_string())?;
        let resp = client
            .upload_bytes(api_key, &filename, bytes, mime_type.as_deref())
            .await
            .map_err(|e| e.to_string())?;
        if cfg.copy_url_to_clipboard {
            let _ = app.clipboard().write_text(resp.url.clone());
        }
        if cfg.open_url_in_browser {
            let _ = app.opener().open_url(&resp.url, None::<&str>);
        }
        let _ = app.emit("upload-complete", &resp);
        Ok(resp)
    }
}

#[cfg(desktop)]
#[tauri::command]
fn cancel_active_upload(app: AppHandle, state: State<'_, AppState>) -> bool {
    cancel_active_upload_flow(&app, &state.active_upload)
}

#[cfg(desktop)]
#[tauri::command]
fn list_monitors_cmd() -> Result<Vec<MonitorInfo>, String> {
    desktop_list_monitors()
}

#[cfg(desktop)]
#[tauri::command]
fn list_windows_cmd() -> Result<Vec<WindowInfo>, String> {
    desktop_list_windows()
}

#[cfg(desktop)]
#[tauri::command]
async fn capture_fullscreen_and_upload(
    app: AppHandle,
    state: State<'_, AppState>,
    monitor_id: Option<u32>,
    hide_main_window: Option<bool>,
) -> Result<UploadResponse, String> {
    let cfg = state.config.lock().map_err(|e| e.to_string())?.clone();
    capture_fullscreen_flow(
        app,
        cfg,
        &state.active_upload,
        monitor_id,
        hide_main_window.unwrap_or(true),
    )
    .await
}

#[cfg(desktop)]
#[tauri::command]
async fn capture_window_and_upload(
    app: AppHandle,
    state: State<'_, AppState>,
    window_id: Option<u32>,
    hide_main_window: Option<bool>,
) -> Result<UploadResponse, String> {
    let cfg = state.config.lock().map_err(|e| e.to_string())?.clone();
    capture_window_flow(
        app,
        cfg,
        &state.active_upload,
        window_id,
        hide_main_window.unwrap_or(true),
    )
    .await
}

#[cfg(desktop)]
#[tauri::command]
async fn start_region_capture(
    app: AppHandle,
    state: State<'_, AppState>,
    hide_main_window: Option<bool>,
) -> Result<(), String> {
    let cfg = state.config.lock().map_err(|e| e.to_string())?.clone();
    start_region_flow(
        app,
        &cfg,
        &state.region_overlays,
        hide_main_window.unwrap_or(true),
    )
    .await
}

#[cfg(desktop)]
#[tauri::command]
async fn complete_region_capture(
    app: AppHandle,
    state: State<'_, AppState>,
    monitor_id: u32,
    x: u32,
    y: u32,
    width: u32,
    height: u32,
) -> Result<UploadResponse, String> {
    let cfg = state.config.lock().map_err(|e| e.to_string())?.clone();
    complete_region_flow(
        app,
        cfg,
        &state.region_overlays,
        &state.active_upload,
        monitor_id,
        x,
        y,
        width,
        height,
    )
    .await
}

#[cfg(desktop)]
#[tauri::command]
fn get_context_menu_enabled() -> bool {
    context_menu::is_context_menu_installed()
}

#[cfg(desktop)]
#[tauri::command]
fn set_context_menu_enabled(enabled: bool) -> Result<bool, String> {
    context_menu::set_context_menu_installed(enabled)
}

#[cfg(desktop)]
#[tauri::command]
async fn capture_region_for_annotation(
    app: AppHandle,
    state: State<'_, AppState>,
    monitor_id: u32,
    x: u32,
    y: u32,
    width: u32,
    height: u32,
) -> Result<AnnotatedCropPayload, String> {
    capture_region_for_annotation_flow(app, &state.region_overlays, monitor_id, x, y, width, height)
        .await
}

#[cfg(desktop)]
#[tauri::command]
async fn upload_annotated_region(
    app: AppHandle,
    state: State<'_, AppState>,
    png_bytes: Vec<u8>,
) -> Result<UploadResponse, String> {
    let cfg = state.config.lock().map_err(|e| e.to_string())?.clone();
    upload_annotated_region_flow(
        app,
        cfg,
        &state.region_overlays,
        &state.active_upload,
        png_bytes,
    )
    .await
}

#[cfg(desktop)]
#[tauri::command]
fn cancel_region_capture(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    cancel_region_flow(&app, &state.region_overlays)
}

#[cfg(desktop)]
#[tauri::command]
async fn upload_clipboard(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<UploadResponse, String> {
    let cfg = state.config.lock().map_err(|e| e.to_string())?.clone();
    upload_clipboard_flow(app, cfg, &state.active_upload).await
}

#[cfg(desktop)]
#[tauri::command]
async fn pick_and_upload_file(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Option<UploadResponse>, String> {
    let cfg = state.config.lock().map_err(|e| e.to_string())?.clone();
    pick_and_upload_file_flow(app, cfg, &state.active_upload).await
}

#[cfg(desktop)]
#[tauri::command]
async fn pick_save_directory(app: AppHandle) -> Result<Option<String>, String> {
    pick_folder_dialog(app).await
}

#[cfg(desktop)]
fn show_main_window_tab(app: &AppHandle, tab: Option<&str>) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.show();
        let _ = win.unminimize();
        let _ = win.set_focus();
    }
    if let Some(pane) = tab {
        let _ = app.emit("navigate-tab", pane);
    }
}

#[cfg(desktop)]
fn open_my_account_page(app: &AppHandle) {
    let state = app.state::<AppState>();
    let base = state
        .config
        .lock()
        .map(|g| g.server_url.clone())
        .unwrap_or_else(|_| "https://7db.pw".to_string());
    let trimmed = base.trim_end_matches('/');
    let url = format!("{trimmed}/dashboard.php");
    let _ = app.opener().open_url(url, None::<&str>);
}

#[cfg(desktop)]
fn handle_cli_args(app: &AppHandle, args: &[String]) {
    let file_paths: Vec<PathBuf> = args
        .iter()
        .skip(1)
        .filter(|a| !a.starts_with('-'))
        .map(PathBuf::from)
        .filter(|p| p.is_file())
        .collect();

    if file_paths.is_empty() {
        return;
    }

    let app_clone = app.clone();
    tauri::async_runtime::spawn(async move {
        let state = app_clone.state::<AppState>();
        let cfg = match state.config.lock() {
            Ok(g) => g.clone(),
            Err(_) => return,
        };
        for path in file_paths {
            let _ = upload_file_path_flow(app_clone.clone(), cfg.clone(), &state.active_upload, path)
                .await;
        }
    });
}

#[cfg(desktop)]
fn trigger_capture_from_bg(app: AppHandle, mode: &'static str) {
    tauri::async_runtime::spawn(async move {
        let state = app.state::<AppState>();
        if mode == "toggle" {
            let _ = toggle_uploads_disabled(app.clone(), state);
            return;
        }
        let cfg = match state.config.lock() {
            Ok(g) => g.clone(),
            Err(_) => return,
        };
        let _ = match mode {
            "region" => start_region_flow(app.clone(), &cfg, &state.region_overlays, false).await,
            "fullscreen" => {
                capture_fullscreen_flow(app.clone(), cfg, &state.active_upload, None, false)
                    .await
                    .map(|_| ())
            }
            "window" => capture_window_flow(app.clone(), cfg, &state.active_upload, None, false)
                .await
                .map(|_| ()),
            "clipboard" => upload_clipboard_flow(app.clone(), cfg, &state.active_upload)
                .await
                .map(|_| ()),
            "upload_file" => pick_and_upload_file_flow(app.clone(), cfg, &state.active_upload)
                .await
                .map(|_| ()),
            _ => Ok(()),
        };
    });
}

#[cfg(desktop)]
fn setup_tray(app: &AppHandle, initial_disabled: bool) -> tauri::Result<()> {
    let account = MenuItem::with_id(app, "my_account", "My Account", true, None::<&str>)?;
    let recent = MenuItem::with_id(app, "recent_uploads", "Recent Uploads", true, None::<&str>)?;
    let sep1 = PredefinedMenuItem::separator(app)?;

    let region = MenuItem::with_id(app, "capture_region", "Capture Area…", true, None::<&str>)?;
    let fullscreen = MenuItem::with_id(
        app,
        "capture_fullscreen",
        "Capture Desktop",
        true,
        None::<&str>,
    )?;
    let window = MenuItem::with_id(
        app,
        "capture_window",
        "Capture Current Window",
        true,
        None::<&str>,
    )?;
    let clipboard = MenuItem::with_id(
        app,
        "upload_clipboard",
        "Upload Clipboard",
        true,
        None::<&str>,
    )?;
    let upload_file = MenuItem::with_id(app, "upload_file", "Upload File…", true, None::<&str>)?;
    let sep2 = PredefinedMenuItem::separator(app)?;

    let cancel_upload = MenuItem::with_id(
        app,
        "cancel_upload",
        "Cancel Upload",
        true,
        None::<&str>,
    )?;
    let disable_uploads = CheckMenuItem::with_id(
        app,
        "disable_uploads",
        "Disable Uploads",
        true,
        initial_disabled,
        None::<&str>,
    )?;
    let sep3 = PredefinedMenuItem::separator(app)?;

    let settings = MenuItem::with_id(app, "open_settings", "Settings…", true, None::<&str>)?;
    let check_updates = MenuItem::with_id(
        app,
        "check_updates",
        "Check for Updates…",
        true,
        None::<&str>,
    )?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;

    let state = app.state::<AppState>();
    if let Ok(mut guard) = state.tray_disable_item.lock() {
        *guard = Some(disable_uploads.clone());
    }

    let menu = Menu::with_items(
        app,
        &[
            &account,
            &recent,
            &sep1,
            &region,
            &fullscreen,
            &window,
            &clipboard,
            &upload_file,
            &sep2,
            &cancel_upload,
            &disable_uploads,
            &sep3,
            &settings,
            &check_updates,
            &quit,
        ],
    )?;

    let mut builder = TrayIconBuilder::with_id(TRAY_ID)
        .menu(&menu)
        .tooltip("7DataBin")
        .on_menu_event(|app, event| match event.id.as_ref() {
            "my_account" => open_my_account_page(app),
            "recent_uploads" => show_main_window_tab(app, Some("history")),
            "capture_region" => trigger_capture_from_bg(app.clone(), "region"),
            "capture_fullscreen" => trigger_capture_from_bg(app.clone(), "fullscreen"),
            "capture_window" => trigger_capture_from_bg(app.clone(), "window"),
            "upload_clipboard" => trigger_capture_from_bg(app.clone(), "clipboard"),
            "upload_file" => trigger_capture_from_bg(app.clone(), "upload_file"),
            "cancel_upload" => {
                let state = app.state::<AppState>();
                cancel_active_upload_flow(app, &state.active_upload);
            }
            "disable_uploads" => trigger_capture_from_bg(app.clone(), "toggle"),
            "open_settings" => show_main_window_tab(app, Some("settings")),
            "check_updates" => {
                let app_clone = app.clone();
                tauri::async_runtime::spawn(async move {
                    let state = app_clone.state::<AppState>();
                    let (proxy, notify) = state
                        .config
                        .lock()
                        .map(|g| (g.proxy_url.clone(), g.show_notifications))
                        .unwrap_or((None, true));
                    match check_github_release(
                        DEFAULT_UPDATE_REPO,
                        env!("CARGO_PKG_VERSION"),
                        proxy.as_deref(),
                    )
                    .await
                    {
                        Ok(res) if res.update_available => {
                            let _ = app_clone.emit("update-available", &res);
                            show_main_window_tab(&app_clone, None);
                            if notify {
                                let ver = res.latest_version.as_deref().unwrap_or("new");
                                let _ = app_clone
                                    .notification()
                                    .builder()
                                    .title("7DataBin Update Available")
                                    .body(format!("Version v{ver} is available on GitHub."))
                                    .show();
                            }
                        }
                        Ok(_) => {
                            if notify {
                                let _ = app_clone
                                    .notification()
                                    .builder()
                                    .title("7DataBin")
                                    .body(format!(
                                        "You're up to date (v{}).",
                                        env!("CARGO_PKG_VERSION")
                                    ))
                                    .show();
                            }
                        }
                        Err(e) => {
                            if notify {
                                let _ = app_clone
                                    .notification()
                                    .builder()
                                    .title("7DataBin Update Check Failed")
                                    .body(e.to_string())
                                    .show();
                            }
                        }
                    }
                });
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main_window_tab(tray.app_handle(), None);
            }
        });

    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }

    builder.build(app)?;
    Ok(())
}

#[cfg(desktop)]
fn register_desktop_hotkeys(app: &AppHandle, cfg: &ClientConfig) -> Result<(), String> {
    let gs = app.global_shortcut();
    let _ = gs.unregister_all();

    let entries: [(&str, &'static str); 6] = [
        (&cfg.hotkeys.region, "region"),
        (&cfg.hotkeys.fullscreen, "fullscreen"),
        (&cfg.hotkeys.active_window, "window"),
        (&cfg.hotkeys.clipboard, "clipboard"),
        (&cfg.hotkeys.upload_file, "upload_file"),
        (&cfg.hotkeys.toggle_uploads, "toggle"),
    ];

    for (binding, mode) in entries {
        let trimmed = binding.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Ok(shortcut) = trimmed.parse::<Shortcut>() {
            let _ = gs.on_shortcut(shortcut, move |app_handle, _shortcut, event| {
                if event.state == ShortcutState::Pressed {
                    trigger_capture_from_bg(app_handle.clone(), mode);
                }
            });
        }
    }

    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let initial_config = ClientConfig::load_default().unwrap_or_default();

    let mut builder = tauri::Builder::default()
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .manage(AppState {
            config: Mutex::new(initial_config.clone()),
            config_path: Mutex::new(ClientConfig::default_config_path()),
            api_client: Mutex::new(None),
            #[cfg(desktop)]
            region_overlays: Mutex::new(RegionOverlayState::default()),
            #[cfg(desktop)]
            active_upload: Mutex::new(ActiveUploadState::default()),
            #[cfg(desktop)]
            tray_disable_item: Mutex::new(None),
        });

    #[cfg(desktop)]
    {
        builder = builder
            .plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
                let has_files = argv
                    .iter()
                    .skip(1)
                    .any(|a| !a.starts_with('-') && PathBuf::from(a).is_file());
                if has_files {
                    handle_cli_args(app, &argv);
                } else {
                    show_main_window_tab(app, None);
                }
            }))
            .plugin(tauri_plugin_autostart::init(
                tauri_plugin_autostart::MacosLauncher::LaunchAgent,
                None,
            ))
            .plugin(tauri_plugin_dialog::init())
            .plugin(tauri_plugin_global_shortcut::Builder::new().build())
            .on_window_event(|window, event| {
                if window.label() == "main" {
                    if let WindowEvent::CloseRequested { api, .. } = event {
                        api.prevent_close();
                        let _ = window.hide();
                    }
                }
            });
    }

    let builder = builder.setup(move |app| {
        // Resolve a guaranteed-writable config path (critical on Android where ProjectDirs is None)
        if let Ok(app_cfg_dir) = app.path().app_config_dir() {
            let state = app.state::<AppState>();
            let needs_app_dir = state
                .config_path
                .lock()
                .map(|g| g.is_none())
                .unwrap_or(true);
            if needs_app_dir {
                let p = app_cfg_dir.join("config.json");
                if let Ok(loaded) = ClientConfig::load_from_path(&p) {
                    if let Ok(mut cg) = state.config.lock() {
                        *cg = loaded;
                    }
                }
                if let Ok(mut pg) = state.config_path.lock() {
                    *pg = Some(p);
                }
            }
        }
        #[cfg(desktop)]
        {
            let handle = app.handle().clone();
            let _ = setup_tray(&handle, initial_config.uploads_disabled);
            let _ = register_desktop_hotkeys(&handle, &initial_config);
            sync_autostart(&handle, initial_config.launch_on_startup);

            let warm_handle = handle.clone();
            tauri::async_runtime::spawn(async move {
                let state = warm_handle.state::<AppState>();
                let _ = ensure_region_overlays(&warm_handle, &state.region_overlays);
            });

            // Handle any file paths passed on initial launch (e.g. Explorer context menu)
            let launch_args: Vec<String> = std::env::args().collect();
            handle_cli_args(&handle, &launch_args);

            if initial_config.check_updates_on_startup {
                let upd_handle = handle.clone();
                let proxy = initial_config.proxy_url.clone();
                let show_notif = initial_config.show_notifications;
                tauri::async_runtime::spawn(async move {
                    tokio::time::sleep(std::time::Duration::from_secs(3)).await;
                    if let Ok(res) = check_github_release(
                        DEFAULT_UPDATE_REPO,
                        env!("CARGO_PKG_VERSION"),
                        proxy.as_deref(),
                    )
                    .await
                    {
                        if res.update_available {
                            let _ = upd_handle.emit("update-available", &res);
                            if show_notif {
                                let ver = res.latest_version.as_deref().unwrap_or("new");
                                let _ = upd_handle
                                    .notification()
                                    .builder()
                                    .title("7DataBin Update Available")
                                    .body(format!("Version v{ver} is available on GitHub."))
                                    .show();
                            }
                        }
                    }
                });
            }
        }
        Ok(())
    });

    #[cfg(desktop)]
    let builder = builder.invoke_handler(tauri::generate_handler![
        get_config,
        get_default_save_dir,
        save_config,
        toggle_uploads_disabled,
        test_sound,
        check_for_updates,
        install_update,
        sign_in,
        register_account,
        sign_out,
        fetch_history,
        delete_upload,
        server_web_request,
        server_publish_website,
        server_download_website,
        upload_file_bytes,
        cancel_active_upload,
        list_monitors_cmd,
        list_windows_cmd,
        capture_fullscreen_and_upload,
        capture_window_and_upload,
        start_region_capture,
        complete_region_capture,
        capture_region_for_annotation,
        upload_annotated_region,
        cancel_region_capture,
        upload_clipboard,
        pick_and_upload_file,
        pick_save_directory,
        get_context_menu_enabled,
        set_context_menu_enabled,
    ]);

    #[cfg(not(desktop))]
    let builder = builder.invoke_handler(tauri::generate_handler![
        get_config,
        get_default_save_dir,
        save_config,
        toggle_uploads_disabled,
        test_sound,
        check_for_updates,
        install_update,
        sign_in,
        register_account,
        sign_out,
        fetch_history,
        delete_upload,
        server_web_request,
        server_publish_website,
        server_download_website,
        upload_file_bytes,
    ]);

    builder
        .run(tauri::generate_context!())
        .expect("error while running 7DataBin");
}
