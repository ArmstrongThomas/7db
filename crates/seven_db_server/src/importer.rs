use std::collections::HashMap;
use std::path::Path;

use crate::db::Database;

#[derive(Debug, Default)]
pub struct ImportSummary {
    pub users_imported: usize,
    pub files_imported: usize,
    pub files_copied: usize,
    pub mailboxes_imported: usize,
    pub websites_imported: usize,
}

/// Imports an existing PHP/MySQL `puush-patcher` deployment into `seven_db_server`:
/// - Parses `INSERT INTO accounts ...`, `INSERT INTO files ...`, `INSERT INTO mail_accounts ...`
///   from a standard `mysqldump` `.sql` file.
/// - Preserves original PHP `$2y$` bcrypt password hashes, API keys, slugs, view counts, and dates.
/// - Copies uploaded files from `uploads_src` (if provided) into `uploads_dst`.
/// - Copies hosted websites from `websites_src` (if provided) into `websites_dst`.
pub fn run_legacy_import(
    db: &Database,
    sql_path: Option<&Path>,
    uploads_src: Option<&Path>,
    uploads_dst: &Path,
    websites_src: Option<&Path>,
    websites_dst: &Path,
) -> Result<ImportSummary, String> {
    let mut summary = ImportSummary::default();
    let mut apikey_to_user_id: HashMap<String, i64> = HashMap::new();
    let mut first_admin_id: Option<i64> = None;

    if let Some(sql_file) = sql_path {
        let sql = std::fs::read_to_string(sql_file)
            .map_err(|e| format!("Could not read SQL dump {}: {e}", sql_file.display()))?;

        // 1. Import accounts
        for (cols, row) in extract_table_inserts(&sql, "accounts") {
            let map = zip_row(&cols, &row);
            let email = map.get("email").cloned().unwrap_or_default();
            let password = map.get("password").cloned().unwrap_or_default();
            let apikey = map.get("apikey").cloned().unwrap_or_default();
            if email.is_empty() || apikey.is_empty() {
                continue;
            }
            let role = map.get("role").map(String::as_str).unwrap_or("user");
            let is_banned = map
                .get("is_banned")
                .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
                .unwrap_or(false);
            let theme = map.get("theme").map(String::as_str).unwrap_or("earth-dark");
            let created_at = map
                .get("created_at")
                .map(String::as_str)
                .filter(|s| !s.is_empty())
                .unwrap_or("2026-01-01 00:00:00");

            if let Ok(uid) = db.import_user_raw(&email, &password, &apikey, role, is_banned, theme, created_at) {
                apikey_to_user_id.insert(apikey, uid);
                if first_admin_id.is_none() || matches!(role, "admin" | "dev") {
                    first_admin_id = Some(uid);
                }
                summary.users_imported += 1;
            }
        }

        // 2. Import files
        std::fs::create_dir_all(uploads_dst).map_err(|e| e.to_string())?;
        for (cols, row) in extract_table_inserts(&sql, "files") {
            let map = zip_row(&cols, &row);
            let apikey = map.get("apikey").cloned().unwrap_or_default();
            let Some(&user_id) = apikey_to_user_id.get(&apikey) else {
                continue;
            };
            let slug = map.get("name").cloned().unwrap_or_default();
            let orig = map
                .get("orginalname")
                .or_else(|| map.get("originalname"))
                .cloned()
                .unwrap_or_else(|| slug.clone());
            if slug.is_empty() {
                continue;
            }
            let ext = Path::new(&orig)
                .extension()
                .and_then(|s| s.to_str())
                .map(|s| s.to_ascii_lowercase())
                .unwrap_or_else(|| "bin".to_string());
            let mime = mime_guess::from_ext(&ext)
                .first_or_octet_stream()
                .essence_str()
                .to_string();
            let view_count: i64 = map
                .get("viewcount")
                .and_then(|v| v.parse().ok())
                .unwrap_or(0);
            let mut size_bytes: i64 = map
                .get("size")
                .or_else(|| map.get("file_size"))
                .and_then(|v| v.parse().ok())
                .unwrap_or(0);
            let date = map
                .get("date")
                .cloned()
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "2026-01-01 00:00:00".to_string());
            let deleted_at = map
                .get("deleted_at")
                .filter(|s| !s.is_empty())
                .cloned()
                .or_else(|| {
                    if map.get("status").map(String::as_str) == Some("deleted") {
                        Some(date.clone())
                    } else {
                        None
                    }
                });

            // Copy file from uploads_src if present
            if let Some(src_dir) = uploads_src {
                let fname = format!("{slug}.{ext}");
                let src_path = src_dir.join(&fname);
                let dst_path = uploads_dst.join(&fname);
                if src_path.is_file() {
                    if size_bytes == 0 {
                        size_bytes = src_path.metadata().map(|m| m.len() as i64).unwrap_or(0);
                    }
                    if !dst_path.exists() && std::fs::copy(&src_path, &dst_path).is_ok() {
                        summary.files_copied += 1;
                    }
                }
            }

            if let Ok(inserted) = db.import_file_raw(
                user_id,
                &slug,
                &ext,
                &orig,
                &mime,
                size_bytes,
                view_count,
                &date,
                deleted_at.as_deref(),
            ) {
                if inserted {
                    summary.files_imported += 1;
                }
            }
        }

        // 3. Import mail_accounts
        for (cols, row) in extract_table_inserts(&sql, "mail_accounts") {
            let map = zip_row(&cols, &row);
            let sid = map.get("stalwart_account_id").cloned().unwrap_or_default();
            let email = map.get("email").cloned().unwrap_or_default();
            if sid.is_empty() || email.is_empty() {
                continue;
            }
            let local_part = map
                .get("local_part")
                .cloned()
                .unwrap_or_else(|| email.split('@').next().unwrap_or("").to_string());
            let domain_name = map
                .get("domain_name")
                .cloned()
                .unwrap_or_else(|| email.split('@').nth(1).unwrap_or("").to_string());
            let display = map.get("display_name").filter(|s| !s.is_empty()).map(String::as_str);
            let owner = map.get("owner_7db_email").filter(|s| !s.is_empty()).map(String::as_str);
            let creator = map.get("created_by_7db_email").filter(|s| !s.is_empty()).map(String::as_str);

            if db
                .upsert_mail_account(&sid, &email, &local_part, &domain_name, display, owner, creator)
                .is_ok()
            {
                summary.mailboxes_imported += 1;
            }
        }
    }

    // 4. Import hosted websites directory (if provided)
    if let (Some(src_root), Some(owner_id)) = (websites_src, first_admin_id) {
        if src_root.is_dir() {
            std::fs::create_dir_all(websites_dst).map_err(|e| e.to_string())?;
            if let Ok(entries) = std::fs::read_dir(src_root) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if !path.is_dir() {
                        continue;
                    }
                    let Some(slug) = path.file_name().and_then(|s| s.to_str()) else {
                        continue;
                    };
                    if crate::websites::validate_site_slug(slug).is_err() {
                        continue;
                    }
                    let dst = websites_dst.join(slug);
                    let (files, bytes) = copy_dir_recursive(&path, &dst).unwrap_or((0, 0));
                    if files > 0 && db.upsert_website(owner_id, slug, slug, files, bytes).is_ok() {
                        summary.websites_imported += 1;
                    }
                }
            }
        }
    }

    Ok(summary)
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<(i64, i64), std::io::Error> {
    std::fs::create_dir_all(dst)?;
    let mut files = 0i64;
    let mut bytes = 0i64;
    for entry in std::fs::read_dir(src)? {
        let entry = entry?;
        let p = entry.path();
        let target = dst.join(entry.file_name());
        if p.is_dir() {
            let (f, b) = copy_dir_recursive(&p, &target)?;
            files += f;
            bytes += b;
        } else if p.is_file() {
            let n = std::fs::copy(&p, &target)?;
            files += 1;
            bytes += n as i64;
        }
    }
    Ok((files, bytes))
}

