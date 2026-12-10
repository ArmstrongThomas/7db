use std::io::{Cursor, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};

use axum::body::Body;
use axum::http::{header, HeaderMap, HeaderName, HeaderValue, Method, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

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

fn is_blocked_asset_path(rel: &Path, allow_php: bool) -> bool {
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
    if allow_php && matches!(ext.as_str(), "php" | "phtml") {
        return false;
    }
    matches!(
        ext.as_str(),
        "php" | "phtml" | "phar" | "env" | "htaccess" | "ini" | "sql" | "key" | "pem"
    )
}

/// Extracts a ZIP archive into `target_dir` safely (replacing existing contents).
/// Automatically strips a single wrapping root folder if all entries share one.
pub fn extract_website_zip(
    zip_bytes: &[u8],
    target_dir: &Path,
    allow_php: bool,
) -> Result<(i64, i64), String> {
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
        if is_blocked_asset_path(&rel, allow_php) {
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

/// Packs a hosted website directory into a re-uploadable `.zip` archive in memory.
pub fn pack_website_zip(site_dir: &Path) -> Result<Vec<u8>, String> {
    if !site_dir.is_dir() {
        return Err("Website directory not found on disk.".into());
    }
    let mut cursor = Cursor::new(Vec::new());
    {
        let mut writer = ZipWriter::new(&mut cursor);
        let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        let mut stack: Vec<PathBuf> = vec![site_dir.to_path_buf()];
        let mut total_bytes: u64 = 0;

        while let Some(dir) = stack.pop() {
            let entries = std::fs::read_dir(&dir).map_err(|e| e.to_string())?;
            for entry in entries.flatten() {
                let path = entry.path();
                let Ok(meta) = std::fs::symlink_metadata(&path) else {
                    continue;
                };
                if meta.file_type().is_symlink() {
                    continue;
                }
                if let Some(name) = path.file_name().and_then(|s| s.to_str()) {
                    if name.starts_with('.') {
                        continue;
                    }
                }
                if meta.is_dir() {
                    stack.push(path);
                } else if meta.is_file() {
                    total_bytes = total_bytes.saturating_add(meta.len());
                    if total_bytes > MAX_WEBSITE_EXTRACTED_BYTES * 2 {
                        return Err(
                            "Website is too large to zip on the fly (>200 MiB uncompressed)."
                                .into(),
                        );
                    }
                    let Ok(rel) = path.strip_prefix(site_dir) else {
                        continue;
                    };
                    let rel_str = rel
                        .components()
                        .filter_map(|c| match c {
                            Component::Normal(s) => s.to_str(),
                            _ => None,
                        })
                        .collect::<Vec<_>>()
                        .join("/");
                    if rel_str.is_empty() {
                        continue;
                    }
                    let bytes = std::fs::read(&path).map_err(|e| e.to_string())?;
                    writer
                        .start_file(&rel_str, opts)
                        .map_err(|e| e.to_string())?;
                    writer.write_all(&bytes).map_err(|e| e.to_string())?;
                }
            }
        }
        writer.finish().map_err(|e| e.to_string())?;
    }
    Ok(cursor.into_inner())
}

pub struct WebsiteRequestContext {
    pub method: Method,
    pub uri: Uri,
    pub headers: HeaderMap,
    pub body: Vec<u8>,
}

fn strip_win_verbatim(p: &Path) -> String {
    let s = p.to_string_lossy().to_string();
    #[cfg(windows)]
    if let Some(stripped) = s.strip_prefix(r"\\?\") {
        return stripped.to_string();
    }
    s
}

fn execute_php_cgi(
    script_path: &Path,
    site_dir: &Path,
    php_bin: &str,
    ctx: &WebsiteRequestContext,
) -> Response {
    let bin = if php_bin.trim().is_empty() {
        "php-cgi"
    } else {
        php_bin.trim()
    };
    let canonical_site = site_dir
        .canonicalize()
        .unwrap_or_else(|_| site_dir.to_path_buf());
    let canonical_script = script_path
        .canonicalize()
        .unwrap_or_else(|_| script_path.to_path_buf());
    // Defense-in-depth: ensure resolved script stays inside canonical_site
    if !canonical_script.starts_with(&canonical_site) {
        return (StatusCode::FORBIDDEN, "Script outside website root").into_response();
    }
    let script_str = strip_win_verbatim(&canonical_script);
    let site_str = strip_win_verbatim(&canonical_site);
    // Standard CGI SCRIPT_NAME must include the resolved script filename (e.g. "/xboxgames/index.php")
    // so PHP's dirname($_SERVER['SCRIPT_NAME']) returns "/xboxgames", matching Apache/Nginx.
    let req_path = ctx.uri.path();
    let mount_prefix = req_path
        .trim_start_matches('/')
        .split('/')
        .next()
        .unwrap_or("");
    let rel_script = canonical_script
        .strip_prefix(&canonical_site)
        .ok()
        .map(|p| {
            p.components()
                .filter_map(|c| match c {
                    Component::Normal(s) => s.to_str(),
                    _ => None,
                })
                .collect::<Vec<_>>()
                .join("/")
        })
        .unwrap_or_default();
    let script_name = if !mount_prefix.is_empty() && !rel_script.is_empty() {
        format!("/{mount_prefix}/{rel_script}")
    } else {
        req_path.to_string()
    };
    let query = ctx.uri.query().unwrap_or("");
    let content_type = ctx
        .headers
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    let cookie = ctx
        .headers
        .get(header::COOKIE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    let host = ctx
        .headers
        .get(header::HOST)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("localhost");
    let ua = ctx
        .headers
        .get(header::USER_AGENT)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");

    let mut cmd = Command::new(bin);
    // Sandbox PHP to this website's directory and disable shell execution functions
    cmd.arg("-d")
        .arg("cgi.force_redirect=0")
        .arg("-d")
        .arg(format!("open_basedir={site_str}"))
        .arg("-d")
        .arg("max_execution_time=15")
        .arg("-d")
        .arg("disable_functions=exec,passthru,shell_exec,system,proc_open,popen,pcntl_exec")
        .current_dir(&site_str)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .env("GATEWAY_INTERFACE", "CGI/1.1")
        .env("REDIRECT_STATUS", "200")
        .env("SERVER_PROTOCOL", "HTTP/1.1")
        .env("REQUEST_METHOD", ctx.method.as_str())
        .env("SCRIPT_FILENAME", &script_str)
        .env("SCRIPT_NAME", &script_name)
        .env("PHP_SELF", &script_name)
        .env("REQUEST_URI", ctx.uri.to_string())
        .env("QUERY_STRING", query)
        .env("CONTENT_TYPE", content_type)
        .env("CONTENT_LENGTH", ctx.body.len().to_string())
        .env("HTTP_HOST", host)
        .env("HTTP_COOKIE", cookie)
        .env("HTTP_USER_AGENT", ua);

    let is_cli_php = Path::new(bin)
        .file_stem()
        .and_then(|s| s.to_str())
        .map(|s| s.eq_ignore_ascii_case("php"))
        .unwrap_or(false);
    if is_cli_php {
        cmd.arg(&script_str);
    }

    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => {
            return (
                StatusCode::BAD_GATEWAY,
                format!("Failed to start PHP binary '{bin}': {e}"),
            )
                .into_response();
        }
    };

    if !ctx.body.is_empty() {
        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(&ctx.body);
        }
    }

    // Enforce hard 15-second timeout so runaway PHP scripts cannot hang worker threads
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(15);
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) => {
                if std::time::Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    return (StatusCode::GATEWAY_TIMEOUT, "PHP script timed out").into_response();
                }
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            Err(e) => {
                return (
                    StatusCode::BAD_GATEWAY,
                    format!("PHP execution failed: {e}"),
                )
                    .into_response();
            }
        }
    }

    let output = match child.wait_with_output() {
        Ok(o) => o,
        Err(e) => {
            return (
                StatusCode::BAD_GATEWAY,
                format!("PHP execution failed: {e}"),
            )
                .into_response();
        }
    };

    let raw = output.stdout;
    if is_cli_php {
        return Response::builder()
            .status(StatusCode::OK)
            .header(header::CONTENT_TYPE, "text/html; charset=utf-8")
            .body(Body::from(raw))
            .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response());
    }

    // Parse CGI headers separated by \r\n\r\n or \n\n
    let (hdr_bytes, body_bytes) = if let Some(pos) = raw.windows(4).position(|w| w == b"\r\n\r\n") {
        (&raw[..pos], &raw[pos + 4..])
    } else if let Some(pos) = raw.windows(2).position(|w| w == b"\n\n") {
        (&raw[..pos], &raw[pos + 2..])
    } else {
        (&[][..], &raw[..])
    };

    let mut status = StatusCode::OK;
    let mut builder = Response::builder();
    let mut has_content_type = false;

    for line in String::from_utf8_lossy(hdr_bytes).lines() {
        if let Some((k, v)) = line.split_once(':') {
            let key = k.trim();
            let val = v.trim();
            if key.eq_ignore_ascii_case("Status") {
                if let Some(code_str) = val.split_whitespace().next() {
                    if let Ok(code) = code_str.parse::<u16>() {
                        if let Ok(sc) = StatusCode::from_u16(code) {
                            status = sc;
                        }
                    }
                }
            } else if let (Ok(hn), Ok(hv)) = (
                HeaderName::from_bytes(key.as_bytes()),
                HeaderValue::from_str(val),
            ) {
                if hn == header::CONTENT_TYPE {
                    has_content_type = true;
                }
                builder = builder.header(hn, hv);
            }
        }
    }

    if !has_content_type {
        builder = builder.header(header::CONTENT_TYPE, "text/html; charset=utf-8");
    }

    builder
        .status(status)
        .body(Body::from(body_bytes.to_vec()))
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

