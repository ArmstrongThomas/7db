use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use axum::body::Body;
use axum::extract::{Multipart, Path, Query, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::response::{Html, IntoResponse, Redirect, Response};
use axum::{Form, Json};
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};
use serde::{Deserialize, Serialize};

use crate::db::{
    random_slug, AuditEvent, Database, FileRecord, MailAccountRecord, ServerSettings, UserRecord,
    WebsiteRecord,
};
use crate::previews;
use crate::stalwart::{StalwartClient, StalwartDirectoryAccount, StalwartDomain};
use crate::websites;

pub const SESSION_COOKIE: &str = "7db_session";

#[derive(Clone)]
pub struct AppState {
    pub db: Database,
    pub uploads_dir: PathBuf,
    pub websites_dir: PathBuf,
    pub backups_dir: PathBuf,
}

impl AppState {
    pub fn file_url(&self, settings: &ServerSettings, file: &FileRecord) -> String {
        let base = settings.public_url.trim_end_matches('/');
        format!("{base}/{}.{}", file.slug, file.extension)
    }

    pub fn website_url(&self, settings: &ServerSettings, slug: &str) -> String {
        let base = settings.public_url.trim_end_matches('/');
        format!("{base}/{slug}/")
    }

    pub fn disk_path(&self, file: &FileRecord) -> PathBuf {
        self.uploads_dir
            .join(format!("{}.{}", file.slug, file.extension))
    }

    pub fn website_path(&self, slug: &str) -> PathBuf {
        self.websites_dir.join(slug)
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

/// Sliding-window per-IP rate limiter for auth & registration endpoints (25 requests / 5 minutes).
fn check_auth_rate_limit(headers: &HeaderMap) -> bool {
    static BUCKETS: OnceLock<Mutex<HashMap<String, Vec<Instant>>>> = OnceLock::new();
    let map = BUCKETS.get_or_init(|| Mutex::new(HashMap::new()));
    let client_ip = headers
        .get("cf-connecting-ip")
        .or_else(|| headers.get("x-forwarded-for"))
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.split(',').next())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "local".to_string());

    let now = Instant::now();
    let window = Duration::from_secs(300);
    let max_hits = 25usize;

    let mut guard = map.lock().unwrap();
    if guard.len() > 4096 {
        guard.retain(|_, v| {
            v.retain(|t| now.duration_since(*t) < window);
            !v.is_empty()
        });
    }
    let entry = guard.entry(client_ip).or_default();
    entry.retain(|t| now.duration_since(*t) < window);
    if entry.len() >= max_hits {
        return false;
    }
    entry.push(now);
    true
}

// ============================
// Device / Client API (/api/*)
// ============================

pub async fn api_auth(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<HashMap<String, String>>,
) -> impl IntoResponse {
    if !check_auth_rate_limit(&headers) {
        return "-1".to_string();
    }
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
    headers: HeaderMap,
    Form(form): Form<HashMap<String, String>>,
) -> Response {
    if !check_auth_rate_limit(&headers) {
        return (StatusCode::TOO_MANY_REQUESTS, "-1,rate_limited").into_response();
    }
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

fn session_user(state: &AppState, jar: &CookieJar, headers: &HeaderMap) -> Option<UserRecord> {
    if let Some(auth) = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
    {
        if let Some(token) = auth.strip_prefix("Bearer ").map(str::trim) {
            if !token.is_empty() {
                return state.db.authenticate_api_key(token);
            }
        }
    }
    if let Some(key) = headers.get("x-api-key").and_then(|v| v.to_str().ok()) {
        if !key.trim().is_empty() {
            return state.db.authenticate_api_key(key);
        }
    }
    let cookie = jar.get(SESSION_COOKIE)?;
    state.db.get_user_by_session(cookie.value())
}

fn build_session_cookie(token: String, is_https: bool) -> Cookie<'static> {
    let mut b = Cookie::build((SESSION_COOKIE, token))
        .path("/")
        .http_only(true)
        .same_site(SameSite::Lax);
    if is_https {
        b = b.secure(true);
    }
    b.build()
}

fn request_is_https(settings: &ServerSettings, headers: &HeaderMap) -> bool {
    settings.public_url.starts_with("https://")
        || headers
            .get("x-forwarded-proto")
            .and_then(|v| v.to_str().ok())
            .map(|v| v.eq_ignore_ascii_case("https"))
            .unwrap_or(false)
}

#[derive(Serialize)]
pub struct PublicSettings {
    pub site_name: String,
    pub registration_mode: String,
    pub max_file_size_mb: u64,
    pub allowed_extensions: Vec<String>,
    pub mail_enabled: bool,
    pub webmail_url: String,
}

#[derive(Serialize)]
pub struct MeResponse {
    pub user: Option<UserRecord>,
    pub has_users: bool,
    pub settings: PublicSettings,
}

pub async fn web_me(
    State(state): State<AppState>,
    jar: CookieJar,
    headers: HeaderMap,
) -> Json<MeResponse> {
    let s = state.db.get_settings();
    let user = session_user(&state, &jar, &headers);
    let mail_enabled = s.mail_enabled();
    Json(MeResponse {
        user,
        has_users: state.db.user_count() > 0,
        settings: PublicSettings {
            site_name: s.site_name,
            registration_mode: s.registration_mode,
            max_file_size_mb: s.max_file_size_mb,
            allowed_extensions: s.allowed_extensions,
            mail_enabled,
            webmail_url: s.stalwart_webmail_url,
        },
    })
}

#[derive(Deserialize)]
pub struct UserPrefsRequest {
    pub theme: String,
    pub density: String,
}