fn zip_row(cols: &[String], vals: &[Option<String>]) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for (k, v) in cols.iter().zip(vals.iter()) {
        if let Some(val) = v {
            map.insert(k.to_ascii_lowercase(), val.clone());
        }
    }
    map
}

/// Lightweight parser for `INSERT INTO `table` (`col1`, `col2`) VALUES (...), (...);` statements.
pub fn extract_table_inserts(sql: &str, table: &str) -> Vec<(Vec<String>, Vec<Option<String>>)> {
    let mut out = Vec::new();
    let needle_backtick = format!("INSERT INTO `{table}`");
    let needle_plain = format!("INSERT INTO {table}");

    for stmt in sql.split(";\n") {
        let trimmed = stmt.trim();
        let rest = if let Some(idx) = trimmed.find(&needle_backtick) {
            &trimmed[idx + needle_backtick.len()..]
        } else if let Some(idx) = trimmed.find(&needle_plain) {
            &trimmed[idx + needle_plain.len()..]
        } else {
            continue;
        };

        let Some(val_pos) = rest.to_ascii_uppercase().find("VALUES") else {
            continue;
        };
        let col_part = rest[..val_pos].trim();
        let cols: Vec<String> = if col_part.starts_with('(') && col_part.ends_with(')') {
            col_part[1..col_part.len() - 1]
                .split(',')
                .map(|c| c.trim().trim_matches('`').to_string())
                .collect()
        } else {
            // Default column order for dumps without explicit column lists
            match table {
                "accounts" => vec!["email", "password", "apikey", "domain"]
                    .into_iter()
                    .map(String::from)
                    .collect(),
                "files" => vec![
                    "id",
                    "apikey",
                    "name",
                    "orginalname",
                    "thumbenabled",
                    "date",
                    "viewcount",
                ]
                .into_iter()
                .map(String::from)
                .collect(),
                _ => continue,
            }
        };

        let values_str = rest[val_pos + 6..].trim().trim_end_matches(';');
        for tuple in parse_sql_tuples(values_str) {
            out.push((cols.clone(), tuple));
        }
    }
    out
}

