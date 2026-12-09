use std::collections::HashMap;
use std::path::PathBuf;

use axum::body::Body;
use axum::extract::{Multipart, Path, Query, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::response::{Html, IntoResponse, Response};
use axum::{Form, Json};
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};
use serde::{Deserialize, Serialize};

use crate::db::{random_slug, Database, FileRecord, ServerSettings, UserRecord};
use crate::previews;

pub const SESSION_COOKIE: &str = "7db_session";

#[derive(Clone)]
pub struct AppState {
    pub db: Database,
    pub uploads_dir: PathBuf,
}

impl AppState {
    pub fn file_url(&self, settings: &ServerSettings, file: &FileRecord) -> String {
        let base = settings.public_url.trim_end_matches('/');
        format!("{base}/{}.{}", file.slug, file.extension)
    }

    pub fn disk_path(&self, file: &FileRecord) -> PathBuf {
        self.uploads_dir
            .join(format!("{}.{}", file.slug, file.extension))
    }

    pub fn generate_unique_slug(&self, len: usize) -> String {
        for _ in 0..32 {
            let slug = random_slug(len.clamp(4, 16));
            if !self.db.slug_exists(&slug) {
                return slug;
            }
        }
        random_slug(12)
    }

    pub fn validate_and_store_upload(
        &self,
        user: &UserRecord,
        original_name: &str,
        bytes: &[u8],
    ) -> Result<(FileRecord, String), (StatusCode, String)> {
        let settings = self.db.get_settings();
        let max_bytes = settings.max_file_size_mb * 1024 * 1024;
        if bytes.is_empty() {
            return Err((StatusCode::BAD_REQUEST, "Empty file".to_string()));
        }
        if (bytes.len() as u64) > max_bytes {
            return Err((
                StatusCode::PAYLOAD_TOO_LARGE,
                format!("File exceeds limit of {} MiB", settings.max_file_size_mb),
            ));
        }

        let ext = extract_extension(original_name);
        if ext.is_empty() || !settings.allowed_extensions.iter().any(|e| e == &ext) {
            return Err((
                StatusCode::UNSUPPORTED_MEDIA_TYPE,
                format!("File type '.{ext}' is not allowed by server policy"),
            ));
        }

        let slug = self.generate_unique_slug(settings.slug_length);
        let safe_name = sanitize_filename(original_name);
        let mime = mime_guess::from_ext(&ext)
            .first_or_octet_stream()
            .essence_str()
            .to_string();

        std::fs::create_dir_all(&self.uploads_dir)
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

        let disk_path = self.uploads_dir.join(format!("{slug}.{ext}"));
        std::fs::write(&disk_path, bytes)
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

        let rec = self
            .db
            .insert_file(user.id, &slug, &ext, &safe_name, &mime, bytes.len() as i64)
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
        let url = self.file_url(&settings, &rec);
        Ok((rec, url))
    }
}

fn extract_extension(filename: &str) -> String {
    std::path::Path::new(filename)
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric()))
        .unwrap_or_default()
}

fn sanitize_filename(name: &str) -> String {
    let base = std::path::Path::new(name)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("upload");
    let cleaned: String = base
        .chars()
        .filter(|c| !matches!(c, '\r' | '\n' | '\0'))
        .take(200)
        .collect();
    if cleaned.is_empty() {
        "upload".to_string()
    } else {
        cleaned
    }
}

