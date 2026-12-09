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
pub struct ServerSettings {
    pub site_name: String,
    pub public_url: String,
    pub registration_mode: String, // "open" | "key" | "closed"
    pub registration_key: String,
    pub max_file_size_mb: u64,
    pub slug_length: usize,
    pub retention_days: u64,
    pub allowed_extensions: Vec<String>,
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
        }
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

#[derive(Debug, Clone, Serialize)]
pub struct ServerStats {
    pub total_users: i64,
    pub active_files: i64,
    pub deleted_files: i64,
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

            CREATE INDEX IF NOT EXISTS idx_files_user ON files(user_id, deleted_at, id DESC);
            CREATE INDEX IF NOT EXISTS idx_files_slug ON files(slug);
            ",
        )?;

        let db = Self {
            conn: Arc::new(Mutex::new(conn)),
        };

        // Seed default settings on first boot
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
            if !norm.is_empty() && norm.chars().all(|c| c.is_ascii_alphanumeric()) && seen.insert(norm.clone()) {
                cleaned_exts.push(norm);
            }
        }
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
        ];
        for (k, v) in pairs {
            conn.execute(
                "INSERT INTO settings (key, value) VALUES (?1, ?2) ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                params![k, v],
            )?;
        }
        Ok(())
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
        // First registered user automatically becomes Admin
        let role = if existing_count == 0 { "admin" } else { "user" };

        conn.execute(
            "INSERT INTO users (email, password_hash, api_key, role, is_banned, created_at) VALUES (?1, ?2, ?3, ?4, 0, ?5)",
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
            created_at: now,
        })
    }

    pub fn authenticate_password(&self, email: &str, password: &str) -> Option<UserRecord> {
        let conn = self.conn.lock().unwrap();
        let row: Option<(i64, String, String, String, String, i64, String)> = conn
            .query_row(
                "SELECT id, email, password_hash, api_key, role, is_banned, created_at FROM users WHERE email = ?1",
                params![email.trim()],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?, r.get(6)?)),
            )
            .optional()
            .ok()
            .flatten();

        let (id, email, hash, api_key, role, is_banned, created_at) = row?;
        if is_banned != 0 {
            return None;
        }
        if !verify_password(password, &hash) {
            return None;
        }
        Some(UserRecord {
            id,
            email,
            api_key,
            role,
            is_banned: false,
            created_at,
        })
    }

    pub fn authenticate_api_key(&self, api_key: &str) -> Option<UserRecord> {
        let conn = self.conn.lock().unwrap();
        let user = conn
            .query_row(
                "SELECT id, email, api_key, role, is_banned, created_at FROM users WHERE api_key = ?1",
                params![api_key.trim()],
                |r| {
                    Ok(UserRecord {
                        id: r.get(0)?,
                        email: r.get(1)?,
                        api_key: r.get(2)?,
                        role: r.get(3)?,
                        is_banned: r.get::<_, i64>(4)? != 0,
                        created_at: r.get(5)?,
                    })
                },
            )
            .optional()
            .ok()
            .flatten()?;
        if user.is_banned {
            return None;
        }
        Some(user)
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
                "SELECT u.id, u.email, u.api_key, u.role, u.is_banned, u.created_at
                 FROM sessions s JOIN users u ON u.id = s.user_id
                 WHERE s.token = ?1",
                params![token],
                |r| {
                    Ok(UserRecord {
                        id: r.get(0)?,
                        email: r.get(1)?,
                        api_key: r.get(2)?,
                        role: r.get(3)?,
                        is_banned: r.get::<_, i64>(4)? != 0,
                        created_at: r.get(5)?,
                    })
                },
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

pub fn hash_password(password: &str) -> Result<String, String> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| e.to_string())
}

pub fn verify_password(password: &str, hash: &str) -> bool {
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