fn parse_sql_tuples(input: &str) -> Vec<Vec<Option<String>>> {
    let mut rows = Vec::new();
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        while i < chars.len() && chars[i] != '(' {
            i += 1;
        }
        if i >= chars.len() {
            break;
        }
        i += 1; // skip '('
        let mut fields = Vec::new();
        loop {
            while i < chars.len() && chars[i].is_whitespace() {
                i += 1;
            }
            if i >= chars.len() || chars[i] == ')' {
                i += 1;
                break;
            }
            if chars[i] == '\'' {
                i += 1;
                let mut buf = String::new();
                while i < chars.len() {
                    if chars[i] == '\\' && i + 1 < chars.len() {
                        let next = chars[i + 1];
                        match next {
                            'n' => buf.push('\n'),
                            'r' => buf.push('\r'),
                            't' => buf.push('\t'),
                            _ => buf.push(next),
                        }
                        i += 2;
                    } else if chars[i] == '\'' {
                        if i + 1 < chars.len() && chars[i + 1] == '\'' {
                            buf.push('\'');
                            i += 2;
                        } else {
                            i += 1;
                            break;
                        }
                    } else {
                        buf.push(chars[i]);
                        i += 1;
                    }
                }
                fields.push(Some(buf));
            } else {
                let mut token = String::new();
                while i < chars.len() && chars[i] != ',' && chars[i] != ')' {
                    token.push(chars[i]);
                    i += 1;
                }
                let t = token.trim();
                if t.eq_ignore_ascii_case("NULL") {
                    fields.push(None);
                } else {
                    fields.push(Some(t.to_string()));
                }
            }
            while i < chars.len() && chars[i].is_whitespace() {
                i += 1;
            }
            if i < chars.len() && chars[i] == ',' {
                i += 1;
            } else if i < chars.len() && chars[i] == ')' {
                i += 1;
                break;
            }
        }
        if !fields.is_empty() {
            rows.push(fields);
        }
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn imports_mysql_dump_preserving_bcrypt_hash_apikey_and_files() {
        let dir = tempdir().unwrap();
        let db = Database::open(&dir.path().join("7db.sqlite"), "https://7db.pw").unwrap();
        let hash = bcrypt::hash("legacyPass!", 4).unwrap().replace("$2b$", "$2y$");

        let dump = format!(
            "INSERT INTO `accounts` (`email`, `password`, `apikey`, `role`, `is_banned`, `theme`) VALUES ('tom@7db.pw', '{hash}', 'deadbeef12345678', 'dev', 0, 'terminal');\n\
             INSERT INTO `files` (`id`, `apikey`, `name`, `orginalname`, `date`, `viewcount`) VALUES (1, 'deadbeef12345678', 'abc123', 'demo.png', '2026-09-01 12:00:00', 42);\n"
        );
        let sql_path = dir.path().join("dump.sql");
        std::fs::write(&sql_path, dump).unwrap();

        let src_uploads = dir.path().join("old_uploads");
        std::fs::create_dir_all(&src_uploads).unwrap();
        std::fs::write(src_uploads.join("abc123.png"), b"PNGDATA").unwrap();

        let dst_uploads = dir.path().join("uploads");
        let summary = run_legacy_import(
            &db,
            Some(&sql_path),
            Some(&src_uploads),
            &dst_uploads,
            None,
            &dir.path().join("websites"),
        )
        .unwrap();

        assert_eq!(summary.users_imported, 1);
        assert_eq!(summary.files_imported, 1);
        assert_eq!(summary.files_copied, 1);

        // Verify legacy PHP $2y$ bcrypt password still authenticates and upgrades cleanly
        let user = db.authenticate_password("tom@7db.pw", "legacyPass!").unwrap();
        assert_eq!(user.role, "admin");
        assert_eq!(user.api_key, "deadbeef12345678");

        let file = db.get_file_by_slug("abc123").unwrap();
        assert_eq!(file.original_name, "demo.png");
        assert_eq!(file.view_count, 42);
        assert!(dst_uploads.join("abc123.png").is_file());
    }
}
