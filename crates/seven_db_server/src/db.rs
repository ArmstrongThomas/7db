use std::collections::HashSet;
use std::path::Path;
use std::sync::{Arc, Mutex};

use argon2::password_hash::SaltString;
use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use chrono::Utc;
use rand::rngs::OsRng;
use rand::Rng;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ServerSettings {
    pub site_name: String,
    pub public_url: String,
    pub registration_mode: String, // "open" | "key" | "closed"
    pub registration_key: String,
    pub max_file_size_mb: u64,
    pub slug_length: usize,
    pub retention_days: u64,
    pub allowed_extensions: Vec<String>,
    // Optional Stalwart JMAP mail provisioning
    pub stalwart_api_url: String,
    pub stalwart_api_token: String,
    pub stalwart_webmail_url: String,
    pub stalwart_excluded_domains: Vec<String>,
    // Optional PHP execution for hosted websites
    pub website_php_enabled: bool,
    pub website_php_bin: String,
    // Safeguard: render uploaded .html/.htm directly as webpages (off by default for public multi-user hosts)
    pub allow_inline_html: bool,
}

impl Default for ServerSettings {
    fn default() -> Self {
        Self {
            site_name: "7DataBin".to_string(),
            public_url: "http://localhost:8080".to_string(),
            registration_mode: "open".to_string(),
            registration_key: String::new(),
            max_file_size_mb: 100,
            slug_length: 6,
            retention_days: 30,
            allowed_extensions: default_extensions(),
            stalwart_api_url: String::new(),
            stalwart_api_token: String::new(),
            stalwart_webmail_url: String::new(),
            stalwart_excluded_domains: Vec::new(),
            website_php_enabled: false,
            website_php_bin: "php-cgi".to_string(),
            allow_inline_html: false,
        }
    }
}

impl ServerSettings {
    pub fn mail_enabled(&self) -> bool {
        !self.stalwart_api_url.trim().is_empty() && !self.stalwart_api_token.trim().is_empty()
    }
}

