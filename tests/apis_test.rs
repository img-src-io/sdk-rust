//! Contract tests: each operation runs against a one-shot local HTTP server,
//! which records the request the SDK sends and replies with a response shaped
//! like the API's.

use std::collections::HashMap;
use std::error::Error as _;

use img_src::apis::configuration::Configuration;
use img_src::apis::{
    Error, ResponseContent, health_api, images_api, presets_api, settings_api, usage_api,
};
use img_src::models::*;
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::task::JoinHandle;

// ============================================================
// One-shot HTTP server
// ============================================================

/// The request as the server received it.
struct Captured {
    method: String,
    /// Path and query, e.g. `/api/v1/images?limit=10`.
    target: String,
    headers: HashMap<String, String>,
    body: Vec<u8>,
}

impl Captured {
    fn header(&self, name: &str) -> &str {
        self.headers.get(name).map(String::as_str).unwrap_or("")
    }

    fn json(&self) -> Value {
        serde_json::from_slice(&self.body).expect("request body is JSON")
    }

    fn text(&self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }
}

/// Starts a server that answers one request with `status`, `headers` and
/// `body`, and returns a configuration pointing at it.
async fn serve(
    status: u16,
    headers: &[(&str, &str)],
    body: &str,
) -> (Configuration, JoinHandle<Captured>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let mut response = format!(
        "HTTP/1.1 {status} Status\r\ncontent-length: {}\r\nconnection: close\r\n",
        body.len()
    );
    for (name, value) in headers {
        response.push_str(&format!("{name}: {value}\r\n"));
    }
    response.push_str("\r\n");
    response.push_str(body);

    let handle = tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.unwrap();
        let mut buf = Vec::new();
        let mut chunk = [0u8; 8192];
        let head_end = loop {
            let n = socket.read(&mut chunk).await.unwrap();
            assert!(n > 0, "connection closed before the request head ended");
            buf.extend_from_slice(&chunk[..n]);
            if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                break pos;
            }
        };
        let head = String::from_utf8(buf[..head_end].to_vec()).unwrap();
        let mut lines = head.split("\r\n");
        let mut request_line = lines.next().unwrap().split(' ');
        let method = request_line.next().unwrap().to_owned();
        let target = request_line.next().unwrap().to_owned();
        let headers: HashMap<String, String> = lines
            .filter_map(|line| line.split_once(": "))
            .map(|(k, v)| (k.to_ascii_lowercase(), v.to_owned()))
            .collect();
        assert!(
            !headers.contains_key("transfer-encoding"),
            "test server only reads content-length bodies"
        );
        let length: usize = headers
            .get("content-length")
            .map_or(0, |v| v.parse().unwrap());
        let mut body = buf[head_end + 4..].to_vec();
        while body.len() < length {
            let n = socket.read(&mut chunk).await.unwrap();
            assert!(n > 0, "connection closed before the request body ended");
            body.extend_from_slice(&chunk[..n]);
        }
        socket.write_all(response.as_bytes()).await.unwrap();
        socket.shutdown().await.unwrap();
        Captured {
            method,
            target,
            headers,
            body,
        }
    });

    let mut config = Configuration::new();
    config.base_path = format!("http://{addr}");
    config.bearer_access_token = Some("imgsrc_test_key".into());
    (config, handle)
}

const JSON: &[(&str, &str)] = &[("content-type", "application/json")];

async fn serve_json(status: u16, body: Value) -> (Configuration, JoinHandle<Captured>) {
    serve(status, JSON, &body.to_string()).await
}

fn error_body(code: &str, status: u16) -> Value {
    json!({"error": {"code": code, "message": "message", "status": status}})
}

fn available_formats(base: &str) -> Value {
    json!({
        "webp": format!("{base}.webp"),
        "avif": format!("{base}.avif"),
        "jpeg": format!("{base}.jpeg"),
        "png": format!("{base}.png"),
        "jxl": format!("{base}.jxl"),
    })
}

fn upload_body(path: &str, visibility: &str) -> Value {
    let stem = path.rsplit_once('.').map_or(path, |(stem, _)| stem);
    json!({
        "id": "a1b2c3d4e5f6a7b8",
        "hash": "a1b2c3d4e5f6a7b8c9d0a1b2c3d4e5f6a7b8c9d0a1b2c3d4e5f6a7b8c9d0a1b2",
        "url": format!("/john/{path}"),
        "paths": [path],
        "is_new": true,
        "size": 2048,
        "format": "png",
        "available_formats": available_formats(&format!("https://img-src.io/i/john/{stem}")),
        "uploaded_at": "2026-12-16T00:00:00.000Z",
        "visibility": visibility,
        "_links": {
            "self": "/api/v1/images/a1b2c3d4e5f6a7b8",
            "delete": "/api/v1/images/a1b2c3d4e5f6a7b8"
        }
    })
}

