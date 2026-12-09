#[cfg(desktop)]
use std::path::PathBuf;
#[cfg(desktop)]
use std::sync::Mutex;
#[cfg(desktop)]
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[cfg(desktop)]
use base64::Engine;
#[cfg(desktop)]
use directories::UserDirs;
#[cfg(desktop)]
use serde::Serialize;
#[cfg(desktop)]
use seven_db_capture::{
    capture_active_window, capture_all_monitors_composite, capture_monitor_by_id,
    capture_primary_monitor, capture_window_by_id, crop_region, encode_image, encode_rgba_raw,
    list_monitors, list_windows, MonitorInfo, WindowInfo,
};
#[cfg(desktop)]
use seven_db_core::{ApiClient, CaptureFormat, ClientConfig, UploadResponse};
#[cfg(desktop)]
use tauri::{
    AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindowBuilder,
};
#[cfg(desktop)]
use tauri_plugin_clipboard_manager::ClipboardExt;
#[cfg(desktop)]
use tauri_plugin_dialog::{DialogExt, FilePath};
#[cfg(desktop)]
use tauri_plugin_notification::NotificationExt;
#[cfg(desktop)]
use tauri_plugin_opener::OpenerExt;
#[cfg(desktop)]
use tokio::sync::oneshot;

#[cfg(desktop)]
use crate::sound::play_upload_sound;

#[cfg(desktop)]
pub const TRAY_ID: &str = "main-tray";

#[cfg(desktop)]
#[derive(Default)]
pub struct RegionOverlayState {
    pub overlay_labels: Vec<String>,
    pub was_main_visible: bool,
    pub active: bool,
}

#[cfg(desktop)]
#[derive(Default)]
pub struct ActiveUploadState {
    pub cancel_tx: Option<oneshot::Sender<()>>,
}

#[cfg(desktop)]
#[derive(Debug, Clone, Serialize)]
pub struct UploadStartedPayload {
    pub label: String,
    pub bytes: Option<usize>,
}

#[cfg(desktop)]
pub fn desktop_list_monitors() -> Result<Vec<MonitorInfo>, String> {
    list_monitors().map_err(|e| e.to_string())
}

#[cfg(desktop)]
pub fn desktop_list_windows() -> Result<Vec<WindowInfo>, String> {
    list_windows().map_err(|e| e.to_string())
}

#[cfg(desktop)]
pub fn default_save_directory() -> PathBuf {
    UserDirs::new()
        .and_then(|u| u.picture_dir().map(|p| p.join("7DataBin")))
        .unwrap_or_else(|| PathBuf::from("7DataBin-Captures"))
}

#[cfg(desktop)]
fn save_local_capture_if_enabled(cfg: &ClientConfig, filename: &str, bytes: &[u8]) {
    if !cfg.save_local_copy {
        return;
    }
    let dir = cfg
        .save_local_dir
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(default_save_directory);
    let target = dir.join(filename);
    let data = bytes.to_vec();
    std::thread::spawn(move || {
        if let Some(parent) = target.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(&target, &data);
    });
}

#[cfg(desktop)]
fn timestamp_filename(prefix: &str, format: CaptureFormat) -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format!("{prefix}_{secs}.{}", format.extension())
}

#[cfg(desktop)]
fn format_bytes(bytes: usize) -> String {
    if bytes >= 1024 * 1024 {
        format!("{:.1} MiB", bytes as f64 / (1024.0 * 1024.0))
    } else if bytes >= 1024 {
        format!("{:.0} KiB", bytes as f64 / 1024.0)
    } else {
        format!("{bytes} B")
    }
}

#[cfg(desktop)]
fn set_tray_tooltip(app: &AppHandle, text: &str) {
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        let _ = tray.set_tooltip(Some(text));
    }
}

#[cfg(desktop)]
fn notify_started(app: &AppHandle, label: impl Into<String>, bytes: Option<usize>) {
    let label = label.into();
    set_tray_tooltip(app, &format!("7DataBin — {label}"));
    let _ = app.emit("upload-started", UploadStartedPayload { label, bytes });
}

#[cfg(desktop)]
fn notify_error(app: &AppHandle, cfg: &ClientConfig, message: &str) {
    set_tray_tooltip(app, "7DataBin");
    let _ = app.emit("upload-error", message);
    if cfg.show_notifications {
        let _ = app
            .notification()
            .builder()
            .title("7DataBin Upload Failed")
            .body(message)
            .show();
    }
}

