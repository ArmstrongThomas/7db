use std::net::SocketAddr;
use std::path::PathBuf;

use seven_db_server::api::AppState;
use seven_db_server::build_router;
use seven_db_server::db::Database;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let bind = std::env::var("SEVENDB_BIND").unwrap_or_else(|_| "0.0.0.0:8080".to_string());
    let data_dir = PathBuf::from(
        std::env::var("SEVENDB_DATA_DIR").unwrap_or_else(|_| "./data".to_string()),
    );
    let public_url = std::env::var("SEVENDB_PUBLIC_URL")
        .unwrap_or_else(|_| format!("http://localhost:{}", bind.rsplit(':').next().unwrap_or("8080")));

    let db_path = data_dir.join("7db.sqlite");
    let uploads_dir = data_dir.join("uploads");
    let db = Database::open(&db_path, &public_url).expect("failed to open SQLite database");

    let state = AppState { db, uploads_dir };
    let app = build_router(state);

    let addr: SocketAddr = bind.parse().expect("invalid SEVENDB_BIND address");
    tracing::info!("7DataBin server listening on http://{addr} (data: {})", data_dir.display());

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("failed to bind TCP listener");
    axum::serve(listener, app).await.expect("server error");
}
