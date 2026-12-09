pub mod api;
pub mod db;
pub mod importer;
pub mod previews;
pub mod stalwart;
pub mod web_ui;
pub mod websites;

use axum::extract::{DefaultBodyLimit, Request};
use axum::http::{HeaderValue, Method};
use axum::middleware::{self, Next};
use axum::response::Response;
use axum::routing::{any, delete, get, patch, post, put};
use axum::Router;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;

use crate::api::AppState;

async fn security_headers(req: Request, next: Next) -> Response {
    let path = req.uri().path().to_string();
    let mut resp = next.run(req).await;
    let hdrs = resp.headers_mut();
    hdrs.entry("x-content-type-options")
        .or_insert_with(|| HeaderValue::from_static("nosniff"));
    hdrs.entry("referrer-policy")
        .or_insert_with(|| HeaderValue::from_static("strict-origin-when-cross-origin"));
    // Protect dashboard & API routes from clickjacking while allowing public file previews,
    // SWF embeds, and hosted websites to render inside the Tauri Native Client and external iframes.
    let is_dashboard_or_api = path == "/"
        || matches!(
            path.as_str(),
            "/dashboard" | "/dashboard.php" | "/websites" | "/websites.php" | "/markdown" | "/mail_accounts" | "/admin"
        )
        || path.starts_with("/web/")
        || path.starts_with("/api/");
    if is_dashboard_or_api {
        hdrs.entry("x-frame-options")
            .or_insert_with(|| HeaderValue::from_static("SAMEORIGIN"));
    }
    resp
}