fn constant_time_eq(a: &str, b: &str) -> bool {
    let ab = a.as_bytes();
    let bb = b.as_bytes();
    if ab.len() != bb.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in ab.iter().zip(bb.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

fn validate_email(email: &str) -> bool {
    let trimmed = email.trim();
    trimmed.len() <= 255
        && trimmed.contains('@')
        && !trimmed.starts_with('@')
        && !trimmed.ends_with('@')
        && !trimmed.contains(char::is_whitespace)
}

// ============================
// Device / Client API (/api/*)
// ============================

pub async fn api_auth(
    State(state): State<AppState>,
    Form(form): Form<HashMap<String, String>>,
) -> impl IntoResponse {
    if let (Some(email), Some(password)) = (form.get("e"), form.get("p")) {
        if let Some(user) = state.db.authenticate_password(email, password) {
            return format!("1,{},LIFETIME,0", user.api_key);
        }
    } else if let (Some(email), Some(key)) = (form.get("e"), form.get("k")) {
        if let Some(user) = state.db.authenticate_api_key(key) {
            if user.email.eq_ignore_ascii_case(email.trim()) {
                return format!("1,{},LIFETIME,0", user.api_key);
            }
        }
    }
    "-1".to_string()
}

pub async fn api_register(
    State(state): State<AppState>,
    Form(form): Form<HashMap<String, String>>,
) -> Response {
    let email = form.get("email").map(String::as_str).unwrap_or("").trim();
    let password = form.get("password").map(String::as_str).unwrap_or("");
    let reg_key = form.get("reg_key").map(String::as_str).unwrap_or("");

    if !validate_email(email) {
        return (StatusCode::BAD_REQUEST, "-1,invalid_email").into_response();
    }
    if password.len() < 6 || password.len() > 200 {
        return (StatusCode::BAD_REQUEST, "-1,weak_password").into_response();
    }

    let settings = state.db.get_settings();
    let is_first_user = state.db.user_count() == 0;
    if !is_first_user {
        match settings.registration_mode.as_str() {
            "closed" => return (StatusCode::FORBIDDEN, "-1,invalid_key").into_response(),
            "key" => {
                if settings.registration_key.is_empty()
                    || !constant_time_eq(&settings.registration_key, reg_key)
                {
                    return (StatusCode::FORBIDDEN, "-1,invalid_key").into_response();
                }
            }
            _ => {}
        }
    }

    match state.db.create_user(email, password) {
        Ok(user) => (StatusCode::OK, format!("1,{},LIFETIME,0", user.api_key)).into_response(),
        Err(e) if e == "exists" => (StatusCode::CONFLICT, "-1,exists").into_response(),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, "-1,server_error").into_response(),
    }
}

pub async fn api_upload(State(state): State<AppState>, mut multipart: Multipart) -> Response {
    let mut api_key: Option<String> = None;
    let mut file_name: Option<String> = None;
    let mut file_bytes: Option<Vec<u8>> = None;

    while let Ok(Some(field)) = multipart.next_field().await {
        let name = field.name().unwrap_or("").to_string();
        if name == "k" {
            if let Ok(text) = field.text().await {
                api_key = Some(text);
            }
        } else if name == "f" {
            file_name = field.file_name().map(String::from);
            if let Ok(bytes) = field.bytes().await {
                file_bytes = Some(bytes.to_vec());
            }
        }
    }

    let (Some(key), Some(orig_name), Some(bytes)) = (api_key, file_name, file_bytes) else {
        return (StatusCode::OK, "").into_response();
    };

    let Some(user) = state.db.authenticate_api_key(&key) else {
        return (StatusCode::OK, "").into_response();
    };

    match state.validate_and_store_upload(&user, &orig_name, &bytes) {
        Ok((_rec, url)) => (StatusCode::OK, format!("0,{url},-1,-1")).into_response(),
        Err(_) => (StatusCode::OK, "").into_response(),
    }
}

fn format_history_csv(state: &AppState, user_id: i64) -> String {
    let settings = state.db.get_settings();
    let files = state.db.list_user_files(user_id, false, 15);
    let mut out = format!("{}\r\n", 5i64.saturating_sub(files.len() as i64));
    for f in files {
        let url = state.file_url(&settings, &f);
        out.push_str(&format!(
            "{},{},{},{},{},0\r\n",
            f.id, f.created_at, url, f.original_name, f.view_count
        ));
    }
    out
}

pub async fn api_history(
    State(state): State<AppState>,
    Form(form): Form<HashMap<String, String>>,
) -> impl IntoResponse {
    let Some(key) = form.get("k") else {
        return String::new();
    };
    let Some(user) = state.db.authenticate_api_key(key) else {
        return String::new();
    };
    format_history_csv(&state, user.id)
}

pub async fn api_delete(
    State(state): State<AppState>,
    Form(form): Form<HashMap<String, String>>,
) -> impl IntoResponse {
    let (Some(key), Some(id_str)) = (form.get("k"), form.get("i")) else {
        return String::new();
    };
    let Ok(file_id) = id_str.parse::<i64>() else {
        return String::new();
    };
    let Some(user) = state.db.authenticate_api_key(key) else {
        return String::new();
    };
    let _ = state
        .db
        .soft_delete_file(file_id, user.id, user.role == "admin");
    format_history_csv(&state, user.id)
}

// ============================
// Web Session & Dashboard API
// ============================

fn session_user(state: &AppState, jar: &CookieJar) -> Option<UserRecord> {
    let cookie = jar.get(SESSION_COOKIE)?;
    state.db.get_user_by_session(cookie.value())
}

fn build_session_cookie(token: String) -> Cookie<'static> {
    Cookie::build((SESSION_COOKIE, token))
        .path("/")
        .http_only(true)
        .same_site(SameSite::Lax)
        .build()
}

