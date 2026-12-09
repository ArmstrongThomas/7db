use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::db::ServerSettings;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StalwartDomain {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StalwartDirectoryAccount {
    pub id: String,
    pub email: String,
    pub display_name: String,
    pub domain: String,
}

#[derive(Clone)]
pub struct StalwartClient {
    api_url: String,
    token: String,
    excluded_domains: Vec<String>,
    http: reqwest::Client,
}

impl StalwartClient {
    pub fn from_settings(settings: &ServerSettings) -> Result<Self, String> {
        if !settings.mail_enabled() {
            return Err("Stalwart mail integration is not configured in Admin Settings.".into());
        }
        let http = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(12))
            .build()
            .map_err(|e| e.to_string())?;
        Ok(Self {
            api_url: settings.stalwart_api_url.trim_end_matches('/').to_string(),
            token: settings.stalwart_api_token.clone(),
            excluded_domains: settings
                .stalwart_excluded_domains
                .iter()
                .map(|d| d.to_ascii_lowercase())
                .collect(),
            http,
        })
    }

    async fn jmap_call(&self, method_calls: Value) -> Result<Value, String> {
        let payload = json!({
            "using": ["urn:ietf:params:jmap:core", "urn:stalwart:jmap"],
            "methodCalls": method_calls,
        });
        let resp = self
            .http
            .post(&self.api_url)
            .bearer_auth(&self.token)
            .header("Accept", "application/json")
            .json(&payload)
            .send()
            .await
            .map_err(|e| format!("Could not reach Stalwart server: {e}"))?;

        let status = resp.status();
        let data: Value = resp
            .json()
            .await
            .map_err(|e| format!("Invalid JSON from Stalwart: {e}"))?;

        if !status.is_success() {
            let detail = data["detail"]
                .as_str()
                .or_else(|| data["title"].as_str())
                .unwrap_or("Stalwart rejected the request");
            return Err(format!("Stalwart HTTP {}: {detail}", status.as_u16()));
        }
        Ok(data)
    }

    pub async fn list_domains(&self) -> Result<Vec<StalwartDomain>, String> {
        let data = self
            .jmap_call(json!([
                ["x:Domain/query", {}, "d0"],
                ["x:Domain/get", { "#ids": { "resultOf": "d0", "name": "x:Domain/query", "path": "/ids" } }, "d1"]
            ]))
            .await?;

        let mut out = Vec::new();
        if let Some(list) = data["methodResponses"][1][1]["list"].as_array() {
            for item in list {
                let id = item["id"].as_str().unwrap_or_default().to_string();
                let name = item["name"]
                    .as_str()
                    .unwrap_or_default()
                    .to_ascii_lowercase();
                if !name.is_empty() && !self.excluded_domains.contains(&name) {
                    out.push(StalwartDomain { id, name });
                }
            }
        }
        out.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(out)
    }

    pub async fn list_directory_accounts(&self) -> Result<Vec<StalwartDirectoryAccount>, String> {
        let data = self
            .jmap_call(json!([
                ["x:Account/query", { "filter": { "type": "individual" } }, "a0"],
                ["x:Account/get", { "#ids": { "resultOf": "a0", "name": "x:Account/query", "path": "/ids" } }, "a1"]
            ]))
            .await?;

        let mut out = Vec::new();
        if let Some(list) = data["methodResponses"][1][1]["list"].as_array() {
            for item in list {
                let id = item["id"].as_str().unwrap_or_default().to_string();
                let email = item["emails"]
                    .as_array()
                    .and_then(|arr| arr.first())
                    .and_then(|v| v.as_str())
                    .or_else(|| item["name"].as_str())
                    .unwrap_or_default()
                    .to_ascii_lowercase();
                let Some((_, domain)) = email.split_once('@') else {
                    continue;
                };
                if self.excluded_domains.contains(&domain.to_string()) {
                    continue;
                }
                let display_name = item["description"]
                    .as_str()
                    .unwrap_or("")
                    .to_string();
                out.push(StalwartDirectoryAccount {
                    id,
                    email: email.clone(),
                    display_name,
                    domain: domain.to_string(),
                });
            }
        }
        out.sort_by(|a, b| a.email.cmp(&b.email));
        Ok(out)
    }

    pub async fn create_account(
        &self,
        email: &str,
        display_name: &str,
        password: &str,
    ) -> Result<String, String> {
        let data = self
            .jmap_call(json!([
                [
                    "x:Account/set",
                    {
                        "create": {
                            "c1": {
                                "type": "individual",
                                "name": email,
                                "description": display_name,
                                "emails": [email],
                                "secrets": [password],
                                "roles": ["user"]
                            }
                        }
                    },
                    "m0"
                ]
            ]))
            .await?;

        if let Some(id) = data["methodResponses"][0][1]["created"]["c1"]["id"].as_str() {
            return Ok(id.to_string());
        }
        let err = data["methodResponses"][0][1]["notCreated"]["c1"]["description"]
            .as_str()
            .or_else(|| data["methodResponses"][0][1]["notCreated"]["c1"]["type"].as_str())
            .unwrap_or("Stalwart failed to create mailbox");
        Err(err.to_string())
    }

    pub async fn update_display_name(
        &self,
        stalwart_id: &str,
        display_name: &str,
    ) -> Result<(), String> {
        let data = self
            .jmap_call(json!([
                [
                    "x:Account/set",
                    {
                        "update": {
                            stalwart_id: {
                                "description": display_name
                            }
                        }
                    },
                    "m0"
                ]
            ]))
            .await?;
        if data["methodResponses"][0][1]["notUpdated"]
            .as_object()
            .map(|m| !m.is_empty())
            .unwrap_or(false)
        {
            return Err("Stalwart rejected display name update".into());
        }
        Ok(())
    }

    pub async fn update_password(
        &self,
        stalwart_id: &str,
        new_password: &str,
    ) -> Result<(), String> {
        let data = self
            .jmap_call(json!([
                [
                    "x:Account/set",
                    {
                        "update": {
                            stalwart_id: {
                                "secrets": [new_password]
                            }
                        }
                    },
                    "m0"
                ]
            ]))
            .await?;
        if data["methodResponses"][0][1]["notUpdated"]
            .as_object()
            .map(|m| !m.is_empty())
            .unwrap_or(false)
        {
            return Err("Stalwart rejected password update".into());
        }
        Ok(())
    }

    pub async fn delete_account(&self, stalwart_id: &str) -> Result<(), String> {
        let data = self
            .jmap_call(json!([
                [
                    "x:Account/set",
                    {
                        "destroy": [stalwart_id]
                    },
                    "m0"
                ]
            ]))
            .await?;
        if data["methodResponses"][0][1]["notDestroyed"]
            .as_object()
            .map(|m| !m.is_empty())
            .unwrap_or(false)
        {
            return Err("Stalwart rejected mailbox deletion".into());
        }
        Ok(())
    }
}
