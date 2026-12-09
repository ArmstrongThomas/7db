use reqwest::multipart::{Form, Part};
use serde::{Deserialize, Serialize};
use url::Url;

use crate::error::{CoreError, RegisterErrorReason};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthResponse {
    pub api_key: String,
    pub tier: String,
    pub usage_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UploadResponse {
    pub url: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryItem {
    pub id: u64,
    pub date: String,
    pub url: String,
    pub original_name: String,
    pub view_count: u64,
    pub thumb_enabled: bool,
}

#[derive(Debug, Clone)]
pub struct ApiClient {
    base_url: Url,
    http: reqwest::Client,
}

impl ApiClient {
    pub fn new(base_url: impl AsRef<str>) -> Result<Self, CoreError> {
        Self::with_proxy(base_url, None)
    }

    pub fn with_proxy(
        base_url: impl AsRef<str>,
        proxy_url: Option<&str>,
    ) -> Result<Self, CoreError> {
        let normalized = normalize_base_url(base_url.as_ref())?;
        let mut builder = reqwest::Client::builder()
            .user_agent(concat!("7DataBin/", env!("CARGO_PKG_VERSION")));
        if let Some(raw_proxy) = proxy_url.map(str::trim).filter(|s| !s.is_empty()) {
            let proxy = reqwest::Proxy::all(raw_proxy)?;
            builder = builder.proxy(proxy);
        }
        let http = builder.build()?;
        Ok(Self {
            base_url: normalized,
            http,
        })
    }

    pub fn base_url(&self) -> &Url {
        &self.base_url
    }

    fn endpoint(&self, path: &str) -> Result<Url, CoreError> {
        self.base_url
            .join(path.trim_start_matches('/'))
            .map_err(|e| CoreError::InvalidServerUrl(e.to_string()))
    }

    /// POST /api/auth with email + password
    pub async fn auth(&self, email: &str, password: &str) -> Result<AuthResponse, CoreError> {
        let url = self.endpoint("api/auth")?;
        let resp = self
            .http
            .post(url)
            .form(&[("e", email), ("p", password)])
            .send()
            .await?;
        let body = resp.text().await?;
        parse_auth_response(&body)
    }

    /// POST /api/auth with email + existing API key
    pub async fn auth_by_key(&self, email: &str, api_key: &str) -> Result<AuthResponse, CoreError> {
        let url = self.endpoint("api/auth")?;
        let resp = self
            .http
            .post(url)
            .form(&[("e", email), ("k", api_key)])
            .send()
            .await?;
        let body = resp.text().await?;
        parse_auth_response(&body)
    }

    /// POST /api/register with email + password + registration access key
    pub async fn register(
        &self,
        email: &str,
        password: &str,
        reg_key: &str,
    ) -> Result<AuthResponse, CoreError> {
        let url = self.endpoint("api/register")?;
        let resp = self
            .http
            .post(url)
            .form(&[
                ("email", email),
                ("password", password),
                ("reg_key", reg_key),
            ])
            .send()
            .await?;
        let body = resp.text().await?;
        parse_register_response(&body)
    }

    /// POST /api/up with multipart fields `k` (api_key) and `f` (file bytes)
    pub async fn upload_bytes(
        &self,
        api_key: &str,
        filename: &str,
        bytes: Vec<u8>,
        mime_type: Option<&str>,
    ) -> Result<UploadResponse, CoreError> {
        if api_key.trim().is_empty() {
            return Err(CoreError::MissingApiKey);
        }
        let url = self.endpoint("api/up")?;
        let mut part = Part::bytes(bytes).file_name(filename.to_string());
        if let Some(mime) = mime_type {
            part = part
                .mime_str(mime)
                .map_err(|e| CoreError::UploadFailed(e.to_string()))?;
        }
        let form = Form::new()
            .text("k", api_key.to_string())
            .part("f", part);

        let resp = self.http.post(url).multipart(form).send().await?;
        let status = resp.status();
        let body = resp.text().await?;
        if !status.is_success() {
            return Err(CoreError::UploadFailed(format!(
                "HTTP {}: {}",
                status.as_u16(),
                body.trim()
            )));
        }
        parse_upload_response(&body)
    }

    /// POST /api/hist with `k` (api_key)
    pub async fn history(&self, api_key: &str) -> Result<Vec<HistoryItem>, CoreError> {
        if api_key.trim().is_empty() {
            return Err(CoreError::MissingApiKey);
        }
        let url = self.endpoint("api/hist")?;
        let resp = self.http.post(url).form(&[("k", api_key)]).send().await?;
        let body = resp.text().await?;
        parse_history_response(&body)
    }

    /// POST /api/del with `k` (api_key) and `i` (file_id)
    pub async fn delete(&self, api_key: &str, file_id: u64) -> Result<Vec<HistoryItem>, CoreError> {
        if api_key.trim().is_empty() {
            return Err(CoreError::MissingApiKey);
        }
        let url = self.endpoint("api/del")?;
        let id_str = file_id.to_string();
        let resp = self
            .http
            .post(url)
            .form(&[("k", api_key), ("i", id_str.as_str())])
            .send()
            .await?;
        let body = resp.text().await?;
        parse_history_response(&body)
    }

    // ---- Full Server Panel API (/web/* via Bearer API key) ----

    pub async fn web_request_str(
        &self,
        api_key: &str,
        method: &str,
        path: &str,
        body: Option<serde_json::Value>,
    ) -> Result<serde_json::Value, CoreError> {
        let m = reqwest::Method::from_bytes(method.trim().to_ascii_uppercase().as_bytes())
            .map_err(|e| CoreError::UploadFailed(format!("Invalid HTTP method: {e}")))?;
        self.web_request_json(api_key, m, path, body).await
    }

    pub async fn web_request_json(
        &self,
        api_key: &str,
        method: reqwest::Method,
        path: &str,
        body: Option<serde_json::Value>,
    ) -> Result<serde_json::Value, CoreError> {
        if api_key.trim().is_empty() {
            return Err(CoreError::MissingApiKey);
        }
        let url = self.endpoint(path)?;
        let mut req = self.http.request(method, url).bearer_auth(api_key.trim());
        if let Some(json_body) = body {
            req = req.json(&json_body);
        }
        let resp = req.send().await?;
        let status = resp.status();
        let text = resp.text().await?;
        if !status.is_success() {
            let msg = if text.trim().is_empty() {
                format!("HTTP {}", status.as_u16())
            } else {
                text.trim().to_string()
            };
            return Err(CoreError::UploadFailed(msg));
        }
        if text.trim().is_empty() {
            return Ok(serde_json::Value::Null);
        }
        serde_json::from_str(&text).map_err(CoreError::Json)
    }

    pub async fn web_publish_website(
        &self,
        api_key: &str,
        slug: &str,
        title: &str,
        zip_filename: &str,
        zip_bytes: Vec<u8>,
    ) -> Result<serde_json::Value, CoreError> {
        if api_key.trim().is_empty() {
            return Err(CoreError::MissingApiKey);
        }
        let url = self.endpoint("web/websites")?;
        let part = Part::bytes(zip_bytes)
            .file_name(zip_filename.to_string())
            .mime_str("application/zip")
            .map_err(|e| CoreError::UploadFailed(e.to_string()))?;
        let form = Form::new()
            .text("slug", slug.to_string())
            .text("title", title.to_string())
            .part("zip", part);

        let resp = self
            .http
            .post(url)
            .bearer_auth(api_key.trim())
            .multipart(form)
            .send()
            .await?;
        let status = resp.status();
        let text = resp.text().await?;
        if !status.is_success() {
            return Err(CoreError::UploadFailed(if text.trim().is_empty() {
                format!("HTTP {}", status.as_u16())
            } else {
                text.trim().to_string()
            }));
        }
        serde_json::from_str(&text).map_err(CoreError::Json)
    }

    pub async fn web_download_bytes(
        &self,
        api_key: &str,
        path: &str,
    ) -> Result<Vec<u8>, CoreError> {
        let rel = path.trim_start_matches('/');
        let url = self
            .base_url
            .join(rel)
            .map_err(|e| CoreError::InvalidServerUrl(e.to_string()))?;
        let resp = self
            .http
            .get(url)
            .bearer_auth(api_key.trim())
            .send()
            .await?;
        let status = resp.status();
        if !status.is_success() {
            let text = resp.text().await.unwrap_or_default();
            return Err(CoreError::UploadFailed(if text.trim().is_empty() {
                format!("HTTP {}", status.as_u16())
            } else {
                text.trim().to_string()
            }));
        }
        let bytes = resp.bytes().await?;
        Ok(bytes.to_vec())
    }
}

pub fn normalize_base_url(raw: &str) -> Result<Url, CoreError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(CoreError::InvalidServerUrl("URL cannot be empty".into()));
    }
    let with_scheme = if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        trimmed.to_string()
    } else {
        format!("https://{trimmed}")
    };
    let mut parsed =
        Url::parse(&with_scheme).map_err(|e| CoreError::InvalidServerUrl(e.to_string()))?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return Err(CoreError::InvalidServerUrl(
            "Only http and https URLs are supported".into(),
        ));
    }
    if !parsed.path().ends_with('/') {
        let new_path = format!("{}/", parsed.path());
        parsed.set_path(&new_path);
    }
    Ok(parsed)
}