#[derive(Serialize)]
pub struct PublicSettings {
    pub site_name: String,
    pub registration_mode: String,
    pub max_file_size_mb: u64,
    pub allowed_extensions: Vec<String>,
}

#[derive(Serialize)]
pub struct MeResponse {
    pub user: Option<UserRecord>,
    pub has_users: bool,
    pub settings: PublicSettings,
}

pub async fn web_me(State(state): State<AppState>, jar: CookieJar) -> Json<MeResponse> {
    let s = state.db.get_settings();
    let user = session_user(&state, &jar);
    Json(MeResponse {
        user,
        has_users: state.db.user_count() > 0,
        settings: PublicSettings {
            site_name: s.site_name,
            registration_mode: s.registration_mode,
            max_file_size_mb: s.max_file_size_mb,
            allowed_extensions: s.allowed_extensions,
        },
    })
}

#[derive(Deserialize)]
pub struct WebAuthRequest {
    pub email: String,
    pub password: String,
    #[serde(default)]
    pub reg_key: String,
}

pub async fn web_login(
    State(state): State<AppState>,
    jar: CookieJar,
    Json(req): Json<WebAuthRequest>,
) -> Result<(CookieJar, Json<UserRecord>), (StatusCode, String)> {
    let user = state
        .db
        .authenticate_password(&req.email, &req.password)
        .ok_or((StatusCode::UNAUTHORIZED, "Invalid email or password".to_string()))?;
    let token = state
        .db
        .create_session(user.id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok((jar.add(build_session_cookie(token)), Json(user)))
}

pub async fn web_register(
    State(state): State<AppState>,
    jar: CookieJar,
    Json(req): Json<WebAuthRequest>,
) -> Result<(CookieJar, Json<UserRecord>), (StatusCode, String)> {
    if !validate_email(&req.email) {
        return Err((StatusCode::BAD_REQUEST, "Invalid email address".to_string()));
    }
    if req.password.len() < 6 || req.password.len() > 200 {
        return Err((
            StatusCode::BAD_REQUEST,
            "Password must be at least 6 characters".to_string(),
        ));
    }

    let settings = state.db.get_settings();
    let is_first = state.db.user_count() == 0;
    if !is_first {
        match settings.registration_mode.as_str() {
            "closed" => {
                return Err((StatusCode::FORBIDDEN, "Registration is closed".to_string()))
            }
            "key" => {
                if settings.registration_key.is_empty()
                    || !constant_time_eq(&settings.registration_key, &req.reg_key)
                {
                    return Err((
                        StatusCode::FORBIDDEN,
                        "Invalid registration key".to_string(),
                    ));
                }
            }
            _ => {}
        }
    }

    let user = state.db.create_user(&req.email, &req.password).map_err(|e| {
        if e == "exists" {
            (StatusCode::CONFLICT, "Email already registered".to_string())
        } else {
            (StatusCode::INTERNAL_SERVER_ERROR, e)
        }
    })?;
    let token = state
        .db
        .create_session(user.id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok((jar.add(build_session_cookie(token)), Json(user)))
}

pub async fn web_logout(State(state): State<AppState>, jar: CookieJar) -> CookieJar {
    if let Some(c) = jar.get(SESSION_COOKIE) {
        state.db.delete_session(c.value());
    }
    jar.remove(Cookie::from(SESSION_COOKIE))
}

#[derive(Serialize)]
pub struct RerollResponse {
    pub api_key: String,
}

pub async fn web_reroll_key(
    State(state): State<AppState>,
    jar: CookieJar,
) -> Result<Json<RerollResponse>, StatusCode> {
    let user = session_user(&state, &jar).ok_or(StatusCode::UNAUTHORIZED)?;
    let api_key = state
        .db
        .reroll_api_key(user.id)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(RerollResponse { api_key }))
}

#[derive(Deserialize)]
pub struct ListFilesQuery {
    #[serde(default)]
    pub include_deleted: bool,
}

#[derive(Serialize)]
pub struct FileWithUrl {
    #[serde(flatten)]
    pub file: FileRecord,
    pub url: String,
}

pub async fn web_list_files(
    State(state): State<AppState>,
    jar: CookieJar,
    Query(q): Query<ListFilesQuery>,
) -> Result<Json<Vec<FileWithUrl>>, StatusCode> {
    let user = session_user(&state, &jar).ok_or(StatusCode::UNAUTHORIZED)?;
    let settings = state.db.get_settings();
    let files = state
        .db
        .list_user_files(user.id, q.include_deleted, 200)
        .into_iter()
        .map(|file| {
            let url = state.file_url(&settings, &file);
            FileWithUrl { file, url }
        })
        .collect();
    Ok(Json(files))
}

pub async fn web_upload(
    State(state): State<AppState>,
    jar: CookieJar,
    mut multipart: Multipart,
) -> Result<Json<FileWithUrl>, (StatusCode, String)> {
    let user = session_user(&state, &jar)
        .ok_or((StatusCode::UNAUTHORIZED, "Sign in required".to_string()))?;

    while let Ok(Some(field)) = multipart.next_field().await {
        if field.name() == Some("f") || field.name() == Some("file") {
            let orig_name = field.file_name().unwrap_or("upload.bin").to_string();
            let bytes = field
                .bytes()
                .await
                .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
            let (file, url) = state.validate_and_store_upload(&user, &orig_name, &bytes)?;
            return Ok(Json(FileWithUrl { file, url }));
        }
    }
    Err((StatusCode::BAD_REQUEST, "Missing file field".to_string()))
}

pub async fn web_delete_file(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(id): Path<i64>,
) -> StatusCode {
    let Some(user) = session_user(&state, &jar) else {
        return StatusCode::UNAUTHORIZED;
    };
    if state.db.soft_delete_file(id, user.id, user.role == "admin") {
        StatusCode::NO_CONTENT
    } else {
        StatusCode::NOT_FOUND
    }
}

pub async fn web_restore_file(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(id): Path<i64>,
) -> StatusCode {
    let Some(user) = session_user(&state, &jar) else {
        return StatusCode::UNAUTHORIZED;
    };
    if state.db.restore_file(id, user.id, user.role == "admin") {
        StatusCode::NO_CONTENT
    } else {
        StatusCode::NOT_FOUND
    }
}

pub async fn web_purge_file(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(id): Path<i64>,
) -> StatusCode {
    let Some(user) = session_user(&state, &jar) else {
        return StatusCode::UNAUTHORIZED;
    };
    if let Some(file) = state.db.purge_file(id, user.id, user.role == "admin") {
        let _ = std::fs::remove_file(state.disk_path(&file));
        StatusCode::NO_CONTENT
    } else {
        StatusCode::NOT_FOUND
    }
}

// ============================
// Admin Panel API (/web/admin/*)
// ============================

fn require_admin(state: &AppState, jar: &CookieJar) -> Result<UserRecord, StatusCode> {
    let user = session_user(state, jar).ok_or(StatusCode::UNAUTHORIZED)?;
    if user.role != "admin" {
        return Err(StatusCode::FORBIDDEN);
    }
    Ok(user)
}

#[derive(Serialize)]
pub struct AdminOverviewResponse {
    pub settings: ServerSettings,
    pub stats: crate::db::ServerStats,
    pub users: Vec<crate::db::AdminUserSummary>,
}

pub async fn admin_overview(
    State(state): State<AppState>,
    jar: CookieJar,
) -> Result<Json<AdminOverviewResponse>, StatusCode> {
    let _admin = require_admin(&state, &jar)?;
    Ok(Json(AdminOverviewResponse {
        settings: state.db.get_settings(),
        stats: state.db.get_stats(),
        users: state.db.list_admin_users(),
    }))
}

pub async fn admin_save_settings(
    State(state): State<AppState>,
    jar: CookieJar,
    Json(settings): Json<ServerSettings>,
) -> Result<Json<ServerSettings>, (StatusCode, String)> {
    let _admin = require_admin(&state, &jar).map_err(|s| (s, "Admin required".to_string()))?;
    state
        .db
        .save_settings(&settings)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(state.db.get_settings()))
}