fn preset_body(description: Value) -> Value {
    json!({
        "id": "0b6f1c2e-1111-4222-8333-944455556666",
        "name": "thumbnail",
        "description": description,
        "params": {"w": 200, "h": 200, "fit": "cover"},
        "created_at": 1765843200,
        "updated_at": 1765843200,
        "usage_count": 0
    })
}

fn user_settings_body() -> Value {
    json!({
        "id": "user_abc123",
        "username": "john",
        "email": "john@example.com",
        "plan": "pro",
        "delivery_formats": ["webp", "avif", "jxl", "jpeg"],
        "default_quality": 80,
        "default_fit_mode": "contain",
        "theme": "light",
        "language": "en",
        "created_at": 1704067200,
        "updated_at": 1704067200,
        "total_uploads": 150,
        "storage_used_bytes": 104857600
    })
}

fn temp_png(name: &str) -> (tempfile::TempDir, std::path::PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(name);
    std::fs::write(&path, b"\x89PNG\r\n\x1a\nfake image bytes").unwrap();
    (dir, path)
}

// ============================================================
// Configuration
// ============================================================

#[test]
fn configuration_defaults() {
    let config = Configuration::default();
    assert_eq!(config.base_path, "https://api.img-src.io");
    assert_eq!(
        config.user_agent.as_deref(),
        Some(concat!("img-src-rust/", env!("CARGO_PKG_VERSION")))
    );
    assert!(config.bearer_access_token.is_none());
}

#[test]
fn configuration_debug_redacts_api_key() {
    let mut config = Configuration::new();
    config.bearer_access_token = Some("imgsrc_secret_key".into());
    let debug = format!("{config:?}");
    assert!(!debug.contains("imgsrc_secret_key"), "{debug}");
    assert!(debug.contains("<redacted>"));
}

#[tokio::test]
async fn requests_carry_bearer_token_and_user_agent() {
    let (config, server) = serve_json(200, json!({"settings": user_settings_body()})).await;
    settings_api::get_settings(&config).await.unwrap();
    let req = server.await.unwrap();
    assert_eq!(req.header("authorization"), "Bearer imgsrc_test_key");
    assert_eq!(req.header("user-agent"), config.user_agent.unwrap());
}

#[tokio::test]
async fn base_path_with_trailing_slash() {
    let (mut config, server) = serve_json(200, json!({"settings": user_settings_body()})).await;
    config.base_path.push('/');
    settings_api::get_settings(&config).await.unwrap();
    assert_eq!(server.await.unwrap().target, "/api/v1/settings");
}

// ============================================================
// Images
// ============================================================