pub fn parse_auth_response(body: &str) -> Result<AuthResponse, CoreError> {
    let trimmed = body.trim();
    if trimmed.is_empty() || trimmed == "-1" || trimmed.starts_with("-1,") {
        return Err(CoreError::AuthFailed);
    }
    let parts: Vec<&str> = trimmed.split(',').collect();
    if parts.len() >= 2 && parts[0] == "1" && !parts[1].is_empty() {
        let tier = parts.get(2).copied().unwrap_or("LIFETIME").to_string();
        let usage_bytes = parts
            .get(3)
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(0);
        return Ok(AuthResponse {
            api_key: parts[1].to_string(),
            tier,
            usage_bytes,
        });
    }
    Err(CoreError::UnexpectedResponse(trimmed.to_string()))
}

pub fn parse_register_response(body: &str) -> Result<AuthResponse, CoreError> {
    let trimmed = body.trim();
    if let Some(reason) = trimmed.strip_prefix("-1,") {
        return Err(CoreError::RegisterFailed(RegisterErrorReason::from_code(
            reason,
        )));
    }
    if trimmed == "-1" {
        return Err(CoreError::RegisterFailed(RegisterErrorReason::Unknown(
            String::new(),
        )));
    }
    parse_auth_response(trimmed)
}

pub fn parse_upload_response(body: &str) -> Result<UploadResponse, CoreError> {
    let trimmed = body.trim();
    if trimmed.is_empty() {
        return Err(CoreError::UploadFailed(
            "Server returned an empty response (check API key, file type, or size limit).".into(),
        ));
    }
    let parts: Vec<&str> = trimmed.split(',').collect();
    if parts.len() >= 2 && parts[0] == "0" && !parts[1].is_empty() {
        return Ok(UploadResponse {
            url: parts[1].to_string(),
        });
    }
    Err(CoreError::UploadFailed(format!(
        "Unexpected upload response: {trimmed}"
    )))
}

