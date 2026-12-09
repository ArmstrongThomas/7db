use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RegisterErrorReason {
    BadMethod,
    InvalidEmail,
    WeakPassword,
    InvalidKey,
    Exists,
    ServerError,
    Unknown(String),
}

impl RegisterErrorReason {
    pub fn from_code(code: &str) -> Self {
        match code.trim() {
            "bad_method" => Self::BadMethod,
            "invalid_email" => Self::InvalidEmail,
            "weak_password" => Self::WeakPassword,
            "invalid_key" => Self::InvalidKey,
            "exists" => Self::Exists,
            "server_error" => Self::ServerError,
            other => Self::Unknown(other.to_string()),
        }
    }

    pub fn message(&self) -> &'static str {
        match self {
            Self::BadMethod => "Server rejected request method.",
            Self::InvalidEmail => "Please enter a valid email address.",
            Self::WeakPassword => "Password must be at least 6 characters.",
            Self::InvalidKey => "Invalid registration key.",
            Self::Exists => "An account with this email already exists.",
            Self::ServerError => "Server error while creating account.",
            Self::Unknown(_) => "Registration failed.",
        }
    }
}

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("Invalid server URL: {0}")]
    InvalidServerUrl(String),

    #[error("Not signed in (missing API key)")]
    MissingApiKey,

    #[error("Authentication failed. Check your email, password, or API key.")]
    AuthFailed,

    #[error("Registration failed: {}", .0.message())]
    RegisterFailed(RegisterErrorReason),

    #[error("Upload failed: {0}")]
    UploadFailed(String),

    #[error("Unexpected server response: {0}")]
    UnexpectedResponse(String),

    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Config JSON error: {0}")]
    Json(#[from] serde_json::Error),
}