#[tokio::test]
async fn upload_image_sends_file_part_folder_and_visibility() {
    let (_dir, file) = temp_png("cat.png");
    let (config, server) = serve_json(201, upload_body("blog/2024/cat.png", "private")).await;

    let resp =
        images_api::upload_image(&config, &file, Some("blog/2024"), Some(Visibility::Private))
            .await
            .unwrap();

    let req = server.await.unwrap();
    assert_eq!(req.method, "POST");
    assert_eq!(req.target, "/api/v1/images");
    assert!(
        req.header("content-type")
            .starts_with("multipart/form-data; boundary=")
    );
    let body = req.text();
    // The API takes the file name from the file part and target_path as a folder.
    assert!(
        body.contains(r#"name="file"; filename="cat.png""#),
        "{body}"
    );
    assert!(body.contains("Content-Type: image/png"), "{body}");
    assert!(body.contains("fake image bytes"));
    assert!(
        body.contains("name=\"target_path\"\r\n\r\nblog/2024\r\n"),
        "{body}"
    );
    assert!(
        body.contains("name=\"visibility\"\r\n\r\nprivate\r\n"),
        "{body}"
    );

    assert_eq!(resp.paths, vec!["blog/2024/cat.png"]);
    assert_eq!(resp.visibility, Visibility::Private);
    assert_eq!(resp.is_new, Some(true));
}

#[tokio::test]
async fn upload_image_omits_unset_fields() {
    let (_dir, file) = temp_png("cat.png");
    let (config, server) = serve_json(201, upload_body("cat.png", "public")).await;

    images_api::upload_image(&config, &file, None, None)
        .await
        .unwrap();

    let body = server.await.unwrap().text();
    assert!(body.contains(r#"name="file"; filename="cat.png""#));
    assert!(!body.contains("target_path"));
    assert!(!body.contains("visibility"));
}

#[tokio::test]
async fn upload_image_missing_file_is_io_error() {
    let config = Configuration::new();
    let err = images_api::upload_image(
        &config,
        std::path::Path::new("/nonexistent/cat.png"),
        None,
        None,
    )
    .await
    .unwrap_err();
    assert!(matches!(err, Error::Io(_)), "{err:?}");
}

#[tokio::test]
async fn upload_image_duplicate_returns_existing_image() {
    let (_dir, file) = temp_png("cat.png");
    let mut body = error_body("DUPLICATE_IMAGE", 409);
    body["existing_image"] = upload_body("blog/cat.png", "public");
    body["existing_image"]["is_new"] = json!(false);
    let (config, _server) = serve_json(409, body).await;

    let err = images_api::upload_image(&config, &file, None, None)
        .await
        .unwrap_err();

    let Error::ResponseError(content) = err else {
        panic!("expected a response error, got {err:?}");
    };
    let Some(images_api::UploadImageError::Status409(dup)) = content.entity else {
        panic!("expected Status409, got {:?}", content.entity);
    };
    assert_eq!(dup.error.code, "DUPLICATE_IMAGE");
    assert_eq!(dup.existing_image.unwrap().paths, vec!["blog/cat.png"]);
}

#[tokio::test]
async fn list_images_filters_by_path_query() {
    let body = json!({
        "images": [{
            "id": "a1b2c3d4e5f6a7b8",
            "original_filename": "cat.png",
            "sanitized_filename": "cat.png",
            "size": 2048,
            "uploaded_at": "2026-12-16T00:00:00.000Z",
            "url": "/api/v1/images/a1b2c3d4e5f6a7b8",
            "cdn_url": "https://img-src.io/i/john/blog/2024/cat.png",
            "paths": ["blog/2024/cat.png"],
            "visibility": "private",
            "active_signed_url": {
                "signed_url": "https://img-src.io/i/john/blog/2024/cat.png?sig=abc",
                "expires_at": 1765846800
            }
        }],
        "folders": [{"name": "drafts", "image_count": 3}],
        "total": 1,
        "limit": 10,
        "offset": 0,
        "has_more": false,
        "path_filter": "blog/2024"
    });
    let (config, server) = serve_json(200, body).await;

    let resp = images_api::list_images(&config, Some(10), None, Some("blog/2024"))
        .await
        .unwrap();

    let req = server.await.unwrap();
    assert_eq!(req.method, "GET");
    assert_eq!(req.target, "/api/v1/images?limit=10&path=blog%2F2024");
    assert_eq!(resp.images[0].visibility, Visibility::Private);
    assert!(resp.images[0].active_signed_url.is_some());
    assert_eq!(resp.folders[0].name, "drafts");
    assert_eq!(resp.path_filter.as_deref(), Some("blog/2024"));
}

#[tokio::test]
async fn list_images_without_params_sends_no_query() {
    let body = json!({
        "images": [], "folders": [], "total": 0, "limit": 50, "offset": 0, "has_more": false
    });
    let (config, server) = serve_json(200, body).await;
    images_api::list_images(&config, None, None, None)
        .await
        .unwrap();
    assert_eq!(server.await.unwrap().target, "/api/v1/images");
}

#[tokio::test]
async fn search_images_sends_q_and_limit() {
    let body = json!({
        "results": [{
            "id": "a1b2c3d4e5f6a7b8",
            "original_filename": "cat photo.png",
            "paths": ["cat-photo.png"],
            "size": 2048,
            "uploaded_at": "2026-12-16T00:00:00.000Z",
            "url": "/api/v1/images/a1b2c3d4e5f6a7b8",
            "visibility": "public"
        }],
        "total": 1,
        "query": "cat photo"
    });
    let (config, server) = serve_json(200, body).await;

    let resp = images_api::search_images(&config, "cat photo", Some(5))
        .await
        .unwrap();

    let req = server.await.unwrap();
    assert_eq!(req.method, "GET");
    assert_eq!(req.target, "/api/v1/images/search?q=cat+photo&limit=5");
    assert_eq!(resp.results[0].visibility, Visibility::Public);
    assert!(resp.results[0].cdn_url.is_none());
}

#[tokio::test]
async fn get_image_parses_metadata_response() {
    let body = json!({
        "id": "a1b2c3d4e5f6a7b8",
        "metadata": {
            "hash": "abcdef1234567890abcdef1234567890abcdef1234567890abcdef1234567890",
            "original_filename": "vacation-photo.jpg",
            "size": 2048576,
            "uploaded_at": "2025-01-21T12:00:00Z",
            "mime_type": "image/jpeg",
            "width": 1920,
            "height": 1080,
            "dominant_color": "3b82f6"
        },
        "urls": {
            "original": "https://img-src.io/i/john/vacation-photo.jpg",
            "webp": "https://img-src.io/i/john/vacation-photo.webp",
            "avif": "https://img-src.io/i/john/vacation-photo.avif",
            "jpeg": "https://img-src.io/i/john/vacation-photo.jpeg",
            "png": "https://img-src.io/i/john/vacation-photo.png",
            "jxl": "https://img-src.io/i/john/vacation-photo.jxl"
        },
        "visibility": "public",
        "_links": {
            "self": "/api/v1/images/a1b2c3d4e5f6a7b8",
            "delete": "/api/v1/images/a1b2c3d4e5f6a7b8"
        }
    });
    let (config, server) = serve_json(200, body).await;

    let resp = images_api::get_image(&config, "a1b2c3d4e5f6a7b8")
        .await
        .unwrap();

    let req = server.await.unwrap();
    assert_eq!(req.method, "GET");
    assert_eq!(req.target, "/api/v1/images/a1b2c3d4e5f6a7b8");
    assert_eq!(resp.metadata.width, Some(1920));
    assert_eq!(
        resp.urls.jxl,
        "https://img-src.io/i/john/vacation-photo.jxl"
    );
    assert_eq!(resp._links.param_self, "/api/v1/images/a1b2c3d4e5f6a7b8");
}

#[tokio::test]
async fn delete_image_sends_delete() {
    let body = json!({
        "success": true,
        "message": "Image deleted successfully",
        "deleted_paths": ["blog/2024/cat.png"],
        "deleted_at": "2026-12-16T00:00:00.000Z"
    });
    let (config, server) = serve_json(200, body).await;

    let resp = images_api::delete_image(&config, "a1b2c3d4e5f6a7b8")
        .await
        .unwrap();

    let req = server.await.unwrap();
    assert_eq!(req.method, "DELETE");
    assert_eq!(req.target, "/api/v1/images/a1b2c3d4e5f6a7b8");
    assert_eq!(resp.deleted_paths.unwrap(), vec!["blog/2024/cat.png"]);
}

#[tokio::test]
async fn delete_image_path_keeps_slashes_and_percent_encodes_segments() {
    let body = json!({
        "success": true,
        "message": "Path deleted",
        "remaining_paths": [],
        "image_deleted": true,
        "deleted_at": "2026-12-16T00:00:00.000Z"
    });
    let (config, server) = serve_json(200, body).await;

    let resp = images_api::delete_image_path(&config, "john", "blog/2024/my cat+1.png")
        .await
        .unwrap();

    let req = server.await.unwrap();
    assert_eq!(req.method, "DELETE");
    // A space must be %20, not the form encoding "+", which the API would
    // decode as a literal plus.
    assert_eq!(
        req.target,
        "/api/v1/images/path/john/blog/2024/my%20cat%2B1.png"
    );
    assert!(resp.image_deleted);
}

#[tokio::test]
async fn dot_segments_are_refused_before_sending() {
    // The URL parser would resolve `..` and turn this into DELETE /api/v1/images/{id}.
    let config = Configuration::new();
    let err = images_api::delete_image_path(&config, "john", "../../a1b2c3d4e5f6a7b8")
        .await
        .unwrap_err();
    assert!(
        matches!(&err, Error::InvalidPathSegment(s) if s == ".."),
        "{err:?}"
    );

    for id in ["", ".", ".."] {
        let err = presets_api::delete_preset(&config, id).await.unwrap_err();
        assert!(
            matches!(err, Error::InvalidPathSegment(_)),
            "{id:?}: {err:?}"
        );
    }
}

#[tokio::test]
async fn create_signed_url_default_sends_empty_object() {
    let body = json!({
        "signed_url": "https://img-src.io/i/john/cat.png?sig=abc",
        "expires_at": 1765846800,
        "expires_in_seconds": 3600
    });
    let (config, server) = serve_json(200, body).await;

    let resp = images_api::create_signed_url(
        &config,
        "a1b2c3d4e5f6a7b8",
        CreateSignedUrlRequest::default(),
    )
    .await
    .unwrap();

    let req = server.await.unwrap();
    assert_eq!(req.method, "POST");
    assert_eq!(req.target, "/api/v1/images/a1b2c3d4e5f6a7b8/signed-url");
    assert_eq!(req.header("content-type"), "application/json");
    // `{}` lets the API apply its default; `null` would fail validation.
    assert_eq!(req.json(), json!({}));
    assert_eq!(resp.expires_in_seconds, 3600);
}

#[tokio::test]
async fn create_signed_url_with_expiry() {
    let body = json!({
        "signed_url": "https://img-src.io/i/john/cat.png?sig=abc",
        "expires_at": 1765843800,
        "expires_in_seconds": 600
    });
    let (config, server) = serve_json(200, body).await;

    let request = CreateSignedUrlRequest {
        expires_in_seconds: Some(600),
    };
    images_api::create_signed_url(&config, "a1b2c3d4e5f6a7b8", request)
        .await
        .unwrap();

    assert_eq!(
        server.await.unwrap().json(),
        json!({"expires_in_seconds": 600})
    );
}

#[tokio::test]
async fn update_visibility_sends_patch() {
    let body = json!({
        "id": "a1b2c3d4e5f6a7b8",
        "visibility": "private",
        "message": "Visibility updated"
    });
    let (config, server) = serve_json(200, body).await;

    let resp = images_api::update_visibility(
        &config,
        "a1b2c3d4e5f6a7b8",
        UpdateVisibilityRequest::new(Visibility::Private),
    )
    .await
    .unwrap();

    let req = server.await.unwrap();
    assert_eq!(req.method, "PATCH");
    assert_eq!(req.target, "/api/v1/images/a1b2c3d4e5f6a7b8/visibility");
    assert_eq!(req.json(), json!({"visibility": "private"}));
    assert_eq!(resp.visibility, Visibility::Private);
}

// ============================================================
// Presets
// ============================================================

#[tokio::test]
async fn list_presets_parses_null_description() {
    let body = json!({"presets": [preset_body(Value::Null)], "total": 1});
    let (config, server) = serve_json(200, body).await;

    let resp = presets_api::list_presets(&config).await.unwrap();

    let req = server.await.unwrap();
    assert_eq!(req.method, "GET");
    assert_eq!(req.target, "/api/v1/settings/presets");
    assert!(resp.presets[0].description.is_none());
}

#[tokio::test]
async fn create_preset_sends_body() {
    let (config, server) = serve_json(201, preset_body(json!("Square thumbnail"))).await;

    let mut params = HashMap::new();
    params.insert("w".to_owned(), json!(200));
    let mut request = CreatePresetRequest::new("thumbnail".into(), params);
    request.description = Some("Square thumbnail".into());
    let resp = presets_api::create_preset(&config, request).await.unwrap();

    let req = server.await.unwrap();
    assert_eq!(req.method, "POST");
    assert_eq!(req.target, "/api/v1/settings/presets");
    assert_eq!(
        req.json(),
        json!({"name": "thumbnail", "description": "Square thumbnail", "params": {"w": 200}})
    );
    assert_eq!(resp.params["fit"], "cover");
}

#[tokio::test]
async fn get_preset_by_id() {
    let (config, server) = serve_json(200, preset_body(Value::Null)).await;
    let id = "0b6f1c2e-1111-4222-8333-944455556666";

    let resp = presets_api::get_preset(&config, id).await.unwrap();

    let req = server.await.unwrap();
    assert_eq!(req.method, "GET");
    assert_eq!(req.target, format!("/api/v1/settings/presets/{id}"));
    assert_eq!(resp.id, id);
}

#[tokio::test]
async fn update_preset_can_clear_description() {
    let (config, server) = serve_json(200, preset_body(Value::Null)).await;

    let request = UpdatePresetRequest {
        description: Some(None),
        ..UpdatePresetRequest::new()
    };
    presets_api::update_preset(&config, "0b6f1c2e-1111-4222-8333-944455556666", request)
        .await
        .unwrap();

    let req = server.await.unwrap();
    assert_eq!(req.method, "PUT");
    assert_eq!(
        req.target,
        "/api/v1/settings/presets/0b6f1c2e-1111-4222-8333-944455556666"
    );
    assert_eq!(req.json(), json!({"description": null}));
}

#[tokio::test]
async fn delete_preset_by_name_percent_encodes() {
    let body = json!({"success": true, "message": "Preset deleted"});
    let (config, server) = serve_json(200, body).await;

    presets_api::delete_preset(&config, "my preset")
        .await
        .unwrap();

    let req = server.await.unwrap();
    assert_eq!(req.method, "DELETE");
    assert_eq!(req.target, "/api/v1/settings/presets/my%20preset");
}

// ============================================================
// Settings, usage, health
// ============================================================

#[tokio::test]
async fn get_settings_parses_settings() {
    let (config, server) = serve_json(200, json!({"settings": user_settings_body()})).await;

    let resp = settings_api::get_settings(&config).await.unwrap();

    let req = server.await.unwrap();
    assert_eq!(req.method, "GET");
    assert_eq!(req.target, "/api/v1/settings");
    assert_eq!(resp.settings.username, "john");
    assert!(resp.settings.default_max_width.is_none());
}

#[tokio::test]
async fn update_settings_sends_only_set_fields() {
    let body =
        json!({"settings": user_settings_body(), "message": "Settings updated successfully"});
    let (config, server) = serve_json(200, body).await;

    let request = UpdateSettingsRequest {
        default_quality: Some(85),
        default_max_width: Some(None),
        ..UpdateSettingsRequest::new()
    };
    let resp = settings_api::update_settings(&config, request)
        .await
        .unwrap();

    let req = server.await.unwrap();
    assert_eq!(req.method, "PUT");
    assert_eq!(req.target, "/api/v1/settings");
    assert_eq!(
        req.json(),
        json!({"default_quality": 85, "default_max_width": null})
    );
    assert_eq!(resp.message, "Settings updated successfully");
}

#[tokio::test]
async fn get_usage_parses_plan_status_and_nullable_limits() {
    let body = json!({
        "plan": "pro",
        "plan_name": "Pro",
        "plan_status": "cancelled",
        "subscription_ends_at": 1767225600,
        "plan_limits": {
            "max_uploads_per_month": null,
            "max_storage_bytes": 107374182400_i64,
            "max_bandwidth_per_month": null,
            "max_api_requests_per_month": null,
            "max_transformations_per_month": 100000
        },
        "total_images": 150,
        "storage_used_bytes": 104857600,
        "storage_used_mb": 100.0,
        "storage_used_gb": 0.09765625,
        "current_period": {
            "period": "2026-12",
            "period_start": 1764547200,
            "period_end": 1767225600,
            "uploads": 42,
            "bandwidth_bytes": 0,
            "api_requests": 5000,
            "transformations": 500
        },
        "credits": {"storage_bytes": 0, "api_requests": 0, "transformations": 0}
    });
    let (config, server) = serve_json(200, body).await;

    let resp = usage_api::get_usage(&config).await.unwrap();

    let req = server.await.unwrap();
    assert_eq!(req.method, "GET");
    assert_eq!(req.target, "/api/v1/usage");
    assert_eq!(resp.plan_status, PlanStatus::Cancelled);
    assert_eq!(resp.subscription_ends_at, Some(1767225600));
    assert!(resp.plan_limits.max_uploads_per_month.is_none());
    assert_eq!(resp.plan_limits.max_transformations_per_month, Some(100000));
}

#[tokio::test]
async fn health_check() {
    let body = json!({"status": "ok", "timestamp": "2026-12-16T00:00:00.000Z"});
    let (config, server) = serve_json(200, body).await;

    let resp = health_api::health_check(&config).await.unwrap();

    let req = server.await.unwrap();
    assert_eq!(req.method, "GET");
    assert_eq!(req.target, "/health");
    assert_eq!(resp.status, "ok");
}

// ============================================================
// Errors
// ============================================================

#[tokio::test]
async fn error_variant_follows_status_code() {
    // Every error body has the same shape, so the variant must come from the
    // status: a 404 is Status404, never the first variant that parses.
    let (config, _server) = serve_json(404, error_body("NOT_FOUND", 404)).await;

    let err = images_api::get_image(&config, "a1b2c3d4e5f6a7b8")
        .await
        .unwrap_err();

    let Error::ResponseError(content) = err else {
        panic!("expected a response error, got {err:?}");
    };
    assert_eq!(content.status, 404);
    match content.entity {
        Some(images_api::GetImageError::Status404(body)) => {
            assert_eq!(body.error.code, "NOT_FOUND")
        }
        other => panic!("expected Status404, got {other:?}"),
    }
}

#[tokio::test]
async fn rate_limit_error_exposes_retry_after_and_headers() {
    let body = json!({
        "error": {
            "code": "RATE_LIMIT_EXCEEDED",
            "message": "Too many requests. Please try again later.",
            "status": 429,
            "retry_after": 1765843260
        }
    });
    let headers = [
        ("content-type", "application/json"),
        ("x-ratelimit-limit", "100"),
        ("x-ratelimit-remaining", "0"),
        ("x-ratelimit-reset", "1765843260"),
        ("retry-after", "42"),
    ];
    let (config, _server) = serve(429, &headers, &body.to_string()).await;

    let err = images_api::list_images(&config, None, None, None)
        .await
        .unwrap_err();

    let Error::ResponseError(content) = err else {
        panic!("expected a response error, got {err:?}");
    };
    assert_eq!(content.headers["retry-after"], "42");
    assert_eq!(content.headers["x-ratelimit-reset"], "1765843260");
    match content.entity {
        Some(images_api::ListImagesError::Status429(body)) => {
            assert_eq!(body.error.retry_after, Some(1765843260))
        }
        other => panic!("expected Status429, got {other:?}"),
    }
}

#[tokio::test]
async fn undocumented_status_is_unknown_value() {
    let (config, _server) = serve_json(418, json!({"teapot": true})).await;

    let err = usage_api::get_usage(&config).await.unwrap_err();

    let Error::ResponseError(content) = err else {
        panic!("expected a response error, got {err:?}");
    };
    match content.entity {
        Some(usage_api::GetUsageError::UnknownValue(value)) => {
            assert_eq!(value, json!({"teapot": true}))
        }
        other => panic!("expected UnknownValue, got {other:?}"),
    }
}

#[tokio::test]
async fn documented_status_with_other_body_is_unknown_value() {
    let (config, _server) = serve_json(400, json!({"success": false})).await;

    let err = images_api::search_images(&config, "cat", None)
        .await
        .unwrap_err();

    let Error::ResponseError(content) = err else {
        panic!("expected a response error, got {err:?}");
    };
    assert!(matches!(
        content.entity,
        Some(images_api::SearchImagesError::UnknownValue(_))
    ));
}

#[tokio::test]
async fn non_json_error_body_keeps_content() {
    let headers = [("content-type", "text/html")];
    let (config, _server) = serve(502, &headers, "<html>Bad gateway</html>").await;

    let err = settings_api::get_settings(&config).await.unwrap_err();

    let Error::ResponseError(content) = err else {
        panic!("expected a response error, got {err:?}");
    };
    assert_eq!(content.status, 502);
    assert_eq!(content.content, "<html>Bad gateway</html>");
    assert!(content.entity.is_none());
}

#[tokio::test]
async fn non_json_success_body_is_serde_error() {
    let headers = [("content-type", "text/plain")];
    let (config, _server) = serve(200, &headers, "ok").await;

    let err = usage_api::get_usage(&config).await.unwrap_err();

    match err {
        Error::Serde(e) => assert!(e.to_string().contains("text/plain"), "{e}"),
        other => panic!("expected a serde error, got {other:?}"),
    }
}

#[test]
fn error_display_and_source() {
    let serde_err = serde_json::from_str::<String>("bad").unwrap_err();
    let err: Error<()> = Error::from(serde_err);
    assert!(err.to_string().starts_with("error in serde:"));
    assert!(err.source().is_some());

    let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "file not found");
    let err: Error<()> = Error::from(io_err);
    assert_eq!(err.to_string(), "error in IO: file not found");

    let err: Error<()> = Error::ResponseError(ResponseContent {
        status: reqwest::StatusCode::NOT_FOUND,
        headers: Default::default(),
        content: String::new(),
        entity: None,
    });
    assert_eq!(
        err.to_string(),
        "error in response: status code 404 Not Found"
    );
    assert!(err.source().is_none());
}