pub fn parse_history_response(body: &str) -> Result<Vec<HistoryItem>, CoreError> {
    let mut lines = body.lines().map(str::trim).filter(|l| !l.is_empty());
    let Some(_header) = lines.next() else {
        return Ok(Vec::new());
    };

    let mut items = Vec::new();
    for line in lines {
        let parts: Vec<&str> = line.split(',').collect();
        if parts.len() < 6 {
            continue;
        }
        let Ok(id) = parts[0].parse::<u64>() else {
            continue;
        };
        let date = parts[1].to_string();
        let url = parts[2].to_string();
        let thumb_enabled = parts[parts.len() - 1] != "0";
        let view_count = parts[parts.len() - 2].parse::<u64>().unwrap_or(0);
        let original_name = parts[3..parts.len() - 2].join(",");
        items.push(HistoryItem {
            id,
            date,
            url,
            original_name,
            view_count,
            thumb_enabled,
        });
    }
    Ok(items)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_url_adds_scheme_and_trailing_slash() {
        let u = normalize_base_url("7db.pw").unwrap();
        assert_eq!(u.as_str(), "https://7db.pw/");
        let u2 = normalize_base_url("http://localhost:8080/sub").unwrap();
        assert_eq!(u2.as_str(), "http://localhost:8080/sub/");
    }

    #[test]
    fn parses_auth_ok_and_fail() {
        let ok = parse_auth_response("1,deadbeef1234,LIFETIME,0").unwrap();
        assert_eq!(ok.api_key, "deadbeef1234");
        assert_eq!(ok.tier, "LIFETIME");
        assert_eq!(ok.usage_bytes, 0);

        assert!(matches!(parse_auth_response("-1"), Err(CoreError::AuthFailed)));
        assert!(matches!(parse_auth_response(""), Err(CoreError::AuthFailed)));
    }

    #[test]
    fn parses_register_ok_and_reasons() {
        let ok = parse_register_response("1,abcd1234,LIFETIME,0").unwrap();
        assert_eq!(ok.api_key, "abcd1234");

        let err = parse_register_response("-1,invalid_key").unwrap_err();
        assert!(matches!(
            err,
            CoreError::RegisterFailed(RegisterErrorReason::InvalidKey)
        ));

        let exists = parse_register_response("-1,exists").unwrap_err();
        assert!(matches!(
            exists,
            CoreError::RegisterFailed(RegisterErrorReason::Exists)
        ));
    }

    #[test]
    fn parses_upload_ok_and_empty() {
        let ok = parse_upload_response("0,https://7db.pw/abc12.png,-1,-1").unwrap();
        assert_eq!(ok.url, "https://7db.pw/abc12.png");

        assert!(matches!(
            parse_upload_response(""),
            Err(CoreError::UploadFailed(_))
        ));
    }

    #[test]
    fn parses_history_including_commas_in_filename() {
        let body = "3\r\n42,2026-12-09 00:00:00,https://7db.pw/x1.png,hello, world.png,17,1\r\n41,2026-12-08 12:00:00,https://7db.pw/x2.jpg,shot.jpg,0,0\r\n";
        let items = parse_history_response(body).unwrap();
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].id, 42);
        assert_eq!(items[0].original_name, "hello, world.png");
        assert_eq!(items[0].view_count, 17);
        assert!(items[0].thumb_enabled);
        assert_eq!(items[1].id, 41);
        assert_eq!(items[1].original_name, "shot.jpg");
        assert!(!items[1].thumb_enabled);
    }
}