pub fn default_extensions() -> Vec<String> {
    [
        "png", "jpg", "jpeg", "gif", "webp", "svg", "bmp", "ico", // images
        "mp4", "webm", "mov", "mkv", // video
        "mp3", "wav", "ogg", "flac", "m4a", // audio
        "txt", "md", "pdf", "json", "csv", "log", "xml", "yaml", "yml", // docs/text
        "zip", "tar", "gz", "7z", "rar", // archives
        "glb", "gltf", "obj", "stl", "ply", // 3D models
        "swf", // Flash (Ruffle)
    ]
    .into_iter()
    .map(String::from)
    .collect()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserRecord {
    pub id: i64,
    pub email: String,
    pub api_key: String,
    pub role: String, // "admin" | "user"
    pub is_banned: bool,
    pub theme: String,
    pub density: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileRecord {
    pub id: i64,
    pub user_id: i64,
    pub slug: String,
    pub extension: String,
    pub original_name: String,
    pub mime_type: String,
    pub size_bytes: i64,
    pub view_count: i64,
    pub created_at: String,
    pub deleted_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebsiteRecord {
    pub id: i64,
    pub user_id: i64,
    pub slug: String,
    pub title: String,
    pub file_count: i64,
    pub total_bytes: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MailAccountRecord {
    pub id: i64,
    pub stalwart_account_id: String,
    pub email: String,
    pub local_part: String,
    pub domain_name: String,
    pub display_name: Option<String>,
    pub owner_email: Option<String>,
    pub created_by_email: Option<String>,
    pub status: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditEvent {
    pub id: i64,
    pub actor_email: Option<String>,
    pub action: String,
    pub detail: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ServerStats {
    pub total_users: i64,
    pub active_files: i64,
    pub deleted_files: i64,
    pub total_websites: i64,
    pub total_mailboxes: i64,
    pub total_bytes: i64,
    pub total_views: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct AdminUserSummary {
    pub id: i64,
    pub email: String,
    pub role: String,
    pub is_banned: bool,
    pub created_at: String,
    pub file_count: i64,
    pub total_bytes: i64,
}

#[derive(Clone)]
pub struct Database {
    conn: Arc<Mutex<Connection>>,
}

impl Database {
    pub fn open(path: &Path, default_public_url: &str) -> Result<Self, rusqlite::Error> {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let conn = Connection::open(path)?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "foreign_keys", "ON")?;

        conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS users (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                email TEXT NOT NULL UNIQUE COLLATE NOCASE,
                password_hash TEXT NOT NULL,
                api_key TEXT NOT NULL UNIQUE,
                role TEXT NOT NULL DEFAULT 'user',
                is_banned INTEGER NOT NULL DEFAULT 0,
                theme TEXT NOT NULL DEFAULT 'earth-dark',
                density TEXT NOT NULL DEFAULT 'comfortable',
                created_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS sessions (
                token TEXT PRIMARY KEY,
                user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
                created_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS files (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
                slug TEXT NOT NULL UNIQUE,
                extension TEXT NOT NULL,
                original_name TEXT NOT NULL,
                mime_type TEXT NOT NULL,
                size_bytes INTEGER NOT NULL DEFAULT 0,
                view_count INTEGER NOT NULL DEFAULT 0,
                created_at TEXT NOT NULL,
                deleted_at TEXT
            );

            CREATE TABLE IF NOT EXISTS websites (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
                slug TEXT NOT NULL UNIQUE COLLATE NOCASE,
                title TEXT NOT NULL DEFAULT '',
                file_count INTEGER NOT NULL DEFAULT 0,
                total_bytes INTEGER NOT NULL DEFAULT 0,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS mail_accounts (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                stalwart_account_id TEXT NOT NULL UNIQUE,
                email TEXT NOT NULL UNIQUE COLLATE NOCASE,
                local_part TEXT NOT NULL,
                domain_name TEXT NOT NULL,
                display_name TEXT,
                owner_email TEXT COLLATE NOCASE,
                created_by_email TEXT COLLATE NOCASE,
                status TEXT NOT NULL DEFAULT 'active',
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS audit_events (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                actor_email TEXT,
                action TEXT NOT NULL,
                detail TEXT NOT NULL DEFAULT '',
                created_at TEXT NOT NULL
            );

            CREATE INDEX IF NOT EXISTS idx_files_user ON files(user_id, deleted_at, id DESC);
            CREATE INDEX IF NOT EXISTS idx_files_slug ON files(slug);
            CREATE INDEX IF NOT EXISTS idx_websites_user ON websites(user_id, id DESC);
            CREATE INDEX IF NOT EXISTS idx_mail_owner ON mail_accounts(owner_email, status);
            CREATE INDEX IF NOT EXISTS idx_audit_recent ON audit_events(id DESC);
            ",
        )?;

        // Safe column migrations for DBs created before theme/density existed
        let _ = conn.execute(
            "ALTER TABLE users ADD COLUMN theme TEXT NOT NULL DEFAULT 'earth-dark'",
            [],
        );
        let _ = conn.execute(
            "ALTER TABLE users ADD COLUMN density TEXT NOT NULL DEFAULT 'comfortable'",
            [],
        );

        let db = Self {
            conn: Arc::new(Mutex::new(conn)),
        };

        let mut defaults = ServerSettings::default();
        if !default_public_url.trim().is_empty() {
            defaults.public_url = default_public_url.trim_end_matches('/').to_string();
        }
        db.seed_default_settings(&defaults)?;
        Ok(db)
    }

    fn seed_default_settings(&self, defaults: &ServerSettings) -> Result<(), rusqlite::Error> {
        let conn = self.conn.lock().unwrap();
        let pairs: Vec<(&str, String)> = vec![
            ("site_name", defaults.site_name.clone()),
            ("public_url", defaults.public_url.clone()),
            ("registration_mode", defaults.registration_mode.clone()),
            ("registration_key", defaults.registration_key.clone()),
            ("max_file_size_mb", defaults.max_file_size_mb.to_string()),
            ("slug_length", defaults.slug_length.to_string()),
            ("retention_days", defaults.retention_days.to_string()),
            (
                "allowed_extensions",
                serde_json::to_string(&defaults.allowed_extensions).unwrap_or_default(),
            ),
            ("stalwart_api_url", defaults.stalwart_api_url.clone()),
            ("stalwart_api_token", defaults.stalwart_api_token.clone()),
            ("stalwart_webmail_url", defaults.stalwart_webmail_url.clone()),
            (
                "stalwart_excluded_domains",
                serde_json::to_string(&defaults.stalwart_excluded_domains).unwrap_or_default(),
            ),
            (
                "website_php_enabled",
                if defaults.website_php_enabled { "1" } else { "0" }.to_string(),
            ),
            ("website_php_bin", defaults.website_php_bin.clone()),
            (
                "allow_inline_html",
                if defaults.allow_inline_html { "1" } else { "0" }.to_string(),
            ),
        ];
        for (k, v) in pairs {
            conn.execute(
                "INSERT OR IGNORE INTO settings (key, value) VALUES (?1, ?2)",
                params![k, v],
            )?;
        }
        Ok(())
    }

    pub fn get_settings(&self) -> ServerSettings {
        let conn = self.conn.lock().unwrap();
        let mut settings = ServerSettings::default();
        let mut stmt = match conn.prepare("SELECT key, value FROM settings") {
            Ok(s) => s,
            Err(_) => return settings,
        };
        let rows = stmt
            .query_map([], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)))
            .ok();
        if let Some(rows) = rows {
            for row in rows.flatten() {
                match row.0.as_str() {
                    "site_name" => settings.site_name = row.1,
                    "public_url" => settings.public_url = row.1,
                    "registration_mode" => settings.registration_mode = row.1,
                    "registration_key" => settings.registration_key = row.1,
                    "max_file_size_mb" => {
                        if let Ok(v) = row.1.parse() {
                            settings.max_file_size_mb = v;
                        }
                    }
                    "slug_length" => {
                        if let Ok(v) = row.1.parse() {
                            settings.slug_length = v;
                        }
                    }
                    "retention_days" => {
                        if let Ok(v) = row.1.parse() {
                            settings.retention_days = v;
                        }
                    }
                    "allowed_extensions" => {
                        if let Ok(v) = serde_json::from_str::<Vec<String>>(&row.1) {
                            settings.allowed_extensions = v;
                        }
                    }
                    "stalwart_api_url" => settings.stalwart_api_url = row.1,
                    "stalwart_api_token" => settings.stalwart_api_token = row.1,
                    "stalwart_webmail_url" => settings.stalwart_webmail_url = row.1,
                    "stalwart_excluded_domains" => {
                        if let Ok(v) = serde_json::from_str::<Vec<String>>(&row.1) {
                            settings.stalwart_excluded_domains = v;
                        }
                    }
                    "website_php_enabled" => {
                        settings.website_php_enabled = matches!(row.1.as_str(), "1" | "true");
                    }
                    "website_php_bin" => {
                        if !row.1.trim().is_empty() {
                            settings.website_php_bin = row.1;
                        }
                    }
                    "allow_inline_html" => {
                        settings.allow_inline_html = matches!(row.1.as_str(), "1" | "true");
                    }
                    _ => {}
                }
            }
        }
        settings
    }

    pub fn save_settings(&self, s: &ServerSettings) -> Result<(), rusqlite::Error> {
        let mut cleaned_exts: Vec<String> = Vec::new();
        let mut seen = HashSet::new();
        for ext in &s.allowed_extensions {
            let norm = ext.trim().trim_start_matches('.').to_ascii_lowercase();
            if !norm.is_empty()
                && norm.chars().all(|c| c.is_ascii_alphanumeric())
                && seen.insert(norm.clone())
            {
                cleaned_exts.push(norm);
            }
        }
        let excluded: Vec<String> = s
            .stalwart_excluded_domains
            .iter()
            .map(|d| d.trim().to_ascii_lowercase())
            .filter(|d| !d.is_empty())
            .collect();

        let mode = match s.registration_mode.as_str() {
            "open" | "key" | "closed" => s.registration_mode.as_str(),
            _ => "open",
        };
        let conn = self.conn.lock().unwrap();
        let pairs: Vec<(&str, String)> = vec![
            ("site_name", s.site_name.trim().to_string()),
            ("public_url", s.public_url.trim().trim_end_matches('/').to_string()),
            ("registration_mode", mode.to_string()),
            ("registration_key", s.registration_key.trim().to_string()),
            ("max_file_size_mb", s.max_file_size_mb.clamp(1, 2048).to_string()),
            ("slug_length", s.slug_length.clamp(4, 16).to_string()),
            ("retention_days", s.retention_days.clamp(1, 3650).to_string()),
            (
                "allowed_extensions",
                serde_json::to_string(&cleaned_exts).unwrap_or_else(|_| "[]".to_string()),
            ),
            (
                "stalwart_api_url",
                s.stalwart_api_url.trim().trim_end_matches('/').to_string(),
            ),
            ("stalwart_api_token", s.stalwart_api_token.trim().to_string()),
            (
                "stalwart_webmail_url",
                s.stalwart_webmail_url
                    .trim()
                    .trim_end_matches('/')
                    .to_string(),
            ),
            (
                "stalwart_excluded_domains",
                serde_json::to_string(&excluded).unwrap_or_else(|_| "[]".to_string()),
            ),
            (
                "website_php_enabled",
                if s.website_php_enabled { "1" } else { "0" }.to_string(),
            ),
            (
                "website_php_bin",
                {
                    let clean = s
                        .website_php_bin
                        .trim()
                        .chars()
                        .filter(|c| !matches!(c, '\r' | '\n' | '\0'))
                        .collect::<String>();
                    if clean.is_empty() {
                        "php-cgi".to_string()
                    } else {
                        clean
                    }
                },
            ),
            (
                "allow_inline_html",
                if s.allow_inline_html { "1" } else { "0" }.to_string(),
            ),
        ];
        for (k, v) in pairs {
            conn.execute(
                "INSERT INTO settings (key, value) VALUES (?1, ?2) ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                params![k, v],
            )?;
        }
        Ok(())
    }

    pub fn log_audit(&self, actor_email: Option<&str>, action: &str, detail: &str) {
        let now = Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();
        let conn = self.conn.lock().unwrap();
        let _ = conn.execute(
            "INSERT INTO audit_events (actor_email, action, detail, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![actor_email, action, detail, now],
        );
    }

    pub fn list_audit_events(&self, limit: i64) -> Vec<AuditEvent> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = match conn.prepare(
            "SELECT id, actor_email, action, detail, created_at FROM audit_events ORDER BY id DESC LIMIT ?1",
        ) {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };
        stmt.query_map(params![limit], |r| {
            Ok(AuditEvent {
                id: r.get(0)?,
                actor_email: r.get(1)?,
                action: r.get(2)?,
                detail: r.get(3)?,
                created_at: r.get(4)?,
            })
        })
        .map(|it| it.flatten().collect())
        .unwrap_or_default()
    }

    pub fn user_count(&self) -> i64 {
        let conn = self.conn.lock().unwrap();
        conn.query_row("SELECT COUNT(*) FROM users", [], |r| r.get(0))
            .unwrap_or(0)
    }

    pub fn create_user(&self, email: &str, password: &str) -> Result<UserRecord, String> {
        let email = email.trim().to_ascii_lowercase();
        let hash = hash_password(password)?;
        let api_key = random_hex(16);
        let now = Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();

        let conn = self.conn.lock().unwrap();
        let existing_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM users", [], |r| r.get(0))
            .unwrap_or(0);
        let role = if existing_count == 0 { "admin" } else { "user" };

        conn.execute(
            "INSERT INTO users (email, password_hash, api_key, role, is_banned, theme, density, created_at)
             VALUES (?1, ?2, ?3, ?4, 0, 'earth-dark', 'comfortable', ?5)",
            params![email, hash, api_key, role, now],
        )
        .map_err(|e| {
            if e.to_string().contains("UNIQUE") {
                "exists".to_string()
            } else {
                e.to_string()
            }
        })?;

        let id = conn.last_insert_rowid();
        Ok(UserRecord {
            id,
            email,
            api_key,
            role: role.to_string(),
            is_banned: false,
            theme: "earth-dark".to_string(),
            density: "comfortable".to_string(),
            created_at: now,
        })
    }

    /// Used by the legacy MySQL/PHP importer to preserve existing bcrypt hashes & API keys.
    pub fn import_user_raw(
        &self,
        email: &str,
        password_hash: &str,
        api_key: &str,
        role: &str,
        is_banned: bool,
        theme: &str,
        created_at: &str,
    ) -> Result<i64, rusqlite::Error> {
        let norm_role = if matches!(role, "admin" | "dev") {
            "admin"
        } else {
            "user"
        };
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT OR IGNORE INTO users (email, password_hash, api_key, role, is_banned, theme, density, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'comfortable', ?7)",
            params![
                email.trim().to_ascii_lowercase(),
                password_hash,
                api_key,
                norm_role,
                if is_banned { 1 } else { 0 },
                theme,
                created_at
            ],
        )?;
        conn.query_row(
            "SELECT id FROM users WHERE email = ?1",
            params![email.trim().to_ascii_lowercase()],
            |r| r.get(0),
        )
    }

    pub fn authenticate_password(&self, email: &str, password: &str) -> Option<UserRecord> {
        let conn = self.conn.lock().unwrap();
        let row: Option<(i64, String, String, String, String, i64, String, String, String)> = conn
            .query_row(
                "SELECT id, email, password_hash, api_key, role, is_banned, theme, density, created_at
                 FROM users WHERE email = ?1",
                params![email.trim()],
                |r| {
                    Ok((
                        r.get(0)?,
                        r.get(1)?,
                        r.get(2)?,
                        r.get(3)?,
                        r.get(4)?,
                        r.get(5)?,
                        r.get(6)?,
                        r.get(7)?,
                        r.get(8)?,
                    ))
                },
            )
            .optional()
            .ok()
            .flatten();

        let (id, email, hash, api_key, role, is_banned, theme, density, created_at) = row?;
        if is_banned != 0 {
            return None;
        }
        if !verify_password(password, &hash) {
            return None;
        }
        // Transparently upgrade imported PHP bcrypt hashes to Argon2 on first sign-in
        if hash.starts_with("$2") {
            if let Ok(new_hash) = hash_password(password) {
                let _ = conn.execute(
                    "UPDATE users SET password_hash = ?1 WHERE id = ?2",
                    params![new_hash, id],
                );
            }
        }
        Some(UserRecord {
            id,
            email,
            api_key,
            role,
            is_banned: false,
            theme,
            density,
            created_at,
        })
    }

    pub fn authenticate_api_key(&self, api_key: &str) -> Option<UserRecord> {
        let conn = self.conn.lock().unwrap();
        let user = conn
            .query_row(
                "SELECT id, email, api_key, role, is_banned, theme, density, created_at
                 FROM users WHERE api_key = ?1",
                params![api_key.trim()],
                map_user_row,
            )
            .optional()
            .ok()
            .flatten()?;
        if user.is_banned {
            return None;
        }
        Some(user)
    }

    pub fn get_user_by_email(&self, email: &str) -> Option<UserRecord> {
        let conn = self.conn.lock().unwrap();
        conn.query_row(
            "SELECT id, email, api_key, role, is_banned, theme, density, created_at
             FROM users WHERE email = ?1",
            params![email.trim()],
            map_user_row,
        )
        .optional()
        .ok()
        .flatten()
    }

    pub fn update_user_prefs(&self, user_id: i64, theme: &str, density: &str) -> bool {
        let valid_theme = match theme {
            "earth-dark"
            | "earth-light"
            | "violet-dark"
            | "violet-light"
            | "contrast-dark"
            | "contrast-light"
            | "midnight-violet"
            | "warm-paper"
            | "terminal" => theme,
            _ => "earth-dark",
        };
        let valid_density = match density {
            "minimal" | "compact" | "comfortable" | "spacious" => density,
            _ => "comfortable",
        };
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "UPDATE users SET theme = ?1, density = ?2 WHERE id = ?3",
            params![valid_theme, valid_density, user_id],
        )
        .map(|n| n > 0)
        .unwrap_or(false)
    }

    pub fn create_session(&self, user_id: i64) -> Result<String, rusqlite::Error> {
        let token = random_hex(24);
        let now = Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO sessions (token, user_id, created_at) VALUES (?1, ?2, ?3)",
            params![token, user_id, now],
        )?;
        Ok(token)
    }

    pub fn get_user_by_session(&self, token: &str) -> Option<UserRecord> {
        let conn = self.conn.lock().unwrap();
        let user = conn
            .query_row(
                "SELECT u.id, u.email, u.api_key, u.role, u.is_banned, u.theme, u.density, u.created_at
                 FROM sessions s JOIN users u ON u.id = s.user_id
                 WHERE s.token = ?1",
                params![token],
                map_user_row,
            )
            .optional()
            .ok()
            .flatten()?;
        if user.is_banned {
            return None;
        }
        Some(user)
    }

    pub fn delete_session(&self, token: &str) {
        let conn = self.conn.lock().unwrap();
        let _ = conn.execute("DELETE FROM sessions WHERE token = ?1", params![token]);
    }

    pub fn reroll_api_key(&self, user_id: i64) -> Result<String, rusqlite::Error> {
        let new_key = random_hex(16);
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "UPDATE users SET api_key = ?1 WHERE id = ?2",
            params![new_key, user_id],
        )?;
        Ok(new_key)
    }

    // ---- Files ----

    pub fn insert_file(
        &self,
        user_id: i64,
        slug: &str,
        extension: &str,
        original_name: &str,
        mime_type: &str,
        size_bytes: i64,
    ) -> Result<FileRecord, rusqlite::Error> {
        let now = Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO files (user_id, slug, extension, original_name, mime_type, size_bytes, view_count, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, 0, ?7)",
            params![user_id, slug, extension, original_name, mime_type, size_bytes, now],
        )?;
        let id = conn.last_insert_rowid();
        Ok(FileRecord {
            id,
            user_id,
            slug: slug.to_string(),
            extension: extension.to_string(),
            original_name: original_name.to_string(),
            mime_type: mime_type.to_string(),
            size_bytes,
            view_count: 0,
            created_at: now,
            deleted_at: None,
        })
    }

    pub fn import_file_raw(
        &self,
        user_id: i64,
        slug: &str,
        extension: &str,
        original_name: &str,
        mime_type: &str,
        size_bytes: i64,
        view_count: i64,
        created_at: &str,
        deleted_at: Option<&str>,
    ) -> Result<bool, rusqlite::Error> {
        let conn = self.conn.lock().unwrap();
        let n = conn.execute(
            "INSERT OR IGNORE INTO files (user_id, slug, extension, original_name, mime_type, size_bytes, view_count, created_at, deleted_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                user_id,
                slug,
                extension,
                original_name,
                mime_type,
                size_bytes,
                view_count,
                created_at,
                deleted_at
            ],
        )?;
        Ok(n > 0)
    }

    pub fn update_file_size(&self, file_id: i64, size_bytes: i64) {
        let conn = self.conn.lock().unwrap();
        let _ = conn.execute(
            "UPDATE files SET size_bytes = ?1 WHERE id = ?2",
            params![size_bytes, file_id],
        );
    }

    pub fn list_user_files(&self, user_id: i64, include_deleted: bool, limit: i64) -> Vec<FileRecord> {
        let conn = self.conn.lock().unwrap();
        let sql = if include_deleted {
            "SELECT id, user_id, slug, extension, original_name, mime_type, size_bytes, view_count, created_at, deleted_at
             FROM files WHERE user_id = ?1 ORDER BY id DESC LIMIT ?2"
        } else {
            "SELECT id, user_id, slug, extension, original_name, mime_type, size_bytes, view_count, created_at, deleted_at
             FROM files WHERE user_id = ?1 AND deleted_at IS NULL ORDER BY id DESC LIMIT ?2"
        };
        let mut stmt = match conn.prepare(sql) {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };
        stmt.query_map(params![user_id, limit], map_file_row)
            .map(|iter| iter.flatten().collect())
            .unwrap_or_default()
    }

    pub fn query_user_files(
        &self,
        user_id: i64,
        include_deleted: bool,
        search: &str,
        file_type: &str,
        sort: &str,
        page: u64,
        limit: u64,
    ) -> (Vec<FileRecord>, u64) {
        let conn = self.conn.lock().unwrap();
        let mut clauses: Vec<String> = vec!["user_id = ?1".to_string()];
        if !include_deleted {
            clauses.push("deleted_at IS NULL".to_string());
        }

        let search_trimmed = search.trim();
        let has_search = !search_trimmed.is_empty();
        if has_search {
            clauses.push("(original_name LIKE ?2 OR slug LIKE ?2)".to_string());
        }

        let ext_filter: Option<&[&str]> = match file_type {
            "images" => Some(&["png", "jpg", "jpeg", "gif", "webp", "svg", "bmp", "ico", "avif"]),
            "video" => Some(&["mp4", "webm", "mov", "mkv"]),
            "audio" => Some(&["mp3", "wav", "ogg", "flac", "m4a"]),
            "documents" => Some(&[
                "txt", "md", "pdf", "json", "csv", "log", "xml", "yaml", "yml", "toml", "ini",
                "rs", "ts", "js", "py", "php", "c", "cpp", "h", "go", "sh", "ps1", "css", "html",
            ]),
            "archives" => Some(&["zip", "tar", "gz", "7z", "rar"]),
            "models" => Some(&["glb", "gltf", "obj", "stl", "ply"]),
            "flash" => Some(&["swf"]),
            "markdown" => Some(&["md"]),
            _ => None,
        };
        if let Some(exts) = ext_filter {
            let list = exts
                .iter()
                .map(|e| format!("'{e}'"))
                .collect::<Vec<_>>()
                .join(",");
            clauses.push(format!("LOWER(extension) IN ({list})"));
        }

        let where_sql = clauses.join(" AND ");
        let order_sql = match sort {
            "oldest" => "id ASC",
            "views" => "view_count DESC, id DESC",
            "largest" => "size_bytes DESC, id DESC",
            "name" => "LOWER(original_name) ASC, id DESC",
            _ => "id DESC",
        };

        let like_pattern = format!("%{search_trimmed}%");
        let count_sql = format!("SELECT COUNT(*) FROM files WHERE {where_sql}");
        let total: i64 = if has_search {
            conn.query_row(&count_sql, params![user_id, &like_pattern], |r| r.get(0))
                .unwrap_or(0)
        } else {
            conn.query_row(&count_sql, params![user_id], |r| r.get(0))
                .unwrap_or(0)
        };

        let clamped_limit = limit.clamp(6, 100) as i64;
        let offset = (page.saturating_sub(1) * clamped_limit as u64) as i64;
        let query_sql = if has_search {
            format!(
                "SELECT id, user_id, slug, extension, original_name, mime_type, size_bytes, view_count, created_at, deleted_at
                 FROM files WHERE {where_sql} ORDER BY {order_sql} LIMIT ?3 OFFSET ?4"
            )
        } else {
            format!(
                "SELECT id, user_id, slug, extension, original_name, mime_type, size_bytes, view_count, created_at, deleted_at
                 FROM files WHERE {where_sql} ORDER BY {order_sql} LIMIT ?2 OFFSET ?3"
            )
        };

        let mut stmt = match conn.prepare(&query_sql) {
            Ok(s) => s,
            Err(_) => return (Vec::new(), total.max(0) as u64),
        };
        let rows = if has_search {
            stmt.query_map(
                params![user_id, &like_pattern, clamped_limit, offset],
                map_file_row,
            )
            .map(|it| it.flatten().collect())
            .unwrap_or_default()
        } else {
            stmt.query_map(params![user_id, clamped_limit, offset], map_file_row)
                .map(|it| it.flatten().collect())
                .unwrap_or_default()
        };

        (rows, total.max(0) as u64)
    }

    pub fn get_file_by_id(&self, file_id: i64) -> Option<FileRecord> {
        let conn = self.conn.lock().unwrap();
        conn.query_row(
            "SELECT id, user_id, slug, extension, original_name, mime_type, size_bytes, view_count, created_at, deleted_at
             FROM files WHERE id = ?1",
            params![file_id],
            map_file_row,
        )
        .optional()
        .ok()
        .flatten()
    }

    pub fn get_file_by_slug(&self, slug: &str) -> Option<FileRecord> {
        let conn = self.conn.lock().unwrap();
        conn.query_row(
            "SELECT id, user_id, slug, extension, original_name, mime_type, size_bytes, view_count, created_at, deleted_at
             FROM files WHERE slug = ?1 AND deleted_at IS NULL",
            params![slug],
            map_file_row,
        )
        .optional()
        .ok()
        .flatten()
    }

    pub fn increment_view_count(&self, file_id: i64) {
        let conn = self.conn.lock().unwrap();
        let _ = conn.execute(
            "UPDATE files SET view_count = view_count + 1 WHERE id = ?1",
            params![file_id],
        );
    }

    pub fn soft_delete_file(&self, file_id: i64, user_id: i64, is_admin: bool) -> bool {
        let now = Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();
        let conn = self.conn.lock().unwrap();
        let res = if is_admin {
            conn.execute(
                "UPDATE files SET deleted_at = ?1 WHERE id = ?2 AND deleted_at IS NULL",
                params![now, file_id],
            )
        } else {
            conn.execute(
                "UPDATE files SET deleted_at = ?1 WHERE id = ?2 AND user_id = ?3 AND deleted_at IS NULL",
                params![now, file_id, user_id],
            )
        };
        res.map(|n| n > 0).unwrap_or(false)
    }

    pub fn restore_file(&self, file_id: i64, user_id: i64, is_admin: bool) -> bool {
        let conn = self.conn.lock().unwrap();
        let res = if is_admin {
            conn.execute(
                "UPDATE files SET deleted_at = NULL WHERE id = ?1",
                params![file_id],
            )
        } else {
            conn.execute(
                "UPDATE files SET deleted_at = NULL WHERE id = ?1 AND user_id = ?2",
                params![file_id, user_id],
            )
        };
        res.map(|n| n > 0).unwrap_or(false)
    }

    pub fn purge_file(&self, file_id: i64, user_id: i64, is_admin: bool) -> Option<FileRecord> {
        let conn = self.conn.lock().unwrap();
        let file = if is_admin {
            conn.query_row(
                "SELECT id, user_id, slug, extension, original_name, mime_type, size_bytes, view_count, created_at, deleted_at
                 FROM files WHERE id = ?1",
                params![file_id],
                map_file_row,
            )
            .optional()
            .ok()
            .flatten()?
        } else {
            conn.query_row(
                "SELECT id, user_id, slug, extension, original_name, mime_type, size_bytes, view_count, created_at, deleted_at
                 FROM files WHERE id = ?1 AND user_id = ?2",
                params![file_id, user_id],
                map_file_row,
            )
            .optional()
            .ok()
            .flatten()?
        };

        let _ = conn.execute("DELETE FROM files WHERE id = ?1", params![file.id]);
        Some(file)
    }

    // ---- Hosted Websites ----

    pub fn upsert_website(
        &self,
        user_id: i64,
        slug: &str,
        title: &str,
        file_count: i64,
        total_bytes: i64,
    ) -> Result<WebsiteRecord, rusqlite::Error> {
        let now = Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO websites (user_id, slug, title, file_count, total_bytes, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6)
             ON CONFLICT(slug) DO UPDATE SET
               title = excluded.title,
               file_count = excluded.file_count,
               total_bytes = excluded.total_bytes,
               updated_at = excluded.updated_at",
            params![user_id, slug, title, file_count, total_bytes, now],
        )?;
        conn.query_row(
            "SELECT id, user_id, slug, title, file_count, total_bytes, created_at, updated_at
             FROM websites WHERE slug = ?1",
            params![slug],
            map_website_row,
        )
    }

    pub fn get_website_by_slug(&self, slug: &str) -> Option<WebsiteRecord> {
        let conn = self.conn.lock().unwrap();
        conn.query_row(
            "SELECT id, user_id, slug, title, file_count, total_bytes, created_at, updated_at
             FROM websites WHERE slug = ?1",
            params![slug],
            map_website_row,
        )
        .optional()
        .ok()
        .flatten()
    }

    pub fn list_user_websites(&self, user_id: i64) -> Vec<WebsiteRecord> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = match conn.prepare(
            "SELECT id, user_id, slug, title, file_count, total_bytes, created_at, updated_at
             FROM websites WHERE user_id = ?1 ORDER BY updated_at DESC",
        ) {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };
        stmt.query_map(params![user_id], map_website_row)
            .map(|it| it.flatten().collect())
            .unwrap_or_default()
    }

    pub fn rename_website(&self, old_slug: &str, new_slug: &str) -> Result<bool, rusqlite::Error> {
        let now = Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();
        let conn = self.conn.lock().unwrap();
        let n = conn.execute(
            "UPDATE websites SET slug = ?1, updated_at = ?2 WHERE slug = ?3",
            params![new_slug, now, old_slug],
        )?;
        Ok(n > 0)
    }

    pub fn delete_website(&self, slug: &str, user_id: i64, is_admin: bool) -> bool {
        let conn = self.conn.lock().unwrap();
        let res = if is_admin {
            conn.execute("DELETE FROM websites WHERE slug = ?1", params![slug])
        } else {
            conn.execute(
                "DELETE FROM websites WHERE slug = ?1 AND user_id = ?2",
                params![slug, user_id],
            )
        };
        res.map(|n| n > 0).unwrap_or(false)
    }

    // ---- Mail Accounts ----

    pub fn upsert_mail_account(
        &self,
        stalwart_id: &str,
        email: &str,
        local_part: &str,
        domain_name: &str,
        display_name: Option<&str>,
        owner_email: Option<&str>,
        created_by_email: Option<&str>,
    ) -> Result<MailAccountRecord, rusqlite::Error> {
        let now = Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO mail_accounts
               (stalwart_account_id, email, local_part, domain_name, display_name, owner_email, created_by_email, status, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 'active', ?8, ?8)
             ON CONFLICT(stalwart_account_id) DO UPDATE SET
               display_name = COALESCE(excluded.display_name, mail_accounts.display_name),
               owner_email = excluded.owner_email,
               status = 'active',
               updated_at = excluded.updated_at",
            params![
                stalwart_id,
                email.to_ascii_lowercase(),
                local_part,
                domain_name,
                display_name,
                owner_email.map(|s| s.to_ascii_lowercase()),
                created_by_email.map(|s| s.to_ascii_lowercase()),
                now
            ],
        )?;
        conn.query_row(
            "SELECT id, stalwart_account_id, email, local_part, domain_name, display_name, owner_email, created_by_email, status, created_at, updated_at
             FROM mail_accounts WHERE stalwart_account_id = ?1",
            params![stalwart_id],
            map_mail_row,
        )
    }

    pub fn list_mail_accounts_for_owner(&self, owner_email: &str) -> Vec<MailAccountRecord> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = match conn.prepare(
            "SELECT id, stalwart_account_id, email, local_part, domain_name, display_name, owner_email, created_by_email, status, created_at, updated_at
             FROM mail_accounts WHERE owner_email = ?1 AND status = 'active' ORDER BY email ASC",
        ) {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };
        stmt.query_map(params![owner_email], map_mail_row)
            .map(|it| it.flatten().collect())
            .unwrap_or_default()
    }

    pub fn list_all_mail_accounts(&self) -> Vec<MailAccountRecord> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = match conn.prepare(
            "SELECT id, stalwart_account_id, email, local_part, domain_name, display_name, owner_email, created_by_email, status, created_at, updated_at
             FROM mail_accounts WHERE status = 'active' ORDER BY email ASC",
        ) {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };
        stmt.query_map([], map_mail_row)
            .map(|it| it.flatten().collect())
            .unwrap_or_default()
    }

    pub fn get_mail_account_by_id(&self, id: i64) -> Option<MailAccountRecord> {
        let conn = self.conn.lock().unwrap();
        conn.query_row(
            "SELECT id, stalwart_account_id, email, local_part, domain_name, display_name, owner_email, created_by_email, status, created_at, updated_at
             FROM mail_accounts WHERE id = ?1",
            params![id],
            map_mail_row,
        )
        .optional()
        .ok()
        .flatten()
    }

    pub fn update_mail_display_name(&self, id: i64, display_name: &str) {
        let now = Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();
        let conn = self.conn.lock().unwrap();
        let _ = conn.execute(
            "UPDATE mail_accounts SET display_name = ?1, updated_at = ?2 WHERE id = ?3",
            params![display_name, now, id],
        );
    }

    pub fn mark_mail_deleted(&self, id: i64) {
        let now = Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();
        let conn = self.conn.lock().unwrap();
        let _ = conn.execute(
            "UPDATE mail_accounts SET status = 'deleted', updated_at = ?1 WHERE id = ?2",
            params![now, id],
        );
    }

    // ---- Stats & Admin ----

    pub fn get_stats(&self) -> ServerStats {
        let conn = self.conn.lock().unwrap();
        let total_users: i64 = conn
            .query_row("SELECT COUNT(*) FROM users", [], |r| r.get(0))
            .unwrap_or(0);
        let active_files: i64 = conn
            .query_row("SELECT COUNT(*) FROM files WHERE deleted_at IS NULL", [], |r| r.get(0))
            .unwrap_or(0);
        let deleted_files: i64 = conn
            .query_row("SELECT COUNT(*) FROM files WHERE deleted_at IS NOT NULL", [], |r| r.get(0))
            .unwrap_or(0);
        let total_websites: i64 = conn
            .query_row("SELECT COUNT(*) FROM websites", [], |r| r.get(0))
            .unwrap_or(0);
        let total_mailboxes: i64 = conn
            .query_row("SELECT COUNT(*) FROM mail_accounts WHERE status = 'active'", [], |r| r.get(0))
            .unwrap_or(0);
        let total_bytes: i64 = conn
            .query_row("SELECT COALESCE(SUM(size_bytes), 0) FROM files", [], |r| r.get(0))
            .unwrap_or(0);
        let total_views: i64 = conn
            .query_row("SELECT COALESCE(SUM(view_count), 0) FROM files", [], |r| r.get(0))
            .unwrap_or(0);
        ServerStats {
            total_users,
            active_files,
            deleted_files,
            total_websites,
            total_mailboxes,
            total_bytes,
            total_views,
        }
    }

    pub fn list_admin_users(&self) -> Vec<AdminUserSummary> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = match conn.prepare(
            "SELECT u.id, u.email, u.role, u.is_banned, u.created_at,
                    COUNT(f.id) AS file_count,
                    COALESCE(SUM(f.size_bytes), 0) AS total_bytes
             FROM users u
             LEFT JOIN files f ON f.user_id = u.id AND f.deleted_at IS NULL
             GROUP BY u.id
             ORDER BY u.id ASC",
        ) {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };
        stmt.query_map([], |r| {
            Ok(AdminUserSummary {
                id: r.get(0)?,
                email: r.get(1)?,
                role: r.get(2)?,
                is_banned: r.get::<_, i64>(3)? != 0,
                created_at: r.get(4)?,
                file_count: r.get(5)?,
                total_bytes: r.get(6)?,
            })
        })
        .map(|iter| iter.flatten().collect())
        .unwrap_or_default()
    }

    pub fn update_user_admin(&self, target_id: i64, role: Option<&str>, is_banned: Option<bool>) -> bool {
        let conn = self.conn.lock().unwrap();
        let mut changed = false;
        if let Some(r) = role {
            if matches!(r, "admin" | "user") {
                if let Ok(n) = conn.execute("UPDATE users SET role = ?1 WHERE id = ?2", params![r, target_id]) {
                    changed |= n > 0;
                }
            }
        }
        if let Some(banned) = is_banned {
            let flag = if banned { 1 } else { 0 };
            if let Ok(n) = conn.execute("UPDATE users SET is_banned = ?1 WHERE id = ?2", params![flag, target_id]) {
                changed |= n > 0;
            }
            if banned {
                let _ = conn.execute("DELETE FROM sessions WHERE user_id = ?1", params![target_id]);
            }
        }
        changed
    }

    pub fn slug_exists(&self, slug: &str) -> bool {
        let conn = self.conn.lock().unwrap();
        conn.query_row("SELECT 1 FROM files WHERE slug = ?1", params![slug], |_| Ok(()))
            .optional()
            .ok()
            .flatten()
            .is_some()
    }
}