pub fn build_router(state: AppState) -> Router {
    Router::new()
        // Built-in Web UI
        .route("/", get(web_ui::index_page))
        .route("/dashboard", get(web_ui::index_page))
        .route("/dashboard.php", get(web_ui::index_page))
        .route("/websites", get(web_ui::index_page))
        .route("/websites.php", get(web_ui::index_page))
        .route("/markdown", get(web_ui::index_page))
        .route("/mail_accounts", get(web_ui::index_page))
        .route("/admin", get(web_ui::index_page))
        // Device / Client API (100% compatible with 7DataBin & puush clients)
        .route("/api/auth", post(api::api_auth))
        .route("/api/register", post(api::api_register))
        .route("/api/up", post(api::api_upload))
        .route("/api/hist", post(api::api_history))
        .route("/api/del", post(api::api_delete))
        // Web Dashboard JSON API
        .route("/web/me", get(api::web_me))
        .route("/web/prefs", put(api::web_save_prefs))
        .route("/web/login", post(api::web_login))
        .route("/web/register", post(api::web_register))
        .route("/web/logout", post(api::web_logout))
        .route("/web/reroll-key", post(api::web_reroll_key))
        .route("/web/files", get(api::web_list_files))
        .route("/web/upload", post(api::web_upload))
        .route("/web/files/{id}/delete", post(api::web_delete_file))
        .route("/web/files/{id}/restore", post(api::web_restore_file))
        .route("/web/files/{id}", delete(api::web_purge_file))
        // Markdown & Plaintext Creator / Editor API
        .route("/web/markdown", post(api::web_create_markdown))
        .route("/web/markdown/{id}", get(api::web_get_markdown).put(api::web_update_markdown))
        .route("/web/text/{id}", get(api::web_get_text).put(api::web_update_text))
        // Hosted Websites API
        .route("/web/websites", get(api::web_list_websites).post(api::web_publish_website))
        .route("/web/websites/{slug}/download", get(api::web_download_website))
        .route("/web/websites/{slug}/rename", post(api::web_rename_website))
        .route("/web/websites/{slug}", delete(api::web_delete_website))
        // Stalwart Mail Management API
        .route("/web/mail/overview", get(api::web_mail_overview))
        .route("/web/mail/accounts", post(api::web_mail_create))
        .route("/web/mail/accounts/{id}", patch(api::web_mail_update).delete(api::web_mail_delete))
        // Admin Panel API
        .route("/web/admin/overview", get(api::admin_overview))
        .route("/web/admin/check-update", get(api::admin_check_update))
        .route("/web/admin/install-update", post(api::admin_install_update))
        .route("/web/admin/settings", put(api::admin_save_settings))
        .route("/web/admin/users/{id}", patch(api::admin_update_user))
        .route("/web/admin/mail", get(api::admin_mail_directory))
        .route("/web/admin/mail/assign", post(api::admin_assign_mail))
        // Hosted website static & optional PHP serving
        .route("/{slug}/", any(api::serve_website_root))
        .route("/{slug}/{*asset_path}", any(api::serve_website_asset))
        // Public file serving & bare website redirect
        .route("/{slug}", get(api::serve_public_file))
        .layer(middleware::from_fn(security_headers))
        .layer(DefaultBodyLimit::max(2 * 1024 * 1024 * 1024))
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_methods([Method::GET, Method::HEAD, Method::OPTIONS]),
        )
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Database;
    use axum::body::Body;
    use axum::http::{header, Request, StatusCode};
    use http_body_util::BodyExt;
    use tempfile::tempdir;
    use tower::ServiceExt;

    fn test_app() -> (Router, AppState, tempfile::TempDir) {
        let dir = tempdir().unwrap();
        let db = Database::open(&dir.path().join("test.sqlite"), "http://localhost:8080").unwrap();
        let state = AppState {
            db,
            uploads_dir: dir.path().join("uploads"),
            websites_dir: dir.path().join("websites"),
            backups_dir: dir.path().join("backups"),
        };
        let router = build_router(state.clone());
        (router, state, dir)
    }

    #[tokio::test]
    async fn full_device_api_and_admin_policy_flow() {
        let (app, state, _dir) = test_app();

        let reg_req = Request::builder()
            .method("POST")
            .uri("/api/register")
            .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
            .body(Body::from("email=admin@example.com&password=secret123&reg_key="))
            .unwrap();
        let reg_resp = app.clone().oneshot(reg_req).await.unwrap();
        assert_eq!(reg_resp.status(), StatusCode::OK);
        let reg_body = String::from_utf8(
            reg_resp.into_body().collect().await.unwrap().to_bytes().to_vec(),
        )
        .unwrap();
        assert!(reg_body.starts_with("1,"));
        let api_key = reg_body.split(',').nth(1).unwrap().to_string();

        let admin = state.db.authenticate_api_key(&api_key).unwrap();
        assert_eq!(admin.role, "admin");

        let auth_req = Request::builder()
            .method("POST")
            .uri("/api/auth")
            .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
            .body(Body::from("e=admin@example.com&p=secret123"))
            .unwrap();
        let auth_resp = app.clone().oneshot(auth_req).await.unwrap();
        let auth_body = String::from_utf8(
            auth_resp.into_body().collect().await.unwrap().to_bytes().to_vec(),
        )
        .unwrap();
        assert_eq!(auth_body, format!("1,{api_key},LIFETIME,0"));

        let boundary = "----7DBTestBoundary";
        let mp_body = format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"k\"\r\n\r\n{api_key}\r\n--{boundary}\r\nContent-Disposition: form-data; name=\"f\"; filename=\"shot.png\"\r\nContent-Type: image/png\r\n\r\nPNGDATA\r\n--{boundary}--\r\n"
        );
        let up_req = Request::builder()
            .method("POST")
            .uri("/api/up")
            .header(
                header::CONTENT_TYPE,
                format!("multipart/form-data; boundary={boundary}"),
            )
            .body(Body::from(mp_body))
            .unwrap();
        let up_resp = app.clone().oneshot(up_req).await.unwrap();
        let up_body = String::from_utf8(
            up_resp.into_body().collect().await.unwrap().to_bytes().to_vec(),
        )
        .unwrap();
        assert!(up_body.starts_with("0,http://localhost:8080/"));
        assert!(up_body.ends_with(".png,-1,-1"));

        let mut settings = state.db.get_settings();
        settings.allowed_extensions = vec!["png".to_string()];
        state.db.save_settings(&settings).unwrap();

        let blocked = state.validate_and_store_upload(&admin, "notes.txt", b"hello");
        assert!(matches!(blocked, Err((StatusCode::UNSUPPORTED_MEDIA_TYPE, _))));

        let hist_req = Request::builder()
            .method("POST")
            .uri("/api/hist")
            .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
            .body(Body::from(format!("k={api_key}")))
            .unwrap();
        let hist_resp = app.clone().oneshot(hist_req).await.unwrap();
        let hist_body = String::from_utf8(
            hist_resp.into_body().collect().await.unwrap().to_bytes().to_vec(),
        )
        .unwrap();
        assert!(hist_body.contains("shot.png"));
    }

    #[tokio::test]
    async fn rich_previews_zip_manifest_and_byte_range() {
        let (app, state, _dir) = test_app();
        let user = state.db.create_user("owner@example.com", "secret123").unwrap();

        let (swf_rec, _) = state
            .validate_and_store_upload(&user, "game.swf", b"FWS0000")
            .unwrap();
        let swf_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri(format!("/{}.swf", swf_rec.slug))
                    .header(header::ACCEPT, "text/html")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let swf_html = String::from_utf8(
            swf_resp.into_body().collect().await.unwrap().to_bytes().to_vec(),
        )
        .unwrap();
        assert!(swf_html.contains("RufflePlayer"));

        let (md_rec, _) = state
            .validate_and_store_upload(&user, "readme.md", b"# Hello World")
            .unwrap();
        let md_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri(format!("/{}.md", md_rec.slug))
                    .header(header::ACCEPT, "text/html")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let md_html = String::from_utf8(
            md_resp.into_body().collect().await.unwrap().to_bytes().to_vec(),
        )
        .unwrap();
        assert!(md_html.contains("marked.min.js"));

        let (glb_rec, _) = state
            .validate_and_store_upload(&user, "cube.glb", b"glTF")
            .unwrap();
        let glb_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri(format!("/{}.glb", glb_rec.slug))
                    .header(header::ACCEPT, "text/html")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let glb_html = String::from_utf8(
            glb_resp.into_body().collect().await.unwrap().to_bytes().to_vec(),
        )
        .unwrap();
        assert!(glb_html.contains("GLTFLoader"));

        let mut zip_buf = std::io::Cursor::new(Vec::new());
        {
            let mut zw = zip::ZipWriter::new(&mut zip_buf);
            let opts = zip::write::SimpleFileOptions::default();
            zw.start_file("hello/world.txt", opts).unwrap();
            std::io::Write::write_all(&mut zw, b"abc123").unwrap();
            zw.finish().unwrap();
        }
        let (zip_rec, _) = state
            .validate_and_store_upload(&user, "pack.zip", &zip_buf.into_inner())
            .unwrap();
        let man_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri(format!("/{}.zip?manifest=1", zip_rec.slug))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(man_resp.status(), StatusCode::OK);
        let man_body = String::from_utf8(
            man_resp.into_body().collect().await.unwrap().to_bytes().to_vec(),
        )
        .unwrap();
        assert!(man_body.contains("hello/world.txt"));

        let (vid_rec, _) = state
            .validate_and_store_upload(&user, "clip.mp4", b"0123456789")
            .unwrap();
        let range_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri(format!("/{}.mp4?raw=1", vid_rec.slug))
                    .header(header::RANGE, "bytes=2-5")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(range_resp.status(), StatusCode::PARTIAL_CONTENT);
        assert_eq!(
            range_resp.headers().get(header::CONTENT_RANGE).unwrap(),
            "bytes 2-5/10"
        );
        let slice = range_resp.into_body().collect().await.unwrap().to_bytes();
        assert_eq!(&slice[..], b"2345");
    }

    #[tokio::test]
    async fn hosted_website_zip_extract_and_serve() {
        let (app, state, _dir) = test_app();
        let user = state.db.create_user("web@example.com", "secret123").unwrap();

        let mut zip_buf = std::io::Cursor::new(Vec::new());
        {
            let mut zw = zip::ZipWriter::new(&mut zip_buf);
            let opts = zip::write::SimpleFileOptions::default();
            zw.start_file("mysite/index.html", opts).unwrap();
            std::io::Write::write_all(&mut zw, b"<h1>Hello Hosted Site</h1>").unwrap();
            zw.start_file("mysite/style.css", opts).unwrap();
            std::io::Write::write_all(&mut zw, b"body { color: lime; }").unwrap();
            zw.finish().unwrap();
        }

        let target = state.website_path("demo-site");
        let (count, bytes) =
            websites::extract_website_zip(&zip_buf.into_inner(), &target, false).unwrap();
        assert_eq!(count, 2);
        assert!(bytes > 0);
        state
            .db
            .upsert_website(user.id, "demo-site", "Demo Site", count, bytes)
            .unwrap();

        // Bare slug redirects to trailing slash
        let redir = app
            .clone()
            .oneshot(Request::builder().uri("/demo-site").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(redir.status(), StatusCode::TEMPORARY_REDIRECT);

        // Root serves index.html
        let root = app
            .clone()
            .oneshot(Request::builder().uri("/demo-site/").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(root.status(), StatusCode::OK);
        let body = String::from_utf8(
            root.into_body().collect().await.unwrap().to_bytes().to_vec(),
        )
        .unwrap();
        assert!(body.contains("Hello Hosted Site"));

        // Sub-asset serves style.css
        let css = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/demo-site/style.css")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(css.status(), StatusCode::OK);
    }
}