pub fn serve_site_asset(
    site_dir: &Path,
    asset_path: &str,
    allow_php: bool,
    php_bin: &str,
    ctx: &WebsiteRequestContext,
) -> Response {
    let trimmed = asset_path.trim_start_matches('/');
    let mut candidate = if trimmed.is_empty() {
        let html = site_dir.join("index.html");
        let php = site_dir.join("index.php");
        if html.is_file() {
            html
        } else if allow_php && php.is_file() {
            php
        } else {
            html
        }
    } else {
        let Some(rel) = sanitize_relative_path(trimmed) else {
            return (StatusCode::FORBIDDEN, "Invalid asset path").into_response();
        };
        if is_blocked_asset_path(&rel, allow_php) {
            return (
                StatusCode::FORBIDDEN,
                "Blocked asset type (enable PHP in Admin Settings if serving .php files)",
            )
                .into_response();
        }
        let mut p = site_dir.join(&rel);
        if p.is_dir() {
            let html = p.join("index.html");
            let php = p.join("index.php");
            p = if html.is_file() || !allow_php || !php.is_file() {
                html
            } else {
                php
            };
        }
        p
    };

    if !candidate.is_file() {
        // Fallback: if someone requested /foo and foo.php exists when allow_php is enabled
        if allow_php && !trimmed.is_empty() && candidate.extension().is_none() {
            let with_php = candidate.with_extension("php");
            if with_php.is_file() {
                candidate = with_php;
            }
        }
    }

    if !candidate.is_file() {
        return (StatusCode::NOT_FOUND, "Asset not found").into_response();
    }

    let ext = candidate
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();

    if matches!(ext.as_str(), "php" | "phtml") {
        if !allow_php {
            return (
                StatusCode::FORBIDDEN,
                "PHP execution is disabled in Admin Settings",
            )
                .into_response();
        }
        return execute_php_cgi(&candidate, site_dir, php_bin, ctx);
    }

    let Ok(bytes) = std::fs::read(&candidate) else {
        return (StatusCode::NOT_FOUND, "Asset unreadable").into_response();
    };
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