#[cfg(desktop)]
fn check_uploads_enabled(app: &AppHandle, cfg: &ClientConfig) -> Result<(), String> {
    if cfg.uploads_disabled {
        let msg = "Uploads are currently paused. Re-enable them from the tray or Settings."
            .to_string();
        notify_error(app, cfg, &msg);
        return Err(msg);
    }
    Ok(())
}

#[cfg(desktop)]
pub fn cancel_active_upload_flow(
    app: &AppHandle,
    active_upload: &Mutex<ActiveUploadState>,
) -> bool {
    let tx = active_upload
        .lock()
        .ok()
        .and_then(|mut guard| guard.cancel_tx.take());
    if let Some(sender) = tx {
        let _ = sender.send(());
        set_tray_tooltip(app, "7DataBin");
        let _ = app.emit("upload-canceled", ());
        true
    } else {
        false
    }
}

#[cfg(desktop)]
pub async fn finish_upload_and_notify(
    app: &AppHandle,
    cfg: &ClientConfig,
    active_upload: &Mutex<ActiveUploadState>,
    filename: &str,
    bytes: Vec<u8>,
    mime_type: Option<&str>,
) -> Result<UploadResponse, String> {
    check_uploads_enabled(app, cfg)?;

    let api_key = cfg
        .api_key
        .as_deref()
        .filter(|k| !k.trim().is_empty())
        .ok_or_else(|| {
            let msg = "Not signed in. Open 7DataBin and sign in first.".to_string();
            notify_error(app, cfg, &msg);
            msg
        })?;

    let byte_len = bytes.len();
    let size_label = format_bytes(byte_len);
    notify_started(
        app,
        format!("Uploading {filename} ({size_label})…"),
        Some(byte_len),
    );

    let (cancel_tx, cancel_rx) = oneshot::channel::<()>();
    if let Ok(mut guard) = active_upload.lock() {
        guard.cancel_tx = Some(cancel_tx);
    }

    let slow_notify_handle = if cfg.show_notifications {
        let app_clone = app.clone();
        let body = format!("Uploading {filename} ({size_label})…");
        Some(tauri::async_runtime::spawn(async move {
            tokio::time::sleep(Duration::from_millis(1200)).await;
            let _ = app_clone
                .notification()
                .builder()
                .title("7DataBin Uploading")
                .body(body)
                .show();
        }))
    } else {
        None
    };

    let client = match ApiClient::with_proxy(&cfg.server_url, cfg.proxy_url.as_deref()) {
        Ok(c) => c,
        Err(e) => {
            if let Ok(mut guard) = active_upload.lock() {
                guard.cancel_tx = None;
            }
            if let Some(h) = slow_notify_handle {
                h.abort();
            }
            let msg = e.to_string();
            notify_error(app, cfg, &msg);
            return Err(msg);
        }
    };

    let upload_fut = client.upload_bytes(api_key, filename, bytes, mime_type);
    let outcome = tokio::select! {
        res = upload_fut => Some(res),
        _ = cancel_rx => None,
    };

    if let Ok(mut guard) = active_upload.lock() {
        guard.cancel_tx = None;
    }
    if let Some(h) = slow_notify_handle {
        h.abort();
    }

    let resp = match outcome {
        None => {
            set_tray_tooltip(app, "7DataBin");
            let _ = app.emit("upload-canceled", ());
            return Err("Upload canceled.".to_string());
        }
        Some(Ok(r)) => r,
        Some(Err(e)) => {
            let msg = e.to_string();
            notify_error(app, cfg, &msg);
            return Err(msg);
        }
    };

    if cfg.copy_url_to_clipboard {
        let _ = app.clipboard().write_text(resp.url.clone());
    }

    if cfg.open_url_in_browser {
        let _ = app.opener().open_url(&resp.url, None::<&str>);
    }

    play_upload_sound(cfg.sound_effect);
    set_tray_tooltip(app, "7DataBin");

    if cfg.show_notifications {
        let body = if cfg.copy_url_to_clipboard {
            format!("Copied to clipboard:\n{}", resp.url)
        } else {
            resp.url.clone()
        };
        let _ = app
            .notification()
            .builder()
            .title("7DataBin Upload Complete")
            .body(body)
            .show();
    }

    let _ = app.emit("upload-complete", &resp);
    Ok(resp)
}

