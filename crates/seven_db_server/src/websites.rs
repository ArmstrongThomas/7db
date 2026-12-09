use std::io::{Cursor, Read};
use std::path::{Component, Path, PathBuf};

use axum::body::Body;
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use zip::ZipArchive;

pub const MAX_WEBSITE_FILES: usize = 2000;
pub const MAX_WEBSITE_EXTRACTED_BYTES: u64 = 100 * 1024 * 1024; // 100 MiB

const RESERVED_SLUGS: &[&str] = &[
    "api",
    "web",
    "admin",
    "dashboard",
    "login",
    "logout",
    "register",
    "settings",
    "websites",
    "mail",
    "markdown",
    "static",
    "assets",
];

pub fn validate_site_slug(raw: &str) -> Result<String, String> {
    let slug = raw.trim().to_ascii_lowercase();
    if slug.len() < 2 || slug.len() > 48 {
        return Err("Website name must be 2–48 characters (lowercase letters, digits, hyphens).".into());
    }
    if !slug
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        || slug.starts_with('-')
        || slug.ends_with('-')
    {
        return Err("Website name may only contain lowercase letters, digits, and hyphens.".into());
    }
    if RESERVED_SLUGS.contains(&slug.as_str()) {
        return Err(format!("'{slug}' is a reserved path."));
    }
    Ok(slug)
}

fn sanitize_relative_path(raw: &str) -> Option<PathBuf> {
    let norm = raw.replace('\\', "/");
    let path = Path::new(&norm);
    let mut clean = PathBuf::new();
    for comp in path.components() {
        match comp {
            Component::Normal(seg) => {
                let s = seg.to_str()?;
                if s.is_empty() || s.starts_with('.') || s.contains('\0') {
                    return None;
                }
                clean.push(s);
            }
            Component::CurDir => {}
            _ => return None,
        }
    }
    if clean.as_os_str().is_empty() {
        None
    } else {
        Some(clean)
    }
}

fn is_blocked_asset_path(rel: &Path) -> bool {
    for comp in rel.components() {
        if let Component::Normal(s) = comp {
            if let Some(name) = s.to_str() {
                if name.starts_with('.') {
                    return true;
                }
            }
        }
    }
    let ext = rel
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();
    matches!(ext.as_str(), "php" | "phtml" | "phar" | "env" | "htaccess" | "ini" | "sql" | "key" | "pem")
}

/// Extracts a ZIP archive into `target_dir` safely (replacing existing contents).
/// Automatically strips a single wrapping root folder if all entries share one.
pub fn extract_website_zip(zip_bytes: &[u8], target_dir: &Path) -> Result<(i64, i64), String> {
    let mut archive =
        ZipArchive::new(Cursor::new(zip_bytes)).map_err(|e| format!("Invalid ZIP archive: {e}"))?;

    // Collect valid file entries first to check limits and detect single root folder
    let mut raw_entries: Vec<(usize, PathBuf, u64)> = Vec::new();
    let mut total_bytes: u64 = 0;

    for i in 0..archive.len() {
        let entry = archive
            .by_index(i)
            .map_err(|e| format!("Failed reading ZIP entry: {e}"))?;
        if entry.is_dir() {
            continue;
        }
        let Some(rel) = sanitize_relative_path(entry.name()) else {
            continue;
        };
        if is_blocked_asset_path(&rel) {
            continue;
        }
        let sz = entry.size();
        total_bytes = total_bytes.saturating_add(sz);
        if raw_entries.len() + 1 > MAX_WEBSITE_FILES {
            return Err(format!("Website exceeds maximum of {MAX_WEBSITE_FILES} files."));
        }
        if total_bytes > MAX_WEBSITE_EXTRACTED_BYTES {
            return Err("Website exceeds maximum extracted size of 100 MiB.".into());
        }
        raw_entries.push((i, rel, sz));
    }

    if raw_entries.is_empty() {
        return Err("ZIP archive contains no publishable static files.".into());
    }

    // Detect if every file lives inside a single common top-level directory
    let strip_prefix: Option<String> = {
        let first_root = raw_entries[0]
            .1
            .components()
            .next()
            .and_then(|c| c.as_os_str().to_str())
            .map(String::from);
        match first_root {
            Some(root)
                if raw_entries.iter().all(|(_, p, _)| {
                    p.components().count() > 1
                        && p.components()
                            .next()
                            .and_then(|c| c.as_os_str().to_str())
                            == Some(root.as_str())
                }) =>
            {
                Some(root)
            }
            _ => None,
        }
    };

    // Write into a staging dir then swap cleanly
    let staging = target_dir.with_extension("staging");
    if staging.exists() {
        let _ = std::fs::remove_dir_all(&staging);
    }
    std::fs::create_dir_all(&staging).map_err(|e| e.to_string())?;

    let mut written_files: i64 = 0;
    let mut written_bytes: i64 = 0;

    for (idx, rel, _) in raw_entries {
        let final_rel = match &strip_prefix {
            Some(prefix) => rel.strip_prefix(prefix).unwrap_or(&rel).to_path_buf(),
            None => rel,
        };
        let dest = staging.join(&final_rel);
        if let Some(parent) = dest.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let mut entry = archive.by_index(idx).map_err(|e| e.to_string())?;
        let mut buf = Vec::new();
        entry.read_to_end(&mut buf).map_err(|e| e.to_string())?;
        written_bytes += buf.len() as i64;
        written_files += 1;
        std::fs::write(&dest, buf).map_err(|e| e.to_string())?;
    }

    if target_dir.exists() {
        let _ = std::fs::remove_dir_all(target_dir);
    }
    if let Some(parent) = target_dir.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    std::fs::rename(&staging, target_dir).map_err(|e| e.to_string())?;
    Ok((written_files, written_bytes))
}

pub fn serve_site_asset(site_dir: &Path, asset_path: &str) -> Response {
    let trimmed = asset_path.trim_start_matches('/');
    let rel = if trimmed.is_empty() {
        PathBuf::from("index.html")
    } else {
        match sanitize_relative_path(trimmed) {
            Some(p) => p,
            None => return (StatusCode::FORBIDDEN, "Invalid asset path").into_response(),
        }
    };

    if is_blocked_asset_path(&rel) {
        return (StatusCode::FORBIDDEN, "Blocked asset type").into_response();
    }

    let mut candidate = site_dir.join(&rel);
    if candidate.is_dir() {
        candidate = candidate.join("index.html");
    }
    if !candidate.is_file() {
        return (StatusCode::NOT_FOUND, "Asset not found").into_response();
    }

    let Ok(bytes) = std::fs::read(&candidate) else {
        return (StatusCode::NOT_FOUND, "Asset unreadable").into_response();
    };

    let ext = candidate
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();
    let mime = match ext.as_str() {
        "glb" => "model/gltf-binary".to_string(),
        "gltf" => "model/gltf+json".to_string(),
        "mjs" | "js" => "application/javascript; charset=utf-8".to_string(),
        "css" => "text/css; charset=utf-8".to_string(),
        "html" | "htm" => "text/html; charset=utf-8".to_string(),
        "wasm" => "application/wasm".to_string(),
        _ => mime_guess::from_ext(&ext)
            .first_or_octet_stream()
            .essence_str()
            .to_string(),
    };

    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, mime)
        .header("X-Content-Type-Options", "nosniff")
        .body(Body::from(bytes))
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}
