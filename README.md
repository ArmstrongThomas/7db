# 7DataBin (Cross-Platform Client & Self-Hostable Server)

Cross-platform Rust + Tauri v2 capture/upload client **and** a single-binary open-source self-hostable Rust + Axum + SQLite file-hosting server.

## Workspace Structure
- `crates/seven_db_core` — OS-agnostic Rust library (typed client for `/api/auth`, `/api/register`, `/api/up`, `/api/hist`, `/api/del`, GitHub update checker, persistent config).
- `crates/seven_db_capture` — Cross-platform desktop screen/window capture (`xcap`), multi-monitor compositing, region cropping, and PNG/JPEG/WebP encoding.
- `crates/seven_db_server` — Open-source self-hostable server (Axum + SQLite + Argon2) with full client API compatibility, built-in web dashboard, and live Admin Panel.
- `src-tauri` — Tauri v2 desktop & mobile shell (pre-warmed multi-monitor region snip + annotation/redact tools, global hotkeys, system tray, clipboard/file upload, OS context menu, autostart, sound alerts).
- `ui` — Lightweight Vite + TypeScript frontend (`index.html` + `overlay.html`).

## Running the Desktop Client
```powershell
# Run workspace tests (client + server)
cargo test --workspace

# Run desktop app in dev mode (from repo root)
.\ui\node_modules\.bin\tauri dev

# Build desktop installer (from repo root)
.\ui\node_modules\.bin\tauri build
```

## Self-Hosting the Server
### Single Binary
```powershell
$env:SEVENDB_PUBLIC_URL = "https://files.example.com"
cargo run --release -p seven_db_server
```
Open `http://localhost:8080` — the **first account registered automatically becomes Server Admin**, unlocking the **Admin Panel** to configure allowed file types, max upload size, registration mode/key, short link length, and users live without restarting.

### Docker Compose
```bash
docker compose up -d
```

## Android
Download the prebuilt `7DataBin-android-arm64.apk` from [GitHub Releases](https://github.com/ArmstrongThomas/7db/releases), or see [docs/ANDROID_SHARE_SETUP.md](docs/ANDROID_SHARE_SETUP.md) to build locally with `ACTION_SEND` share-sheet support.