pub async fn web_save_prefs(
    State(state): State<AppState>,
    jar: CookieJar,
    headers: HeaderMap,
    Json(req): Json<UserPrefsRequest>,
) -> StatusCode {
    let Some(user) = session_user(&state, &jar, &headers) else {
        return StatusCode::UNAUTHORIZED;
    };
    state.db.update_user_prefs(user.id, &req.theme, &req.density);
    StatusCode::NO_CONTENT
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
    headers: HeaderMap,
    Json(req): Json<WebAuthRequest>,
) -> Result<(CookieJar, Json<UserRecord>), (StatusCode, String)> {
    if !check_auth_rate_limit(&headers) {
        return Err((
            StatusCode::TOO_MANY_REQUESTS,
            "Too many login attempts. Please wait a few minutes.".to_string(),
        ));
    }
    let user = state
        .db
        .authenticate_password(&req.email, &req.password)
        .ok_or((StatusCode::UNAUTHORIZED, "Invalid email or password".to_string()))?;
    let token = state
        .db
        .create_session(user.id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    let settings = state.db.get_settings();
    let is_https = request_is_https(&settings, &headers);
    Ok((jar.add(build_session_cookie(token, is_https)), Json(user)))
}

pub async fn web_register(
    State(state): State<AppState>,
    jar: CookieJar,
    headers: HeaderMap,
    Json(req): Json<WebAuthRequest>,
) -> Result<(CookieJar, Json<UserRecord>), (StatusCode, String)> {
    if !check_auth_rate_limit(&headers) {
        return Err((
            StatusCode::TOO_MANY_REQUESTS,
            "Too many registration attempts. Please wait a few minutes.".to_string(),
        ));
    }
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
    let is_https = request_is_https(&settings, &headers);
    Ok((jar.add(build_session_cookie(token, is_https)), Json(user)))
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
    headers: HeaderMap,
) -> Result<Json<RerollResponse>, StatusCode> {
    let user = session_user(&state, &jar, &headers).ok_or(StatusCode::UNAUTHORIZED)?;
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
    #[serde(default)]
    pub search: String,
    #[serde(rename = "type", default = "default_file_type")]
    pub file_type: String,
    #[serde(default = "default_sort")]
    pub sort: String,
    #[serde(default = "default_page")]
    pub page: u64,
    #[serde(default = "default_limit")]
    pub limit: u64,
}

fn default_file_type() -> String {
    "all".to_string()
}
fn default_sort() -> String {
    "newest".to_string()
}
fn default_page() -> u64 {
    1
}
fn default_limit() -> u64 {
    24
}

#[derive(Serialize)]
pub struct FileWithUrl {
    #[serde(flatten)]
    pub file: FileRecord,
    pub url: String,
    pub raw_url: String,
    pub download_url: String,
}

#[derive(Serialize)]
pub struct PaginatedFilesResponse {
    pub files: Vec<FileWithUrl>,
    pub total: u64,
    pub page: u64,
    pub limit: u64,
    pub total_pages: u64,
}

pub async fn web_list_files(
    State(state): State<AppState>,
    jar: CookieJar,
    headers: HeaderMap,
    Query(q): Query<ListFilesQuery>,
) -> Result<Json<PaginatedFilesResponse>, StatusCode> {
    let user = session_user(&state, &jar, &headers).ok_or(StatusCode::UNAUTHORIZED)?;
    let settings = state.db.get_settings();
    let page = q.page.max(1);
    let limit = q.limit.clamp(6, 100);
    let (records, total) = state.db.query_user_files(
        user.id,
        q.include_deleted,
        &q.search,
        &q.file_type,
        &q.sort,
        page,
        limit,
    );
    let total_pages = ((total + limit - 1) / limit).max(1);
    let files = records
        .into_iter()
        .map(|file| {
            let url = state.file_url(&settings, &file);
            let raw_url = format!("{url}?raw=1");
            let download_url = format!("{url}?download=1");
            FileWithUrl {
                file,
                url,
                raw_url,
                download_url,
            }
        })
        .collect();
    Ok(Json(PaginatedFilesResponse {
        files,
        total,
        page,
        limit,
        total_pages,
    }))
}

pub async fn web_upload(
    State(state): State<AppState>,
    jar: CookieJar,
    headers: HeaderMap,
    mut multipart: Multipart,
) -> Result<Json<FileWithUrl>, (StatusCode, String)> {
    let user = session_user(&state, &jar, &headers)
        .ok_or((StatusCode::UNAUTHORIZED, "Sign in required".to_string()))?;

    while let Ok(Some(field)) = multipart.next_field().await {
        if field.name() == Some("f") || field.name() == Some("file") {
            let orig_name = field.file_name().unwrap_or("upload.bin").to_string();
            let bytes = field
                .bytes()
                .await
                .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
            let (file, url) = state.validate_and_store_upload(&user, &orig_name, &bytes)?;
            let raw_url = format!("{url}?raw=1");
            let download_url = format!("{url}?download=1");
            return Ok(Json(FileWithUrl { file, url, raw_url, download_url }));
        }
    }
    Err((StatusCode::BAD_REQUEST, "Missing file field".to_string()))
}

pub async fn web_delete_file(
    State(state): State<AppState>,
    jar: CookieJar,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> StatusCode {
    let Some(user) = session_user(&state, &jar, &headers) else {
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
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> StatusCode {
    let Some(user) = session_user(&state, &jar, &headers) else {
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
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> StatusCode {
    let Some(user) = session_user(&state, &jar, &headers) else {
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

fn require_admin(
    state: &AppState,
    jar: &CookieJar,
    headers: &HeaderMap,
) -> Result<UserRecord, StatusCode> {
    let user = session_user(state, jar, headers).ok_or(StatusCode::UNAUTHORIZED)?;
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
    pub audit_events: Vec<AuditEvent>,
}

pub async fn admin_check_update(
    State(state): State<AppState>,
    jar: CookieJar,
    headers: HeaderMap,
) -> Result<Json<seven_db_core::UpdateCheckResult>, (StatusCode, String)> {
    let _admin =
        require_admin(&state, &jar, &headers).map_err(|s| (s, "Admin required".to_string()))?;
    let res = seven_db_core::check_github_server_release(
        seven_db_core::DEFAULT_UPDATE_REPO,
        env!("CARGO_PKG_VERSION"),
        None,
    )
    .await
    .map_err(|e| (StatusCode::BAD_GATEWAY, e.to_string()))?;
    Ok(Json(res))
}

pub async fn admin_install_update(
    State(state): State<AppState>,
    jar: CookieJar,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let admin =
        require_admin(&state, &jar, &headers).map_err(|s| (s, "Admin required".to_string()))?;
    let res = seven_db_core::check_github_server_release(
        seven_db_core::DEFAULT_UPDATE_REPO,
        env!("CARGO_PKG_VERSION"),
        None,
    )
    .await
    .map_err(|e| (StatusCode::BAD_GATEWAY, e.to_string()))?;

    let (Some(download_url), Some(asset_name)) = (res.download_url.clone(), res.asset_name.clone())
    else {
        return Err((
            StatusCode::NOT_FOUND,
            "No matching server binary found in the latest GitHub release.".to_string(),
        ));
    };
    if !asset_name.to_ascii_lowercase().starts_with("seven_db_server") {
        return Err((
            StatusCode::BAD_REQUEST,
            format!("Release asset '{asset_name}' is not a server binary."),
        ));
    }

    let bytes = seven_db_core::download_asset_bytes(&download_url, None)
        .await
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Download failed: {e}")))?;

    let current_exe = std::env::current_exe()
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    let staged = current_exe.with_extension("new");
    let backup = current_exe.with_extension("old");

    tokio::fs::write(&staged, &bytes)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("Write failed: {e}")))?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&staged, std::fs::Permissions::from_mode(0o755));
    }

    if backup.exists() {
        let _ = std::fs::remove_file(&backup);
    }
    std::fs::rename(&current_exe, &backup).map_err(|e| {
        let _ = std::fs::remove_file(&staged);
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Failed rotating current binary: {e}"),
        )
    })?;
    if let Err(e) = std::fs::rename(&staged, &current_exe) {
        let _ = std::fs::rename(&backup, &current_exe);
        return Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Failed installing new binary: {e}"),
        ));
    }

    let ver = res.latest_version.clone().unwrap_or_else(|| "latest".into());
    state.db.log_audit(
        Some(&admin.email),
        "server_updated",
        &format!("Installed {asset_name} (v{ver})"),
    );

    // Spawn the newly installed binary with the same args after flushing this HTTP response, then exit
    let args: Vec<String> = std::env::args().skip(1).collect();
    let restart_exe = current_exe.clone();
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(700)).await;
        let _ = std::process::Command::new(&restart_exe).args(&args).spawn();
        std::process::exit(0);
    });

    Ok(Json(serde_json::json!({
        "ok": true,
        "version": ver,
        "asset": asset_name,
        "message": format!("Updated to v{ver}! Server is restarting…")
    })))
}