fn map_user_row(r: &rusqlite::Row<'_>) -> Result<UserRecord, rusqlite::Error> {
    Ok(UserRecord {
        id: r.get(0)?,
        email: r.get(1)?,
        api_key: r.get(2)?,
        role: r.get(3)?,
        is_banned: r.get::<_, i64>(4)? != 0,
        theme: r.get(5)?,
        density: r.get(6)?,
        created_at: r.get(7)?,
    })
}

fn map_file_row(r: &rusqlite::Row<'_>) -> Result<FileRecord, rusqlite::Error> {
    Ok(FileRecord {
        id: r.get(0)?,
        user_id: r.get(1)?,
        slug: r.get(2)?,
        extension: r.get(3)?,
        original_name: r.get(4)?,
        mime_type: r.get(5)?,
        size_bytes: r.get(6)?,
        view_count: r.get(7)?,
        created_at: r.get(8)?,
        deleted_at: r.get(9)?,
    })
}

fn map_website_row(r: &rusqlite::Row<'_>) -> Result<WebsiteRecord, rusqlite::Error> {
    Ok(WebsiteRecord {
        id: r.get(0)?,
        user_id: r.get(1)?,
        slug: r.get(2)?,
        title: r.get(3)?,
        file_count: r.get(4)?,
        total_bytes: r.get(5)?,
        created_at: r.get(6)?,
        updated_at: r.get(7)?,
    })
}