#[cfg(desktop)]
async fn maybe_hide_main(
    app: &AppHandle,
    hide_main_window: bool,
    wait_for_compositor: bool,
) -> bool {
    if !hide_main_window {
        return false;
    }
    if let Some(win) = app.get_webview_window("main") {
        let visible = win.is_visible().unwrap_or(false);
        if visible {
            let _ = win.hide();
            if wait_for_compositor {
                tokio::time::sleep(Duration::from_millis(120)).await;
            }
            return true;
        }
    }
    false
}

#[cfg(desktop)]
fn restore_main(app: &AppHandle, was_visible: bool) {
    if was_visible {
        if let Some(win) = app.get_webview_window("main") {
            let _ = win.show();
            let _ = win.set_focus();
        }
    }
}

#[cfg(desktop)]
pub async fn capture_fullscreen_flow(
    app: AppHandle,
    cfg: ClientConfig,
    active_upload: &Mutex<ActiveUploadState>,
    monitor_id: Option<u32>,
    hide_main_window: bool,
) -> Result<UploadResponse, String> {
    check_uploads_enabled(&app, &cfg)?;
    notify_started(&app, "Capturing screen…", None);
    let was_visible = maybe_hide_main(&app, hide_main_window, true).await;

    let all_monitors = monitor_id.is_none() && cfg.fullscreen_all_monitors;
    let capture_result = tokio::task::spawn_blocking(move || match monitor_id {
        Some(id) => capture_monitor_by_id(id),
        None if all_monitors => capture_all_monitors_composite(),
        None => capture_primary_monitor(),
    })
    .await
    .map_err(|e| e.to_string())?;

    restore_main(&app, was_visible);

    let frame = match capture_result {
        Ok(f) => f,
        Err(e) => {
            let msg = e.to_string();
            notify_error(&app, &cfg, &msg);
            return Err(msg);
        }
    };

    let format = cfg.capture_format;
    let quality = cfg.jpeg_quality;
    let bytes = tokio::task::spawn_blocking(move || encode_image(&frame.image, format, quality))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| {
            let msg = e.to_string();
            notify_error(&app, &cfg, &msg);
            msg
        })?;

    let filename = timestamp_filename("screen", format);
    save_local_capture_if_enabled(&cfg, &filename, &bytes);
    finish_upload_and_notify(
        &app,
        &cfg,
        active_upload,
        &filename,
        bytes,
        Some(format.mime_type()),
    )
    .await
}

#[cfg(desktop)]
pub async fn capture_window_flow(
    app: AppHandle,
    cfg: ClientConfig,
    active_upload: &Mutex<ActiveUploadState>,
    window_id: Option<u32>,
    hide_main_window: bool,
) -> Result<UploadResponse, String> {
    check_uploads_enabled(&app, &cfg)?;
    notify_started(&app, "Capturing window…", None);
    let was_visible = maybe_hide_main(&app, hide_main_window, true).await;

    let capture_result = tokio::task::spawn_blocking(move || match window_id {
        Some(id) => capture_window_by_id(id),
        None => capture_active_window(Some("7DataBin")),
    })
    .await
    .map_err(|e| e.to_string())?;

    restore_main(&app, was_visible);

    let frame = match capture_result {
        Ok(f) => f,
        Err(e) => {
            let msg = e.to_string();
            notify_error(&app, &cfg, &msg);
            return Err(msg);
        }
    };

    let format = cfg.capture_format;
    let quality = cfg.jpeg_quality;
    let bytes = tokio::task::spawn_blocking(move || encode_image(&frame.image, format, quality))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| {
            let msg = e.to_string();
            notify_error(&app, &cfg, &msg);
            msg
        })?;

    let filename = timestamp_filename("window", format);
    save_local_capture_if_enabled(&cfg, &filename, &bytes);
    finish_upload_and_notify(
        &app,
        &cfg,
        active_upload,
        &filename,
        bytes,
        Some(format.mime_type()),
    )
    .await
}

#[cfg(desktop)]
fn overlay_label_for_monitor(monitor_id: u32) -> String {
    format!("region-overlay-{monitor_id}")
}