pub async fn admin_overview(
    State(state): State<AppState>,
    jar: CookieJar,
    headers: HeaderMap,
) -> Result<Json<AdminOverviewResponse>, StatusCode> {
    let _admin = require_admin(&state, &jar, &headers)?;
    Ok(Json(AdminOverviewResponse {
        settings: state.db.get_settings(),
        stats: state.db.get_stats(),
        users: state.db.list_admin_users(),
        audit_events: state.db.list_audit_events(50),
    }))
}

pub async fn admin_save_settings(
    State(state): State<AppState>,
    jar: CookieJar,
    headers: HeaderMap,
    Json(settings): Json<ServerSettings>,
) -> Result<Json<ServerSettings>, (StatusCode, String)> {
    let admin =
        require_admin(&state, &jar, &headers).map_err(|s| (s, "Admin required".to_string()))?;
    state
        .db
        .save_settings(&settings)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    state
        .db
        .log_audit(Some(&admin.email), "admin_settings_saved", "Updated server settings");
    Ok(Json(state.db.get_settings()))
}

// ============================
// Markdown Create & Edit API
// ============================

#[derive(Deserialize)]
pub struct CreateMarkdownRequest {
    pub filename: String,
    pub content: String,
}

pub async fn web_create_markdown(
    State(state): State<AppState>,
    jar: CookieJar,
    headers: HeaderMap,
    Json(req): Json<CreateMarkdownRequest>,
) -> Result<Json<FileWithUrl>, (StatusCode, String)> {
    let user = session_user(&state, &jar, &headers)
        .ok_or((StatusCode::UNAUTHORIZED, "Sign in required".to_string()))?;
    if req.content.len() > 1024 * 1024 {
        return Err((
            StatusCode::PAYLOAD_TOO_LARGE,
            "Markdown document exceeds 1 MiB limit".to_string(),
        ));
    }
    let mut name = req.filename.trim().to_string();
    if name.is_empty() {
        name = "untitled.md".to_string();
    } else if !name.to_ascii_lowercase().ends_with(".md") {
        name.push_str(".md");
    }
    let (file, url) = state.validate_and_store_upload(&user, &name, req.content.as_bytes())?;
    state.db.log_audit(
        Some(&user.email),
        "markdown_created",
        &format!("{} ({})", file.original_name, file.slug),
    );
    let raw_url = format!("{url}?raw=1");
    let download_url = format!("{url}?download=1");
    Ok(Json(FileWithUrl { file, url, raw_url, download_url }))
}

#[derive(Serialize)]
pub struct MarkdownDocResponse {
    pub id: i64,
    pub original_name: String,
    pub slug: String,
    pub url: String,
    pub content: String,
}

