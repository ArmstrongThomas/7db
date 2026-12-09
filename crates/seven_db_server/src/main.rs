use std::net::SocketAddr;
use std::path::PathBuf;

use seven_db_server::api::AppState;
use seven_db_server::build_router;
use seven_db_server::db::Database;
use seven_db_server::importer::run_legacy_import;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let data_dir = PathBuf::from(
        std::env::var("SEVENDB_DATA_DIR").unwrap_or_else(|_| "./data".to_string()),
    );
    let bind = std::env::var("SEVENDB_BIND").unwrap_or_else(|_| "0.0.0.0:8080".to_string());
    let public_url = std::env::var("SEVENDB_PUBLIC_URL").unwrap_or_else(|_| {
        format!(
            "http://localhost:{}",
            bind.rsplit(':').next().unwrap_or("8080")
        )
    });

    let db_path = data_dir.join("7db.sqlite");
    let uploads_dir = data_dir.join("uploads");
    let websites_dir = data_dir.join("websites");
    let backups_dir = data_dir.join("backups");

    // CLI subcommand: seven_db_server import --sql dump.sql [--uploads-dir DIR] [--websites-dir DIR]
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("import") {
        let mut sql_path: Option<PathBuf> = None;
        let mut uploads_src: Option<PathBuf> = None;
        let mut websites_src: Option<PathBuf> = None;
        let mut i = 2;
        while i < args.len() {
            match args[i].as_str() {
                "--sql" if i + 1 < args.len() => {
                    sql_path = Some(PathBuf::from(&args[i + 1]));
                    i += 2;
                }
                "--uploads-dir" if i + 1 < args.len() => {
                    uploads_src = Some(PathBuf::from(&args[i + 1]));
                    i += 2;
                }
                "--websites-dir" if i + 1 < args.len() => {
                    websites_src = Some(PathBuf::from(&args[i + 1]));
                    i += 2;
                }
                _ => {
                    i += 1;
                }
            }
        }
        let db = Database::open(&db_path, &public_url).expect("failed to open SQLite database");
        match run_legacy_import(
            &db,
            sql_path.as_deref(),
            uploads_src.as_deref(),
            &uploads_dir,
            websites_src.as_deref(),
            &websites_dir,
        ) {
            Ok(summary) => {
                println!(
                    "Import complete!\n  Users imported:     {}\n  Files imported:     {} ({} copied)\n  Mailboxes imported: {}\n  Websites imported:  {}",
                    summary.users_imported,
                    summary.files_imported,
                    summary.files_copied,
                    summary.mailboxes_imported,
                    summary.websites_imported
                );
                return;
            }
            Err(err) => {
                eprintln!("Import failed: {err}");
                std::process::exit(1);
            }
        }
    }

    let db = Database::open(&db_path, &public_url).expect("failed to open SQLite database");
    let state = AppState {
        db,
        uploads_dir,
        websites_dir,
        backups_dir,
    };
    let app = build_router(state);

    let addr: SocketAddr = bind.parse().expect("invalid SEVENDB_BIND address");
    tracing::info!(
        "7DataBin server listening on http://{addr} (data: {})",
        data_dir.display()
    );

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("failed to bind TCP listener");
    axum::serve(listener, app).await.expect("server error");
}