#[cfg(desktop)]
pub fn ensure_region_overlays(
    app: &AppHandle,
    overlay_state: &Mutex<RegionOverlayState>,
) -> Result<Vec<String>, String> {
    let monitors = list_monitors().map_err(|e| e.to_string())?;
    if monitors.is_empty() {
        return Err("No monitors available for capture".to_string());
    }

    let mut labels = Vec::with_capacity(monitors.len());

    for m in &monitors {
        let label = overlay_label_for_monitor(m.id);
        if let Some(existing) = app.get_webview_window(&label) {
            let _ = existing.set_position(PhysicalPosition::new(m.x, m.y));
            let _ = existing.set_size(PhysicalSize::new(m.width, m.height));
        } else {
            let url = format!(
                "overlay.html?monitorId={}&width={}&height={}",
                m.id, m.width, m.height
            );
            let win = WebviewWindowBuilder::new(app, &label, WebviewUrl::App(url.into()))
                .title("7DataBin Region Select")
                .decorations(false)
                .transparent(true)
                .always_on_top(true)
                .skip_taskbar(true)
                .resizable(false)
                .shadow(false)
                .visible(false)
                .build()
                .map_err(|e| e.to_string())?;

            let _ = win.set_position(PhysicalPosition::new(m.x, m.y));
            let _ = win.set_size(PhysicalSize::new(m.width, m.height));
        }
        labels.push(label);
    }

    let mut guard = overlay_state.lock().map_err(|e| e.to_string())?;
    for old_label in &guard.overlay_labels {
        if !labels.contains(old_label) {
            if let Some(win) = app.get_webview_window(old_label) {
                let _ = win.close();
            }
        }
    }
    guard.overlay_labels = labels.clone();
    Ok(labels)
}

#[cfg(desktop)]
fn hide_all_overlays(app: &AppHandle, overlay_state: &Mutex<RegionOverlayState>) -> bool {
    let (labels, was_main_visible) = match overlay_state.lock() {
        Ok(mut guard) => {
            guard.active = false;
            let vis = guard.was_main_visible;
            guard.was_main_visible = false;
            (guard.overlay_labels.clone(), vis)
        }
        Err(_) => (Vec::new(), false),
    };

    for label in labels {
        if let Some(win) = app.get_webview_window(&label) {
            let _ = win.hide();
        }
    }
    was_main_visible
}

#[cfg(desktop)]
pub async fn start_region_flow(
    app: AppHandle,
    cfg: &ClientConfig,
    overlay_state: &Mutex<RegionOverlayState>,
    hide_main_window: bool,
) -> Result<(), String> {
    let already_active = overlay_state.lock().map(|g| g.active).unwrap_or(false);
    if already_active {
        cancel_region_flow(&app, overlay_state)?;
        return Ok(());
    }

    check_uploads_enabled(&app, cfg)?;

    let was_visible = maybe_hide_main(&app, hide_main_window, false).await;
    let labels = ensure_region_overlays(&app, overlay_state)?;

    {
        let mut guard = overlay_state.lock().map_err(|e| e.to_string())?;
        guard.was_main_visible = was_visible;
        guard.active = true;
    }

    let _ = app.emit("overlay-reset", ());
    for (idx, label) in labels.iter().enumerate() {
        if let Some(win) = app.get_webview_window(label) {
            let _ = win.show();
            if idx == 0 {
                let _ = win.set_focus();
            }
        }
    }

    Ok(())
}