#[derive(Deserialize)]
pub struct AdminUpdateUserRequest {
    pub role: Option<String>,
    pub is_banned: Option<bool>,
}

pub async fn admin_update_user(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(target_id): Path<i64>,
    Json(req): Json<AdminUpdateUserRequest>,
) -> Result<StatusCode, (StatusCode, String)> {
    let admin = require_admin(&state, &jar).map_err(|s| (s, "Admin required".to_string()))?;
    if admin.id == target_id && req.is_banned == Some(true) {
        return Err((
            StatusCode::BAD_REQUEST,
            "You cannot ban your own admin account".to_string(),
        ));
    }
    if state
        .db
        .update_user_admin(target_id, req.role.as_deref(), req.is_banned)
    {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err((StatusCode::NOT_FOUND, "User not found".to_string()))
    }
}

// ============================
// Public File Serving (/{slug})
// ============================

#[derive(Deserialize)]
pub struct ServeFileQuery {
    pub raw: Option<String>,
    pub download: Option<String>,
    pub manifest: Option<String>,
}

fn parse_byte_range(header_val: &str, total_len: u64) -> Option<(u64, u64)> {
    let spec = header_val.strip_prefix("bytes=")?;
    let first = spec.split(',').next()?.trim();
    let (start_str, end_str) = first.split_once('-')?;
    if total_len == 0 {
        return None;
    }
    if start_str.is_empty() {
        let suffix: u64 = end_str.parse().ok()?;
        if suffix == 0 {
            return None;
        }
        let start = total_len.saturating_sub(suffix);
        return Some((start, total_len - 1));
    }
    let start: u64 = start_str.parse().ok()?;
    if start >= total_len {
        return None;
    }
    let end = if end_str.is_empty() {
        total_len - 1
    } else {
        end_str.parse::<u64>().ok()?.min(total_len - 1)
    };
    if end < start {
        return None;
    }
    Some((start, end))
}

