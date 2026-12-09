use serde::{Deserialize, Serialize};

use crate::error::CoreError;

pub const DEFAULT_UPDATE_REPO: &str = "ArmstrongThomas/7db";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReleaseAsset {
    pub name: String,
    pub download_url: String,
    pub size: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateCheckResult {
    pub current_version: String,
    pub latest_version: Option<String>,
    pub update_available: bool,
    pub release_name: Option<String>,
    pub release_url: Option<String>,
    pub download_url: Option<String>,
    pub asset_name: Option<String>,
    pub notes: Option<String>,
    pub published_at: Option<String>,
}

#[derive(Debug, Deserialize)]
struct GhRelease {
    tag_name: String,
    name: Option<String>,
    html_url: String,
    body: Option<String>,
    published_at: Option<String>,
    #[serde(default)]
    assets: Vec<GhAsset>,
}

#[derive(Debug, Deserialize)]
struct GhAsset {
    name: String,
    browser_download_url: String,
    size: u64,
}

pub async fn check_github_release(
    repo: &str,
    current_version: &str,
    proxy_url: Option<&str>,
) -> Result<UpdateCheckResult, CoreError> {
    let trimmed_repo = repo.trim().trim_matches('/');
    if !trimmed_repo.contains('/') {
        return Err(CoreError::InvalidServerUrl(format!(
            "Invalid GitHub repository '{repo}' (expected owner/name)"
        )));
    }

    let url = format!("https://api.github.com/repos/{trimmed_repo}/releases/latest");
    let mut builder = reqwest::Client::builder()
        .user_agent(concat!("7DataBin/", env!("CARGO_PKG_VERSION")));
    if let Some(raw_proxy) = proxy_url.map(str::trim).filter(|s| !s.is_empty()) {
        builder = builder.proxy(reqwest::Proxy::all(raw_proxy)?);
    }
    let http = builder.build()?;

    let resp = http
        .get(url)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await?;

    // A brand-new repo with no published releases returns 404 from /releases/latest.
    if resp.status() == reqwest::StatusCode::NOT_FOUND {
        return Ok(UpdateCheckResult {
            current_version: current_version.to_string(),
            latest_version: None,
            update_available: false,
            release_name: None,
            release_url: Some(format!("https://github.com/{trimmed_repo}/releases")),
            download_url: None,
            asset_name: None,
            notes: None,
            published_at: None,
        });
    }

    let resp = resp.error_for_status()?;
    let release: GhRelease = resp.json().await?;
    Ok(evaluate_release(current_version, release, false))
}

pub async fn check_github_server_release(
    repo: &str,
    current_version: &str,
    proxy_url: Option<&str>,
) -> Result<UpdateCheckResult, CoreError> {
    let trimmed_repo = repo.trim().trim_matches('/');
    if !trimmed_repo.contains('/') {
        return Err(CoreError::InvalidServerUrl(format!(
            "Invalid GitHub repository '{repo}' (expected owner/name)"
        )));
    }

    let url = format!("https://api.github.com/repos/{trimmed_repo}/releases/latest");
    let mut builder = reqwest::Client::builder()
        .user_agent(concat!("7DataBin/", env!("CARGO_PKG_VERSION")));
    if let Some(raw_proxy) = proxy_url.map(str::trim).filter(|s| !s.is_empty()) {
        builder = builder.proxy(reqwest::Proxy::all(raw_proxy)?);
    }
    let http = builder.build()?;
    let resp = http
        .get(url)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await?;

    if resp.status() == reqwest::StatusCode::NOT_FOUND {
        return Ok(UpdateCheckResult {
            current_version: current_version.to_string(),
            latest_version: None,
            update_available: false,
            release_name: None,
            release_url: Some(format!("https://github.com/{trimmed_repo}/releases")),
            download_url: None,
            asset_name: None,
            notes: None,
            published_at: None,
        });
    }

    let resp = resp.error_for_status()?;
    let release: GhRelease = resp.json().await?;
    Ok(evaluate_release(current_version, release, true))
}

pub async fn download_asset_bytes(
    download_url: &str,
    proxy_url: Option<&str>,
) -> Result<Vec<u8>, CoreError> {
    let mut builder = reqwest::Client::builder()
        .user_agent(concat!("7DataBin/", env!("CARGO_PKG_VERSION")));
    if let Some(raw_proxy) = proxy_url.map(str::trim).filter(|s| !s.is_empty()) {
        builder = builder.proxy(reqwest::Proxy::all(raw_proxy)?);
    }
    let http = builder.build()?;
    let resp = http.get(download_url).send().await?.error_for_status()?;
    Ok(resp.bytes().await?.to_vec())
}

fn evaluate_release(
    current_version: &str,
    release: GhRelease,
    for_server: bool,
) -> UpdateCheckResult {
    let latest_clean = release
        .tag_name
        .trim()
        .trim_start_matches(['v', 'V'])
        .to_string();
    let update_available = is_newer_version(current_version, &latest_clean);

    let assets: Vec<ReleaseAsset> = release
        .assets
        .into_iter()
        .map(|a| ReleaseAsset {
            name: a.name,
            download_url: a.browser_download_url,
            size: a.size,
        })
        .collect();

    let picked = if for_server {
        pick_server_asset(&assets)
    } else {
        pick_platform_asset(&assets)
    };
    let asset_name = picked.map(|a| a.name.clone());
    let download_url = picked
        .map(|a| a.download_url.clone())
        .or_else(|| Some(release.html_url.clone()));

    UpdateCheckResult {
        current_version: current_version.to_string(),
        latest_version: Some(latest_clean),
        update_available,
        release_name: release.name,
        release_url: Some(release.html_url),
        download_url,
        asset_name,
        notes: release.body,
        published_at: release.published_at,
    }
}

fn pick_server_asset(assets: &[ReleaseAsset]) -> Option<&ReleaseAsset> {
    #[cfg(target_os = "windows")]
    let target = "seven_db_server-windows";
    #[cfg(target_os = "linux")]
    let target = "seven_db_server-linux";
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    let target = "seven_db_server";

    assets
        .iter()
        .find(|a| a.name.to_ascii_lowercase().starts_with(target))
}

fn pick_platform_asset(assets: &[ReleaseAsset]) -> Option<&ReleaseAsset> {
    #[cfg(target_os = "windows")]
    let suffixes = ["-setup.exe", ".msi", ".exe"];
    #[cfg(target_os = "linux")]
    let suffixes = [".AppImage", ".deb", ".rpm", ".tar.gz"];
    #[cfg(target_os = "macos")]
    let suffixes = [".dmg", ".app.tar.gz"];
    #[cfg(target_os = "android")]
    let suffixes = [".apk"];
    #[cfg(not(any(
        target_os = "windows",
        target_os = "linux",
        target_os = "macos",
        target_os = "android"
    )))]
    let suffixes: [&str; 0] = [];

    for suffix in suffixes {
        let lower_suffix = suffix.to_ascii_lowercase();
        if let Some(asset) = assets.iter().find(|a| {
            let lower = a.name.to_ascii_lowercase();
            !lower.starts_with("seven_db_server") && lower.ends_with(&lower_suffix)
        }) {
            return Some(asset);
        }
    }
    None
}

pub fn parse_semver(raw: &str) -> Option<(u64, u64, u64)> {
    let clean = raw
        .trim()
        .trim_start_matches(['v', 'V'])
        .split(['-', '+'])
        .next()?;
    let mut parts = clean.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    let patch = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    Some((major, minor, patch))
}

pub fn is_newer_version(current: &str, candidate: &str) -> bool {
    match (parse_semver(current), parse_semver(candidate)) {
        (Some(cur), Some(cand)) => cand > cur,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_semver_versions() {
        assert!(is_newer_version("0.1.0", "0.2.0"));
        assert!(is_newer_version("0.1.0", "v0.1.1"));
        assert!(is_newer_version("1.2.3", "2.0.0-beta.1"));
        assert!(!is_newer_version("0.2.0", "0.2.0"));
        assert!(!is_newer_version("0.2.0", "0.1.9"));
        assert!(!is_newer_version("0.1.0", "not-a-version"));
    }
}