#[cfg(desktop)]
pub async fn complete_region_flow(
    app: AppHandle,
    cfg: ClientConfig,
    overlay_state: &Mutex<RegionOverlayState>,
    active_upload: &Mutex<ActiveUploadState>,
    monitor_id: u32,
    x: u32,
    y: u32,
    width: u32,
    height: u32,
) -> Result<UploadResponse, String> {
    let was_visible = hide_all_overlays(&app, overlay_state);
    notify_started(&app, "Capturing selection…", None);

    tokio::time::sleep(Duration::from_millis(45)).await;

    let frame_result = tokio::task::spawn_blocking(move || capture_monitor_by_id(monitor_id))
        .await
        .map_err(|e| e.to_string())?;

    restore_main(&app, was_visible);

    let frame = match frame_result {
        Ok(f) => f,
        Err(e) => {
            let msg = e.to_string();
            notify_error(&app, &cfg, &msg);
            return Err(msg);
        }
    };

    let format = cfg.capture_format;
    let quality = cfg.jpeg_quality;
    let bytes = tokio::task::spawn_blocking(move || {
        let cropped = crop_region(&frame.image, x, y, width, height)?;
        encode_image(&cropped, format, quality)
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| {
        let msg = e.to_string();
        notify_error(&app, &cfg, &msg);
        msg
    })?;

    let filename = timestamp_filename("region", format);
    save_local_capture_if_enabled(&cfg, &filename, &bytes);
    finish_upload_and_notify(
        &app,
        &cfg,
        active_upload,
        &filename,
        bytes,
        Some(format.mime_type()),
    )
    .await
}

#[cfg(desktop)]
#[derive(Debug, Clone, Serialize)]
pub struct AnnotatedCropPayload {
    pub data_url: String,
    pub width: u32,
    pub height: u32,
}

#[cfg(desktop)]
pub async fn capture_region_for_annotation_flow(
    app: AppHandle,
    overlay_state: &Mutex<RegionOverlayState>,
    monitor_id: u32,
    x: u32,
    y: u32,
    width: u32,
    height: u32,
) -> Result<AnnotatedCropPayload, String> {
    // Hide all overlays temporarily so the OS compositor removes the tint
    let labels = overlay_state
        .lock()
        .map(|g| g.overlay_labels.clone())
        .unwrap_or_default();
    for label in &labels {
        if let Some(win) = app.get_webview_window(label) {
            let _ = win.hide();
        }
    }

    tokio::time::sleep(Duration::from_millis(45)).await;

    let frame = tokio::task::spawn_blocking(move || capture_monitor_by_id(monitor_id))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())?;

    let (png_bytes, out_w, out_h) = tokio::task::spawn_blocking(move || {
        let cropped = crop_region(&frame.image, x, y, width, height)?;
        let (w, h) = cropped.dimensions();
        let bytes = encode_image(&cropped, CaptureFormat::Png, 90)?;
        Ok::<(Vec<u8>, u32, u32), seven_db_capture::CaptureError>((bytes, w, h))
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())?;

    let b64 = base64::engine::general_purpose::STANDARD.encode(png_bytes);
    let data_url = format!("data:image/png;base64,{b64}");

    // Re-show only the active monitor's overlay window for annotation
    let target_label = overlay_label_for_monitor(monitor_id);
    if let Some(win) = app.get_webview_window(&target_label) {
        let _ = win.show();
        let _ = win.set_focus();
    }

    Ok(AnnotatedCropPayload {
        data_url,
        width: out_w,
        height: out_h,
    })
}

#[cfg(desktop)]
pub async fn upload_annotated_region_flow(
    app: AppHandle,
    cfg: ClientConfig,
    overlay_state: &Mutex<RegionOverlayState>,
    active_upload: &Mutex<ActiveUploadState>,
    png_bytes: Vec<u8>,
) -> Result<UploadResponse, String> {
    let was_visible = hide_all_overlays(&app, overlay_state);
    restore_main(&app, was_visible);

    let filename = timestamp_filename("region", CaptureFormat::Png);
    save_local_capture_if_enabled(&cfg, &filename, &png_bytes);
    finish_upload_and_notify(
        &app,
        &cfg,
        active_upload,
        &filename,
        png_bytes,
        Some(CaptureFormat::Png.mime_type()),
    )
    .await
}

#[cfg(desktop)]
pub fn cancel_region_flow(
    app: &AppHandle,
    overlay_state: &Mutex<RegionOverlayState>,
) -> Result<(), String> {
    let was_visible = hide_all_overlays(app, overlay_state);
    restore_main(app, was_visible);
    Ok(())
}

#[cfg(desktop)]
pub async fn upload_clipboard_flow(
    app: AppHandle,
    cfg: ClientConfig,
    active_upload: &Mutex<ActiveUploadState>,
) -> Result<UploadResponse, String> {
    check_uploads_enabled(&app, &cfg)?;
    notify_started(&app, "Reading clipboard…", None);

    let format = cfg.capture_format;
    let quality = cfg.jpeg_quality;

    let payload = tokio::task::spawn_blocking(
        move || -> Result<(String, Vec<u8>, Option<String>), String> {
            let mut cb =
                arboard::Clipboard::new().map_err(|e| format!("Could not access clipboard: {e}"))?;

            if let Ok(files) = cb.get().file_list() {
                if let Some(path) = files.into_iter().find(|p| p.is_file()) {
                    let filename = path
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .filter(|n| !n.is_empty())
                        .unwrap_or_else(|| "clipboard_file".to_string());
                    let bytes = std::fs::read(&path)
                        .map_err(|e| format!("Failed to read {}: {e}", path.display()))?;
                    return Ok((filename, bytes, None));
                }
            }

            if let Ok(img) = cb.get_image() {
                let width = u32::try_from(img.width)
                    .map_err(|_| "Clipboard image too wide".to_string())?;
                let height = u32::try_from(img.height)
                    .map_err(|_| "Clipboard image too tall".to_string())?;
                let bytes =
                    encode_rgba_raw(width, height, img.bytes.into_owned(), format, quality)
                        .map_err(|e| e.to_string())?;
                let filename = timestamp_filename("clipboard", format);
                return Ok((filename, bytes, Some(format.mime_type().to_string())));
            }

            if let Ok(text) = cb.get_text() {
                if !text.is_empty() {
                    let secs = SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .map(|d| d.as_secs())
                        .unwrap_or(0);
                    let filename = format!("clipboard_{secs}.txt");
                    return Ok((
                        filename,
                        text.into_bytes(),
                        Some("text/plain; charset=utf-8".to_string()),
                    ));
                }
            }

            Err("Nothing uploadable found in the clipboard.".to_string())
        },
    )
    .await
    .map_err(|e| e.to_string())?;

    let (filename, bytes, mime_type) = match payload {
        Ok(p) => p,
        Err(msg) => {
            notify_error(&app, &cfg, &msg);
            return Err(msg);
        }
    };

    finish_upload_and_notify(
        &app,
        &cfg,
        active_upload,
        &filename,
        bytes,
        mime_type.as_deref(),
    )
    .await
}

#[cfg(desktop)]
pub async fn pick_and_upload_file_flow(
    app: AppHandle,
    cfg: ClientConfig,
    active_upload: &Mutex<ActiveUploadState>,
) -> Result<Option<UploadResponse>, String> {
    check_uploads_enabled(&app, &cfg)?;

    let app_for_dialog = app.clone();
    let picked = tokio::task::spawn_blocking(move || {
        app_for_dialog
            .dialog()
            .file()
            .set_title("Upload File to 7DataBin")
            .blocking_pick_file()
    })
    .await
    .map_err(|e| e.to_string())?;

    let Some(FilePath::Path(path)) = picked else {
        return Ok(None);
    };

    let filename = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| "upload.bin".to_string());

    let bytes = tokio::task::spawn_blocking(move || std::fs::read(&path))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| {
            let msg = format!("Could not read file: {e}");
            notify_error(&app, &cfg, &msg);
            msg
        })?;

    let resp =
        finish_upload_and_notify(&app, &cfg, active_upload, &filename, bytes, None).await?;
    Ok(Some(resp))
}

