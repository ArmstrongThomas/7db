# 7DataBin Client (Rust + Tauri v2)

Cross-platform rewrite of the 7DataBin capture & upload client.

## Structure
- `crates/seven_db_core` — OS-agnostic Rust library (typed client for `/api/auth`, `/api/register`, `/api/up`, `/api/hist`, `/api/del`, plus persistent JSON config).
- `crates/seven_db_capture` — Desktop screen/window capture (`xcap`), bounds-clamped region cropping, and PNG/JPEG/WebP encoding.
- `src-tauri` — Tauri v2 shell (desktop tray, global hotkeys, frameless region-snip overlay, clipboard/notifications; desktop-only pieces gated behind `#[cfg(desktop)]` for Android).
- `ui` — Lightweight Vite + TypeScript frontend (`index.html` + `overlay.html`).

## Development
```powershell
# Run workspace unit tests
cargo test --workspace

# Run desktop app in dev mode (hot-reloading UI)
npm --prefix ui run tauri dev

# Build desktop installer/binary
npm --prefix ui run tauri build
```

## Next: Android
All desktop-only dependencies are isolated behind `#[cfg(desktop)]`. Once the Android SDK/NDK is configured, initialize Android with:
```powershell
npm --prefix ui exec tauri android init
```