fn map_mail_row(r: &rusqlite::Row<'_>) -> Result<MailAccountRecord, rusqlite::Error> {
    Ok(MailAccountRecord {
        id: r.get(0)?,
        stalwart_account_id: r.get(1)?,
        email: r.get(2)?,
        local_part: r.get(3)?,
        domain_name: r.get(4)?,
        display_name: r.get(5)?,
        owner_email: r.get(6)?,
        created_by_email: r.get(7)?,
        status: r.get(8)?,
        created_at: r.get(9)?,
        updated_at: r.get(10)?,
    })
}

pub fn hash_password(password: &str) -> Result<String, String> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| e.to_string())
}

/// Supports both Argon2 hashes and legacy PHP `password_hash()` bcrypt (`$2y$` / `$2b$` / `$2a$`).
pub fn verify_password(password: &str, hash: &str) -> bool {
    if hash.starts_with("$2") {
        let normalized = if let Some(rest) = hash.strip_prefix("$2y$") {
            format!("$2b${rest}")
        } else {
            hash.to_string()
        };
        return bcrypt::verify(password, &normalized).unwrap_or(false);
    }
    let Ok(parsed) = PasswordHash::new(hash) else {
        return false;
    };
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok()
}

pub fn random_hex(num_bytes: usize) -> String {
    let mut rng = OsRng;
    let mut out = String::with_capacity(num_bytes * 2);
    for _ in 0..num_bytes {
        let b: u8 = rng.gen();
        out.push_str(&format!("{b:02x}"));
    }
    out
}

pub fn random_slug(len: usize) -> String {
    const ALPHABET: &[u8] = b"abcdefghijklmnopqrstuvwxyz0123456789";
    let mut rng = OsRng;
    (0..len)
        .map(|_| ALPHABET[rng.gen_range(0..ALPHABET.len())] as char)
        .collect()
}