#[cfg(desktop)]
pub async fn upload_file_path_flow(
    app: AppHandle,
    cfg: ClientConfig,
    active_upload: &Mutex<ActiveUploadState>,
    path: PathBuf,
) -> Result<UploadResponse, String> {
    check_uploads_enabled(&app, &cfg)?;
    if !path.is_file() {
        let msg = format!("Not a readable file: {}", path.display());
        notify_error(&app, &cfg, &msg);
        return Err(msg);
    }
    let filename = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| "upload.bin".to_string());
    let bytes = tokio::task::spawn_blocking(move || std::fs::read(&path))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| {
            let msg = format!("Could not read file: {e}");
            notify_error(&app, &cfg, &msg);
            msg
        })?;
    finish_upload_and_notify(&app, &cfg, active_upload, &filename, bytes, None).await
}

#[cfg(desktop)]
pub async fn pick_folder_dialog(app: AppHandle) -> Result<Option<String>, String> {
    let picked = tokio::task::spawn_blocking(move || {
        app.dialog()
            .file()
            .set_title("Choose Screenshot Save Folder")
            .blocking_pick_folder()
    })
    .await
    .map_err(|e| e.to_string())?;

    Ok(match picked {
        Some(FilePath::Path(p)) => Some(p.to_string_lossy().into_owned()),
        _ => None,
    })
}