pub async fn serve_public_file(
    State(state): State<AppState>,
    Path(slug_param): Path<String>,
    Query(q): Query<ServeFileQuery>,
    headers: HeaderMap,
) -> Response {
    let slug = slug_param.split('.').next().unwrap_or("");
    if slug.is_empty() || !slug.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        return (StatusCode::NOT_FOUND, "Not found").into_response();
    }

    let Some(file) = state.db.get_file_by_slug(slug) else {
        return (StatusCode::NOT_FOUND, "File not found").into_response();
    };

    let disk_path = state.disk_path(&file);

    // ZIP archive manifest JSON (?manifest=1)
    if q.manifest.as_deref() == Some("1") {
        if file.extension != "zip" {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "ok": false, "error": "Manifest is only supported for .zip files." })),
            )
                .into_response();
        }
        return match tokio::task::spawn_blocking(move || previews::build_zip_manifest(&disk_path)).await {
            Ok(Ok(manifest)) => Json(manifest).into_response(),
            Ok(Err(err)) => (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "ok": false, "error": err })),
            )
                .into_response(),
            Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        };
    }

    let want_download = q.download.is_some();
    let want_raw = q.raw.is_some() || want_download;

    let accept = headers
        .get(header::ACCEPT)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    let browser_html = accept.contains("text/html") && !want_raw;

    if browser_html {
        state.db.increment_view_count(file.id);
        return Html(previews::render_preview_page(&file)).into_response();
    }

    let Ok(bytes) = tokio::fs::read(&disk_path).await else {
        return (StatusCode::NOT_FOUND, "File missing on disk").into_response();
    };

    if !want_raw {
        state.db.increment_view_count(file.id);
    }

    // Prevent active HTML/SVG XSS when served inline; serve SWF with application/x-shockwave-flash
    let safe_mime = match file.extension.as_str() {
        "html" | "htm" | "svg" | "xml" | "md" => "text/plain; charset=utf-8",
        "swf" => "application/x-shockwave-flash",
        "glb" => "model/gltf-binary",
        "gltf" => "model/gltf+json",
        _ => file.mime_type.as_str(),
    };

    let total_len = bytes.len() as u64;

    // Support HTTP Byte-Range requests (206 Partial Content) for smooth video/audio seeking
    if let Some(range_hdr) = headers.get(header::RANGE).and_then(|v| v.to_str().ok()) {
        if let Some((start, end)) = parse_byte_range(range_hdr, total_len) {
            let slice = bytes[start as usize..=end as usize].to_vec();
            let content_range = format!("bytes {start}-{end}/{total_len}");
            let mut resp = Response::builder()
                .status(StatusCode::PARTIAL_CONTENT)
                .header(header::CONTENT_TYPE, safe_mime)
                .header(header::ACCEPT_RANGES, "bytes")
                .header(header::CONTENT_LENGTH, slice.len())
                .header(header::CONTENT_RANGE, content_range)
                .header("X-Content-Type-Options", "nosniff");
            if want_download {
                let disp = format!(
                    "attachment; filename=\"{}\"",
                    file.original_name.replace('"', "_")
                );
                if let Ok(val) = HeaderValue::from_str(&disp) {
                    resp = resp.header(header::CONTENT_DISPOSITION, val);
                }
            }
            return resp
                .body(Body::from(slice))
                .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response());
        }
        return Response::builder()
            .status(StatusCode::RANGE_NOT_SATISFIABLE)
            .header(header::CONTENT_RANGE, format!("bytes */{total_len}"))
            .body(Body::empty())
            .unwrap_or_else(|_| StatusCode::RANGE_NOT_SATISFIABLE.into_response());
    }

    let mut resp = Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, safe_mime)
        .header(header::ACCEPT_RANGES, "bytes")
        .header(header::CONTENT_LENGTH, total_len)
        .header("X-Content-Type-Options", "nosniff");

    if want_download {
        let disp = format!(
            "attachment; filename=\"{}\"",
            file.original_name.replace('"', "_")
        );
        if let Ok(val) = HeaderValue::from_str(&disp) {
            resp = resp.header(header::CONTENT_DISPOSITION, val);
        }
    }

    resp.body(Body::from(bytes))
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}
