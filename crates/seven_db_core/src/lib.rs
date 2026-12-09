pub mod api;
pub mod config;
pub mod error;
pub mod updater;

pub use api::{ApiClient, AuthResponse, HistoryItem, UploadResponse};
pub use config::{CaptureFormat, ClientConfig, HotkeyConfig, SoundEffect};
pub use error::{CoreError, RegisterErrorReason};
pub use updater::{
    check_github_release, check_github_server_release, download_asset_bytes, UpdateCheckResult,
    DEFAULT_UPDATE_REPO,
};