pub async fn web_get_markdown(
    State(state): State<AppState>,
    jar: CookieJar,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Result<Json<MarkdownDocResponse>, (StatusCode, String)> {
    let user = session_user(&state, &jar, &headers)
        .ok_or((StatusCode::UNAUTHORIZED, "Sign in required".to_string()))?;
    let file = state
        .db
        .get_file_by_id(id)
        .ok_or((StatusCode::NOT_FOUND, "File not found".to_string()))?;
    if file.user_id != user.id && user.role != "admin" {
        return Err((StatusCode::FORBIDDEN, "Not authorized".to_string()));
    }
    if file.extension != "md" {
        return Err((StatusCode::BAD_REQUEST, "File is not a Markdown document".to_string()));
    }
    let content = tokio::fs::read_to_string(state.disk_path(&file))
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    let settings = state.db.get_settings();
    let url = state.file_url(&settings, &file);
    Ok(Json(MarkdownDocResponse {
        id: file.id,
        original_name: file.original_name,
        slug: file.slug,
        url,
        content,
    }))
}

#[derive(Deserialize)]
pub struct UpdateMarkdownRequest {
    pub content: String,
}

pub async fn web_update_markdown(
    State(state): State<AppState>,
    jar: CookieJar,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(req): Json<UpdateMarkdownRequest>,
) -> Result<StatusCode, (StatusCode, String)> {
    let user = session_user(&state, &jar, &headers)
        .ok_or((StatusCode::UNAUTHORIZED, "Sign in required".to_string()))?;
    if req.content.len() > 1024 * 1024 {
        return Err((
            StatusCode::PAYLOAD_TOO_LARGE,
            "Markdown document exceeds 1 MiB limit".to_string(),
        ));
    }
    let file = state
        .db
        .get_file_by_id(id)
        .ok_or((StatusCode::NOT_FOUND, "File not found".to_string()))?;
    if file.user_id != user.id && user.role != "admin" {
        return Err((StatusCode::FORBIDDEN, "Not authorized".to_string()));
    }
    if file.extension != "md" {
        return Err((StatusCode::BAD_REQUEST, "Not a Markdown file".to_string()));
    }

    let disk = state.disk_path(&file);
    // Keep a private revision backup before overwriting
    if let Ok(prev) = tokio::fs::read(&disk).await {
        let _ = std::fs::create_dir_all(&state.backups_dir);
        let ts = chrono::Utc::now().timestamp();
        let backup = state
            .backups_dir
            .join(format!("{}_{}_{}.md.bak", file.id, file.slug, ts));
        let _ = tokio::fs::write(backup, prev).await;
    }

    tokio::fs::write(&disk, req.content.as_bytes())
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    state.db.update_file_size(file.id, req.content.len() as i64);
    state
        .db
        .log_audit(Some(&user.email), "markdown_edited", &file.original_name);
    Ok(StatusCode::NO_CONTENT)
}

pub async fn web_get_text(
    State(state): State<AppState>,
    jar: CookieJar,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Result<Json<MarkdownDocResponse>, (StatusCode, String)> {
    let user = session_user(&state, &jar, &headers)
        .ok_or((StatusCode::UNAUTHORIZED, "Sign in required".to_string()))?;
    let file = state
        .db
        .get_file_by_id(id)
        .ok_or((StatusCode::NOT_FOUND, "File not found".to_string()))?;
    if file.user_id != user.id && user.role != "admin" {
        return Err((StatusCode::FORBIDDEN, "Not authorized".to_string()));
    }
    if file.extension != "md" && !previews::is_code_or_text_ext(&file.extension) {
        return Err((
            StatusCode::BAD_REQUEST,
            "File is not an editable text document".to_string(),
        ));
    }
    let content = tokio::fs::read_to_string(state.disk_path(&file))
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    let settings = state.db.get_settings();
    let url = state.file_url(&settings, &file);
    Ok(Json(MarkdownDocResponse {
        id: file.id,
        original_name: file.original_name,
        slug: file.slug,
        url,
        content,
    }))
}

pub async fn web_update_text(
    State(state): State<AppState>,
    jar: CookieJar,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(req): Json<UpdateMarkdownRequest>,
) -> Result<StatusCode, (StatusCode, String)> {
    let user = session_user(&state, &jar, &headers)
        .ok_or((StatusCode::UNAUTHORIZED, "Sign in required".to_string()))?;
    if req.content.len() > 2 * 1024 * 1024 {
        return Err((
            StatusCode::PAYLOAD_TOO_LARGE,
            "Text document exceeds 2 MiB limit".to_string(),
        ));
    }
    let file = state
        .db
        .get_file_by_id(id)
        .ok_or((StatusCode::NOT_FOUND, "File not found".to_string()))?;
    if file.user_id != user.id && user.role != "admin" {
        return Err((StatusCode::FORBIDDEN, "Not authorized".to_string()));
    }
    if file.extension != "md" && !previews::is_code_or_text_ext(&file.extension) {
        return Err((
            StatusCode::BAD_REQUEST,
            "File is not an editable text document".to_string(),
        ));
    }

    let disk = state.disk_path(&file);
    if let Ok(prev) = tokio::fs::read(&disk).await {
        let _ = std::fs::create_dir_all(&state.backups_dir);
        let ts = chrono::Utc::now().timestamp();
        let backup = state
            .backups_dir
            .join(format!("{}_{}_{}.{}.bak", file.id, file.slug, ts, file.extension));
        let _ = tokio::fs::write(backup, prev).await;
    }

    tokio::fs::write(&disk, req.content.as_bytes())
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    state.db.update_file_size(file.id, req.content.len() as i64);
    state
        .db
        .log_audit(Some(&user.email), "text_edited", &file.original_name);
    Ok(StatusCode::NO_CONTENT)
}

// ============================
// Hosted Websites API
// ============================

#[derive(Serialize)]
pub struct WebsiteWithUrl {
    #[serde(flatten)]
    pub site: WebsiteRecord,
    pub url: String,
}

pub async fn web_list_websites(
    State(state): State<AppState>,
    jar: CookieJar,
    headers: HeaderMap,
) -> Result<Json<Vec<WebsiteWithUrl>>, StatusCode> {
    let user = session_user(&state, &jar, &headers).ok_or(StatusCode::UNAUTHORIZED)?;
    let settings = state.db.get_settings();
    let sites = state
        .db
        .list_user_websites(user.id)
        .into_iter()
        .map(|site| {
            let url = state.website_url(&settings, &site.slug);
            WebsiteWithUrl { site, url }
        })
        .collect();
    Ok(Json(sites))
}

pub async fn web_publish_website(
    State(state): State<AppState>,
    jar: CookieJar,
    headers: HeaderMap,
    mut multipart: Multipart,
) -> Result<Json<WebsiteWithUrl>, (StatusCode, String)> {
    let user = session_user(&state, &jar, &headers)
        .ok_or((StatusCode::UNAUTHORIZED, "Sign in required".to_string()))?;

    let mut requested_slug = String::new();
    let mut title = String::new();
    let mut zip_bytes: Option<Vec<u8>> = None;

    while let Ok(Some(field)) = multipart.next_field().await {
        let name = field.name().unwrap_or("").to_string();
        if name == "slug" {
            requested_slug = field.text().await.unwrap_or_default();
        } else if name == "title" {
            title = field.text().await.unwrap_or_default();
        } else if name == "zip" || name == "file" {
            zip_bytes = Some(
                field
                    .bytes()
                    .await
                    .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?
                    .to_vec(),
            );
        }
    }

    let bytes = zip_bytes.ok_or((StatusCode::BAD_REQUEST, "Missing ZIP package".to_string()))?;
    let slug = if requested_slug.trim().is_empty() {
        format!("site-{}", random_slug(6))
    } else {
        websites::validate_site_slug(&requested_slug).map_err(|e| (StatusCode::BAD_REQUEST, e))?
    };

    if let Some(existing) = state.db.get_website_by_slug(&slug) {
        if existing.user_id != user.id && user.role != "admin" {
            return Err((
                StatusCode::CONFLICT,
                "That website name is already taken.".to_string(),
            ));
        }
    }

    let allow_php = state.db.get_settings().website_php_enabled;
    let target_dir = state.website_path(&slug);
    let (file_count, total_bytes) = tokio::task::spawn_blocking(move || {
        websites::extract_website_zip(&bytes, &target_dir, allow_php)
    })
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
    .map_err(|e| (StatusCode::BAD_REQUEST, e))?;

    let display_title = if title.trim().is_empty() {
        slug.clone()
    } else {
        title.trim().to_string()
    };
    let site = state
        .db
        .upsert_website(user.id, &slug, &display_title, file_count, total_bytes)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    state
        .db
        .log_audit(Some(&user.email), "website_published", &slug);
    let settings = state.db.get_settings();
    let url = state.website_url(&settings, &site.slug);
    Ok(Json(WebsiteWithUrl { site, url }))
}

#[derive(Deserialize)]
pub struct RenameWebsiteRequest {
    pub new_slug: String,
}

pub async fn web_rename_website(
    State(state): State<AppState>,
    jar: CookieJar,
    headers: HeaderMap,
    Path(old_slug): Path<String>,
    Json(req): Json<RenameWebsiteRequest>,
) -> Result<Json<WebsiteWithUrl>, (StatusCode, String)> {
    let user = session_user(&state, &jar, &headers)
        .ok_or((StatusCode::UNAUTHORIZED, "Sign in required".to_string()))?;
    let existing = state
        .db
        .get_website_by_slug(&old_slug)
        .ok_or((StatusCode::NOT_FOUND, "Website not found".to_string()))?;
    if existing.user_id != user.id && user.role != "admin" {
        return Err((StatusCode::FORBIDDEN, "Not authorized".to_string()));
    }
    let new_slug =
        websites::validate_site_slug(&req.new_slug).map_err(|e| (StatusCode::BAD_REQUEST, e))?;
    if state.db.get_website_by_slug(&new_slug).is_some() {
        return Err((StatusCode::CONFLICT, "Target name already exists".to_string()));
    }

    let old_dir = state.website_path(&old_slug);
    let new_dir = state.website_path(&new_slug);
    if old_dir.exists() {
        std::fs::rename(&old_dir, &new_dir)
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    }
    state
        .db
        .rename_website(&old_slug, &new_slug)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    state.db.log_audit(
        Some(&user.email),
        "website_renamed",
        &format!("{old_slug} -> {new_slug}"),
    );

    let site = state
        .db
        .get_website_by_slug(&new_slug)
        .ok_or((StatusCode::INTERNAL_SERVER_ERROR, "Rename failed".to_string()))?;
    let settings = state.db.get_settings();
    let url = state.website_url(&settings, &site.slug);
    Ok(Json(WebsiteWithUrl { site, url }))
}

pub async fn web_delete_website(
    State(state): State<AppState>,
    jar: CookieJar,
    headers: HeaderMap,
    Path(slug): Path<String>,
) -> StatusCode {
    let Some(user) = session_user(&state, &jar, &headers) else {
        return StatusCode::UNAUTHORIZED;
    };
    if state.db.delete_website(&slug, user.id, user.role == "admin") {
        let _ = std::fs::remove_dir_all(state.website_path(&slug));
        state
            .db
            .log_audit(Some(&user.email), "website_deleted", &slug);
        StatusCode::NO_CONTENT
    } else {
        StatusCode::NOT_FOUND
    }
}

pub async fn web_download_website(
    State(state): State<AppState>,
    jar: CookieJar,
    headers: HeaderMap,
    Path(slug): Path<String>,
) -> Response {
    let Some(user) = session_user(&state, &jar, &headers) else {
        return (StatusCode::UNAUTHORIZED, "Sign in required").into_response();
    };
    let Some(site) = state.db.get_website_by_slug(&slug) else {
        return (StatusCode::NOT_FOUND, "Website not found").into_response();
    };
    if site.user_id != user.id && user.role != "admin" {
        return (StatusCode::FORBIDDEN, "Not authorized").into_response();
    }
    let site_dir = state.website_path(&slug);
    match tokio::task::spawn_blocking(move || websites::pack_website_zip(&site_dir)).await {
        Ok(Ok(zip_bytes)) => {
            let disp = format!("attachment; filename=\"{}.zip\"", site.slug);
            let mut builder = Response::builder()
                .status(StatusCode::OK)
                .header(header::CONTENT_TYPE, "application/zip")
                .header(header::CONTENT_LENGTH, zip_bytes.len());
            if let Ok(val) = HeaderValue::from_str(&disp) {
                builder = builder.header(header::CONTENT_DISPOSITION, val);
            }
            builder
                .body(Body::from(zip_bytes))
                .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
        }
        Ok(Err(err)) => (StatusCode::BAD_REQUEST, err).into_response(),
        Err(err) => (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()).into_response(),
    }
}

pub async fn serve_website_root(
    State(state): State<AppState>,
    Path(slug): Path<String>,
    method: axum::http::Method,
    uri: axum::http::Uri,
    headers: HeaderMap,
    body: axum::body::Bytes,
) -> Response {
    if state.db.get_website_by_slug(&slug).is_none() {
        return (StatusCode::NOT_FOUND, "Website not found").into_response();
    }
    let settings = state.db.get_settings();
    let site_dir = state.website_path(&slug);
    let ctx = websites::WebsiteRequestContext {
        method,
        uri,
        headers,
        body: body.to_vec(),
    };
    tokio::task::spawn_blocking(move || {
        websites::serve_site_asset(
            &site_dir,
            "",
            settings.website_php_enabled,
            &settings.website_php_bin,
            &ctx,
        )
    })
    .await
    .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

pub async fn serve_website_asset(
    State(state): State<AppState>,
    Path((slug, asset_path)): Path<(String, String)>,
    method: axum::http::Method,
    uri: axum::http::Uri,
    headers: HeaderMap,
    body: axum::body::Bytes,
) -> Response {
    if state.db.get_website_by_slug(&slug).is_none() {
        return (StatusCode::NOT_FOUND, "Website not found").into_response();
    }
    let settings = state.db.get_settings();
    let site_dir = state.website_path(&slug);
    let ctx = websites::WebsiteRequestContext {
        method,
        uri,
        headers,
        body: body.to_vec(),
    };
    tokio::task::spawn_blocking(move || {
        websites::serve_site_asset(
            &site_dir,
            &asset_path,
            settings.website_php_enabled,
            &settings.website_php_bin,
            &ctx,
        )
    })
    .await
    .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

// ============================
// Stalwart Mail Management API
// ============================

#[derive(Serialize)]
pub struct MailOverviewResponse {
    pub enabled: bool,
    pub webmail_url: String,
    pub domains: Vec<StalwartDomain>,
    pub mailboxes: Vec<MailAccountRecord>,
}

pub async fn web_mail_overview(
    State(state): State<AppState>,
    jar: CookieJar,
    headers: HeaderMap,
) -> Result<Json<MailOverviewResponse>, (StatusCode, String)> {
    let user = session_user(&state, &jar, &headers)
        .ok_or((StatusCode::UNAUTHORIZED, "Sign in required".to_string()))?;
    let settings = state.db.get_settings();
    if !settings.mail_enabled() {
        return Ok(Json(MailOverviewResponse {
            enabled: false,
            webmail_url: String::new(),
            domains: Vec::new(),
            mailboxes: Vec::new(),
        }));
    }
    let domains = match StalwartClient::from_settings(&settings) {
        Ok(client) => client.list_domains().await.unwrap_or_default(),
        Err(_) => Vec::new(),
    };
    let mailboxes = state.db.list_mail_accounts_for_owner(&user.email);
    Ok(Json(MailOverviewResponse {
        enabled: true,
        webmail_url: settings.stalwart_webmail_url,
        domains,
        mailboxes,
    }))
}

#[derive(Deserialize)]
pub struct CreateMailRequest {
    pub local_part: String,
    pub domain: String,
    #[serde(default)]
    pub display_name: String,
    pub password: String,
}

pub async fn web_mail_create(
    State(state): State<AppState>,
    jar: CookieJar,
    headers: HeaderMap,
    Json(req): Json<CreateMailRequest>,
) -> Result<Json<MailAccountRecord>, (StatusCode, String)> {
    let user = session_user(&state, &jar, &headers)
        .ok_or((StatusCode::UNAUTHORIZED, "Sign in required".to_string()))?;
    let local = req.local_part.trim().to_ascii_lowercase();
    let domain = req.domain.trim().to_ascii_lowercase();
    if local.is_empty()
        || !local
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
    {
        return Err((StatusCode::BAD_REQUEST, "Invalid mailbox name".to_string()));
    }
    if req.password.len() < 8 {
        return Err((
            StatusCode::BAD_REQUEST,
            "Mailbox password must be at least 8 characters".to_string(),
        ));
    }

    let settings = state.db.get_settings();
    let client =
        StalwartClient::from_settings(&settings).map_err(|e| (StatusCode::BAD_REQUEST, e))?;
    // Enforce that requested domain is in the server's active non-excluded domain list
    let allowed_domains = client
        .list_domains()
        .await
        .map_err(|e| (StatusCode::BAD_GATEWAY, e))?;
    if !allowed_domains
        .iter()
        .any(|d| d.name.eq_ignore_ascii_case(&domain))
    {
        return Err((
            StatusCode::FORBIDDEN,
            "Selected mail domain is not available.".to_string(),
        ));
    }
    let email = format!("{local}@{domain}");
    let display = if req.display_name.trim().is_empty() {
        local.clone()
    } else {
        req.display_name.trim().to_string()
    };
    let stalwart_id = client
        .create_account(&email, &display, &req.password)
        .await
        .map_err(|e| (StatusCode::BAD_GATEWAY, e))?;

    let rec = state
        .db
        .upsert_mail_account(
            &stalwart_id,
            &email,
            &local,
            &domain,
            Some(&display),
            Some(&user.email),
            Some(&user.email),
        )
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    state
        .db
        .log_audit(Some(&user.email), "mail_created", &email);
    Ok(Json(rec))
}

#[derive(Deserialize)]
pub struct UpdateMailRequest {
    pub display_name: Option<String>,
    pub password: Option<String>,
}

pub async fn web_mail_update(
    State(state): State<AppState>,
    jar: CookieJar,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(req): Json<UpdateMailRequest>,
) -> Result<StatusCode, (StatusCode, String)> {
    let user = session_user(&state, &jar, &headers)
        .ok_or((StatusCode::UNAUTHORIZED, "Sign in required".to_string()))?;
    let rec = state
        .db
        .get_mail_account_by_id(id)
        .ok_or((StatusCode::NOT_FOUND, "Mailbox not found".to_string()))?;
    let is_owner = rec
        .owner_email
        .as_deref()
        .map(|o| o.eq_ignore_ascii_case(&user.email))
        .unwrap_or(false);
    if !is_owner && user.role != "admin" {
        return Err((StatusCode::FORBIDDEN, "Not authorized".to_string()));
    }

    let settings = state.db.get_settings();
    let client =
        StalwartClient::from_settings(&settings).map_err(|e| (StatusCode::BAD_REQUEST, e))?;

    if let Some(name) = req.display_name.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        client
            .update_display_name(&rec.stalwart_account_id, name)
            .await
            .map_err(|e| (StatusCode::BAD_GATEWAY, e))?;
        state.db.update_mail_display_name(rec.id, name);
    }
    if let Some(pw) = req.password.as_deref().filter(|s| !s.is_empty()) {
        if pw.len() < 8 {
            return Err((
                StatusCode::BAD_REQUEST,
                "Password must be at least 8 characters".to_string(),
            ));
        }
        client
            .update_password(&rec.stalwart_account_id, pw)
            .await
            .map_err(|e| (StatusCode::BAD_GATEWAY, e))?;
        state
            .db
            .log_audit(Some(&user.email), "mail_password_changed", &rec.email);
    }
    Ok(StatusCode::NO_CONTENT)
}

pub async fn web_mail_delete(
    State(state): State<AppState>,
    jar: CookieJar,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Result<StatusCode, (StatusCode, String)> {
    let user = session_user(&state, &jar, &headers)
        .ok_or((StatusCode::UNAUTHORIZED, "Sign in required".to_string()))?;
    let rec = state
        .db
        .get_mail_account_by_id(id)
        .ok_or((StatusCode::NOT_FOUND, "Mailbox not found".to_string()))?;
    let is_owner = rec
        .owner_email
        .as_deref()
        .map(|o| o.eq_ignore_ascii_case(&user.email))
        .unwrap_or(false);
    if !is_owner && user.role != "admin" {
        return Err((StatusCode::FORBIDDEN, "Not authorized".to_string()));
    }

    let settings = state.db.get_settings();
    let client =
        StalwartClient::from_settings(&settings).map_err(|e| (StatusCode::BAD_REQUEST, e))?;
    client
        .delete_account(&rec.stalwart_account_id)
        .await
        .map_err(|e| (StatusCode::BAD_GATEWAY, e))?;
    state.db.mark_mail_deleted(rec.id);
    state
        .db
        .log_audit(Some(&user.email), "mail_deleted", &rec.email);
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Serialize)]
pub struct AdminMailDirectoryResponse {
    pub enabled: bool,
    pub directory: Vec<StalwartDirectoryAccount>,
    pub tracked: Vec<MailAccountRecord>,
}

pub async fn admin_mail_directory(
    State(state): State<AppState>,
    jar: CookieJar,
    headers: HeaderMap,
) -> Result<Json<AdminMailDirectoryResponse>, (StatusCode, String)> {
    let _admin =
        require_admin(&state, &jar, &headers).map_err(|s| (s, "Admin required".to_string()))?;
    let settings = state.db.get_settings();
    if !settings.mail_enabled() {
        return Ok(Json(AdminMailDirectoryResponse {
            enabled: false,
            directory: Vec::new(),
            tracked: Vec::new(),
        }));
    }
    let directory = match StalwartClient::from_settings(&settings) {
        Ok(c) => c.list_directory_accounts().await.unwrap_or_default(),
        Err(_) => Vec::new(),
    };
    let tracked = state.db.list_all_mail_accounts();
    Ok(Json(AdminMailDirectoryResponse {
        enabled: true,
        directory,
        tracked,
    }))
}

#[derive(Deserialize)]
pub struct AdminAssignMailRequest {
    pub stalwart_account_id: String,
    pub email: String,
    #[serde(default)]
    pub display_name: String,
    pub owner_email: Option<String>,
}

pub async fn admin_assign_mail(
    State(state): State<AppState>,
    jar: CookieJar,
    headers: HeaderMap,
    Json(req): Json<AdminAssignMailRequest>,
) -> Result<Json<MailAccountRecord>, (StatusCode, String)> {
    let admin =
        require_admin(&state, &jar, &headers).map_err(|s| (s, "Admin required".to_string()))?;
    let owner = req
        .owner_email
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    if let Some(o) = owner {
        if state.db.get_user_by_email(o).is_none() {
            return Err((StatusCode::BAD_REQUEST, format!("User '{o}' not found")));
        }
    }
    let (local, domain) = req.email.split_once('@').unwrap_or((&req.email, ""));
    let display = (!req.display_name.trim().is_empty()).then_some(req.display_name.trim());
    let rec = state
        .db
        .upsert_mail_account(
            &req.stalwart_account_id,
            &req.email,
            local,
            domain,
            display,
            owner,
            None,
        )
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    state.db.log_audit(
        Some(&admin.email),
        "mail_owner_assigned",
        &format!("{} -> {}", req.email, owner.unwrap_or("(unassigned)")),
    );
    Ok(Json(rec))
}

#[derive(Deserialize)]
pub struct AdminUpdateUserRequest {
    pub role: Option<String>,
    pub is_banned: Option<bool>,
}

pub async fn admin_update_user(
    State(state): State<AppState>,
    jar: CookieJar,
    headers: HeaderMap,
    Path(target_id): Path<i64>,
    Json(req): Json<AdminUpdateUserRequest>,
) -> Result<StatusCode, (StatusCode, String)> {
    let admin =
        require_admin(&state, &jar, &headers).map_err(|s| (s, "Admin required".to_string()))?;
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
    pub embed: Option<String>,
    pub view: Option<String>,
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
    jar: CookieJar,
    Path(slug_param): Path<String>,
    Query(q): Query<ServeFileQuery>,
    headers: HeaderMap,
) -> Response {
    let slug = slug_param.split('.').next().unwrap_or("");
    if slug.is_empty() || !slug.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        return (StatusCode::NOT_FOUND, "Not found").into_response();
    }

    let Some(file) = state.db.get_file_by_slug(slug) else {
        // Bare website URLs redirect to /{slug}/ when a hosted website exists
        if !slug_param.contains('.') && state.db.get_website_by_slug(slug).is_some() {
            return Redirect::temporary(&format!("/{slug}/")).into_response();
        }
        return (StatusCode::NOT_FOUND, "File not found").into_response();
    };

    let disk_path = state.disk_path(&file);

    // Archive manifest JSON (?manifest=1) for .zip and .7z
    if q.manifest.as_deref() == Some("1") {
        if !matches!(file.extension.as_str(), "zip" | "7z") {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "ok": false, "error": "Manifest is only supported for .zip and .7z archives." })),
            )
                .into_response();
        }
        let ext = file.extension.clone();
        return match tokio::task::spawn_blocking(move || previews::build_archive_manifest(&disk_path, &ext)).await {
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
    let embed = q.embed.as_deref() == Some("1");
    let settings = state.db.get_settings();
    let is_html = matches!(file.extension.as_str(), "html" | "htm");

    let accept = headers
        .get(header::ACCEPT)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    let sec_fetch_dest = headers
        .get("sec-fetch-dest")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    let sec_fetch_site = headers
        .get("sec-fetch-site")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    let ua = headers
        .get(header::USER_AGENT)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_ascii_lowercase();
    let is_swf = file.extension == "swf";
    // Chromeless Ruffle player when an SWF is embedded in an external iframe (or ?view=chromeless)
    let swf_chromeless = is_swf
        && ((sec_fetch_dest == "iframe" && !embed)
            || (sec_fetch_site == "cross-site" && sec_fetch_dest == "iframe")
            || q.view.as_deref() == Some("chromeless"));
    // Sitewide hotlink / embed detection: non-document/non-iframe fetches (<img>, <video>, <audio>,
    // <object>, <embed>, fetch/XHR) and social unfurl bots get raw bytes directly.
    let is_hotlink_dest = !sec_fetch_dest.is_empty()
        && sec_fetch_dest != "document"
        && sec_fetch_dest != "iframe";
    let is_embed_bot = !is_swf
        && (ua.contains("discordbot")
            || ua.contains("twitterbot")
            || ua.contains("slackbot")
            || ua.contains("telegrambot")
            || ua.contains("whatsapp")
            || ua.contains("facebookexternalhit"));
    let browser_html =
        (accept.contains("text/html") || swf_chromeless)
            && !want_raw
            && !is_hotlink_dest
            && !is_embed_bot;

    // If allow_inline_html is enabled, serve flat .html/.htm uploads directly as webpages
    // unless ?embed=1 or ?view=source was explicitly requested.
    if browser_html && is_html && settings.allow_inline_html && !embed && q.view.as_deref() != Some("source") {
        let Ok(bytes) = tokio::fs::read(&disk_path).await else {
            return (StatusCode::NOT_FOUND, "File missing on disk").into_response();
        };
        state.db.increment_view_count(file.id);
        return Response::builder()
            .status(StatusCode::OK)
            .header(header::CONTENT_TYPE, "text/html; charset=utf-8")
            .header("X-Content-Type-Options", "nosniff")
            .body(Body::from(bytes))
            .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response());
    }

    if browser_html {
        state.db.increment_view_count(file.id);
        let can_edit = session_user(&state, &jar, &headers)
            .map(|u| u.id == file.user_id || u.role == "admin")
            .unwrap_or(false);
        return Html(previews::render_preview_page(
            &file,
            embed,
            swf_chromeless,
            can_edit,
            settings.allow_inline_html,
        ))
        .into_response();
    }

    let Ok(bytes) = tokio::fs::read(&disk_path).await else {
        return (StatusCode::NOT_FOUND, "File missing on disk").into_response();
    };

    if !want_raw {
        state.db.increment_view_count(file.id);
    }

    // Serve HTML as text/html when requested raw (sandboxed via CSP if allow_inline_html is off),
    // and prevent active SVG/XML XSS by serving as text/plain.
    let safe_mime = match file.extension.as_str() {
        "html" | "htm" => {
            if want_download {
                "application/octet-stream"
            } else {
                "text/html; charset=utf-8"
            }
        }
        "svg" | "xml" | "md" => "text/plain; charset=utf-8",
        "swf" => "application/x-shockwave-flash",
        "glb" => "model/gltf-binary",
        "gltf" => "model/gltf+json",
        _ => file.mime_type.as_str(),
    };
    let sandbox_csp = is_html && !settings.allow_inline_html && !want_download;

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

    let is_editable = file.extension == "md" || previews::is_code_or_text_ext(&file.extension);
    let cache_ctrl = if is_editable || want_download {
        "no-cache"
    } else {
        "public, max-age=604800"
    };

    let mut resp = Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, safe_mime)
        .header(header::ACCEPT_RANGES, "bytes")
        .header(header::CONTENT_LENGTH, total_len)
        .header(header::CACHE_CONTROL, cache_ctrl)
        .header("X-Content-Type-Options", "nosniff");

    if sandbox_csp {
        resp = resp.header("Content-Security-Policy", "sandbox allow-scripts");
    }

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
