//! Contract tests: each operation runs against a one-shot local HTTP server,
//! which records the request the SDK sends and replies with a response shaped
//! like the API's.

use std::collections::HashMap;
use std::error::Error as _;
use std::fmt::Debug;
use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use img_src::apis::configuration::Configuration;
use img_src::apis::{
    Error, ResponseContent, health_api, images_api, presets_api, settings_api, usage_api,
};
use img_src::models::*;
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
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

/// Builds a raw HTTP/1.1 response.
fn http_response(status: u16, headers: &[(&str, &str)], body: &str) -> String {
    let mut response = format!(
        "HTTP/1.1 {status} Status\r\ncontent-length: {}\r\nconnection: close\r\n",
        body.len()
    );
    for (name, value) in headers {
        response.push_str(&format!("{name}: {value}\r\n"));
    }
    response.push_str("\r\n");
    response.push_str(body);
    response
}

/// Reads one request (head and content-length body) from `socket`.
async fn read_request(socket: &mut TcpStream) -> Captured {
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
    Captured {
        method,
        target,
        headers,
        body,
    }
}

fn config_for(addr: SocketAddr) -> Configuration {
    let mut config = Configuration::new();
    config.base_path = format!("http://{addr}");
    config.bearer_access_token = Some("imgsrc_test_key".into());
    config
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
    let response = http_response(status, headers, body);

    let handle = tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.unwrap();
        let captured = read_request(&mut socket).await;
        socket.write_all(response.as_bytes()).await.unwrap();
        socket.shutdown().await.unwrap();
        captured
    });

    (config_for(addr), handle)
}

/// Starts a server that answers every request with the same response and
/// counts the requests it read.
async fn serve_counting(
    status: u16,
    headers: &[(&str, &str)],
    body: &str,
) -> (Configuration, Arc<AtomicUsize>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let response = http_response(status, headers, body);
    let count = Arc::new(AtomicUsize::new(0));

    let counter = Arc::clone(&count);
    tokio::spawn(async move {
        loop {
            let (mut socket, _) = listener.accept().await.unwrap();
            read_request(&mut socket).await;
            counter.fetch_add(1, Ordering::SeqCst);
            socket.write_all(response.as_bytes()).await.unwrap();
            socket.shutdown().await.unwrap();
        }
    });

    (config_for(addr), count)
}

/// A configuration whose base URL refuses connections. Tests that expect the
/// SDK to fail before sending use it, so a request that does go out fails
/// with a different error instead of reaching the network.
fn unreachable_config() -> Configuration {
    config_for("127.0.0.1:9".parse().unwrap())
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

fn empty_list_body(total: i32, limit: i32, offset: i32, has_more: bool) -> Value {
    json!({
        "images": [], "folders": [], "total": total, "limit": limit, "offset": offset,
        "has_more": has_more
    })
}

fn path_delete_body() -> Value {
    json!({
        "success": true,
        "message": "Path deleted",
        "remaining_paths": [],
        "image_deleted": true,
        "deleted_at": "2026-12-16T00:00:00.000Z"
    })
}

fn health_body() -> Value {
    json!({"status": "ok", "timestamp": "2026-12-16T00:00:00.000Z"})
}

/// Asserts that a call failed before sending, on `segment`.
fn assert_invalid_segment<R: Debug, E: Debug>(result: Result<R, Error<E>>, segment: &str) {
    match result {
        Err(Error::InvalidPathSegment(s)) => assert_eq!(s, segment),
        other => panic!("expected InvalidPathSegment({segment:?}), got {other:?}"),
    }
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

#[tokio::test]
async fn unset_api_key_and_user_agent_send_neither_header() {
    let (mut config, server) = serve_json(200, health_body()).await;
    config.bearer_access_token = None;
    config.user_agent = None;
    health_api::health_check(&config).await.unwrap();
    let req = server.await.unwrap();
    assert!(!req.headers.contains_key("authorization"));
    assert!(!req.headers.contains_key("user-agent"));
}

#[tokio::test]
async fn client_timeout_is_a_reqwest_timeout_error() {
    // The server reads the request and never answers.
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.unwrap();
        read_request(&mut socket).await;
        std::future::pending::<()>().await;
    });
    let mut config = config_for(addr);
    config.client = reqwest::Client::builder()
        .timeout(Duration::from_millis(50))
        .build()
        .unwrap();

    let err = usage_api::get_usage(&config).await.unwrap_err();

    assert!(err.to_string().starts_with("error in reqwest:"), "{err}");
    assert!(err.source().is_some());
    match err {
        Error::Reqwest(e) => assert!(e.is_timeout(), "{e}"),
        other => panic!("expected a reqwest timeout, got {other:?}"),
    }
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
async fn upload_image_sends_file_name_unencoded() {
    // The API stores the image under this name, so it must arrive as is.
    let (_dir, file) = temp_png("my cat 사진.png");
    let (config, server) = serve_json(201, upload_body("my cat 사진.png", "public")).await;

    images_api::upload_image(&config, &file, None, Some(Visibility::Public))
        .await
        .unwrap();

    let body = server.await.unwrap().text();
    assert!(
        body.contains(r#"name="file"; filename="my cat 사진.png""#),
        "{body}"
    );
    assert!(
        body.contains("name=\"visibility\"\r\n\r\npublic\r\n"),
        "{body}"
    );
}

#[tokio::test]
async fn upload_image_unknown_extension_is_octet_stream() {
    // The API detects the format from the bytes, so an unknown extension still
    // uploads; the part's type falls back to application/octet-stream.
    let (_dir, file) = temp_png("cat.unknownext");
    let (config, server) = serve_json(201, upload_body("cat.unknownext", "public")).await;

    images_api::upload_image(&config, &file, None, None)
        .await
        .unwrap();

    let body = server.await.unwrap().text();
    assert!(
        body.contains("Content-Type: application/octet-stream"),
        "{body}"
    );
}

#[tokio::test]
async fn upload_image_missing_file_is_io_error() {
    let config = unreachable_config();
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
async fn upload_image_path_conflict_without_existing_image() {
    // PATH_CONFLICT omits existing_image when the other image's row is gone.
    let (_dir, file) = temp_png("cat.png");
    let (config, _server) = serve_json(409, error_body("PATH_CONFLICT", 409)).await;

    let err = images_api::upload_image(&config, &file, None, None)
        .await
        .unwrap_err();

    let Error::ResponseError(content) = err else {
        panic!("expected a response error, got {err:?}");
    };
    let Some(images_api::UploadImageError::Status409(dup)) = content.entity else {
        panic!("expected Status409, got {:?}", content.entity);
    };
    assert_eq!(dup.error.code, "PATH_CONFLICT");
    assert!(dup.existing_image.is_none());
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
    let (config, server) = serve_json(200, empty_list_body(0, 50, 0, false)).await;
    images_api::list_images(&config, None, None, None)
        .await
        .unwrap();
    assert_eq!(server.await.unwrap().target, "/api/v1/images");
}

#[tokio::test]
async fn list_images_pages_with_limit_and_offset() {
    let (config, server) = serve_json(200, empty_list_body(25, 10, 10, true)).await;
    let page = images_api::list_images(&config, Some(10), Some(10), None)
        .await
        .unwrap();
    assert_eq!(
        server.await.unwrap().target,
        "/api/v1/images?limit=10&offset=10"
    );
    assert_eq!((page.total, page.offset, page.has_more), (25, 10, true));

    // The offset is sent without a limit too.
    let (config, server) = serve_json(200, empty_list_body(25, 50, 20, false)).await;
    let last = images_api::list_images(&config, None, Some(20), None)
        .await
        .unwrap();
    assert_eq!(server.await.unwrap().target, "/api/v1/images?offset=20");
    assert!(!last.has_more);
}

#[tokio::test]
async fn search_query_is_form_encoded() {
    let body = json!({"results": [], "total": 0, "query": "a&b=c/사진"});
    let (config, server) = serve_json(200, body).await;
    images_api::search_images(&config, "a&b=c/사진", None)
        .await
        .unwrap();
    assert_eq!(
        server.await.unwrap().target,
        "/api/v1/images/search?q=a%26b%3Dc%2F%EC%82%AC%EC%A7%84"
    );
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
    let (config, server) = serve_json(200, path_delete_body()).await;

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
    let config = unreachable_config();
    let err = images_api::delete_image_path(&config, "john", "../../a1b2c3d4e5f6a7b8")
        .await
        .unwrap_err();
    assert!(
        matches!(&err, Error::InvalidPathSegment(s) if s == ".."),
        "{err:?}"
    );
}

#[tokio::test]
async fn delete_image_path_refuses_empty_and_dot_parts() {
    let config = unreachable_config();
    for (username, filepath, segment) in [
        ("john", "", ""),
        ("john", "/", ""),
        ("john", "blog//cat.png", ""),
        ("john", "blog/", ""),
        ("john", "./cat.png", "."),
        ("john", "blog/../cat.png", ".."),
        ("", "cat.png", ""),
        ("..", "cat.png", ".."),
    ] {
        let result = images_api::delete_image_path(&config, username, filepath).await;
        assert_invalid_segment(result, segment);
    }
}

#[tokio::test]
async fn delete_image_path_drops_leading_slashes() {
    for filepath in ["/blog/cat.png", "//blog/cat.png"] {
        let (config, server) = serve_json(200, path_delete_body()).await;
        images_api::delete_image_path(&config, "john", filepath)
            .await
            .unwrap();
        assert_eq!(
            server.await.unwrap().target,
            "/api/v1/images/path/john/blog/cat.png",
            "{filepath:?}"
        );
    }
}

#[tokio::test]
async fn delete_image_path_encodes_non_ascii_and_keeps_unreserved() {
    let (config, server) = serve_json(200, path_delete_body()).await;
    images_api::delete_image_path(&config, "john", "사진/a-b_c.d~e.png")
        .await
        .unwrap();
    assert_eq!(
        server.await.unwrap().target,
        "/api/v1/images/path/john/%EC%82%AC%EC%A7%84/a-b_c.d~e.png"
    );
}

#[tokio::test]
async fn id_parameters_refuse_empty_and_dot_segments() {
    // An empty ID would turn GET /images/{id} into GET /images (the list), and
    // `..` would climb to another endpoint.
    let config = unreachable_config();
    for id in ["", ".", ".."] {
        assert_invalid_segment(images_api::get_image(&config, id).await, id);
        assert_invalid_segment(images_api::delete_image(&config, id).await, id);
        assert_invalid_segment(
            images_api::create_signed_url(&config, id, CreateSignedUrlRequest::default()).await,
            id,
        );
        assert_invalid_segment(
            images_api::update_visibility(&config, id, UpdateVisibilityRequest::default()).await,
            id,
        );
        assert_invalid_segment(presets_api::get_preset(&config, id).await, id);
        assert_invalid_segment(
            presets_api::update_preset(&config, id, UpdatePresetRequest::new()).await,
            id,
        );
        assert_invalid_segment(presets_api::delete_preset(&config, id).await, id);
    }
}

#[tokio::test]
async fn id_is_sent_as_one_path_segment() {
    // A slash, `?` or `#` in an ID must not add a path segment, a query or a
    // fragment.
    let (config, server) = serve_json(404, error_body("NOT_FOUND", 404)).await;
    images_api::get_image(&config, "a/b?c#d %")
        .await
        .unwrap_err();
    assert_eq!(
        server.await.unwrap().target,
        "/api/v1/images/a%2Fb%3Fc%23d%20%25"
    );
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
    let (config, server) = serve_json(200, health_body()).await;

    let resp = health_api::health_check(&config).await.unwrap();

    let req = server.await.unwrap();
    assert_eq!(req.method, "GET");
    assert_eq!(req.target, "/health");
    assert_eq!(resp.status, "ok");
}

// ============================================================
// Errors
// ============================================================

/// Defines a test that answers each documented status of one operation with
/// an error body and checks the variant it maps to. Every error body has the
/// same shape, so the variant must come from the status, never from the first
/// variant that parses.
macro_rules! status_variants_test {
    ($name:ident, |$config:ident| $call:expr,
     $api:ident::$error:ident { $($status:literal => $variant:ident),+ $(,)? }) => {
        #[tokio::test]
        async fn $name() {
            $({
                let code = concat!("CODE_", $status);
                let ($config, _server) = serve_json($status, error_body(code, $status)).await;
                let err = $call.unwrap_err();
                let Error::ResponseError(content) = err else {
                    panic!("{}: expected a response error, got {err:?}", $status);
                };
                assert_eq!(content.status, $status);
                match content.entity {
                    Some($api::$error::$variant(body)) => assert_eq!(body.error.code, code),
                    other => panic!("{}: expected {}, got {other:?}", $status, stringify!($variant)),
                }
            })+
        }
    };
}

const ID: &str = "a1b2c3d4e5f6a7b8";

status_variants_test!(
    create_signed_url_error_variants,
    |config| images_api::create_signed_url(&config, ID, CreateSignedUrlRequest::default()).await,
    images_api::CreateSignedUrlError {
        400 => Status400, 401 => Status401, 403 => Status403, 404 => Status404,
        429 => Status429, 500 => Status500,
    }
);

status_variants_test!(
    delete_image_error_variants,
    |config| images_api::delete_image(&config, ID).await,
    images_api::DeleteImageError {
        400 => Status400, 401 => Status401, 403 => Status403, 404 => Status404,
        429 => Status429, 500 => Status500,
    }
);

status_variants_test!(
    delete_image_path_error_variants,
    |config| images_api::delete_image_path(&config, "john", "blog/cat.png").await,
    images_api::DeleteImagePathError {
        400 => Status400, 401 => Status401, 403 => Status403, 404 => Status404,
        429 => Status429, 500 => Status500,
    }
);

status_variants_test!(
    get_image_error_variants,
    |config| images_api::get_image(&config, ID).await,
    images_api::GetImageError {
        400 => Status400, 401 => Status401, 403 => Status403, 404 => Status404,
        429 => Status429, 500 => Status500,
    }
);

status_variants_test!(
    list_images_error_variants,
    |config| images_api::list_images(&config, None, None, None).await,
    images_api::ListImagesError {
        400 => Status400, 401 => Status401, 403 => Status403, 429 => Status429,
        500 => Status500,
    }
);

status_variants_test!(
    search_images_error_variants,
    |config| images_api::search_images(&config, "cat", None).await,
    images_api::SearchImagesError {
        400 => Status400, 401 => Status401, 403 => Status403, 429 => Status429,
        500 => Status500,
    }
);

status_variants_test!(
    upload_image_error_variants,
    |config| {
        let (_dir, file) = temp_png("cat.png");
        images_api::upload_image(&config, &file, None, None).await
    },
    images_api::UploadImageError {
        400 => Status400, 401 => Status401, 403 => Status403, 404 => Status404,
        409 => Status409, 413 => Status413, 429 => Status429, 500 => Status500,
    }
);

status_variants_test!(
    update_visibility_error_variants,
    |config| images_api::update_visibility(&config, ID, UpdateVisibilityRequest::default()).await,
    images_api::UpdateVisibilityError {
        400 => Status400, 401 => Status401, 403 => Status403, 404 => Status404,
        429 => Status429, 500 => Status500,
    }
);

status_variants_test!(
    create_preset_error_variants,
    |config| {
        let request = CreatePresetRequest::new("thumbnail".into(), HashMap::new());
        presets_api::create_preset(&config, request).await
    },
    presets_api::CreatePresetError {
        400 => Status400, 401 => Status401, 403 => Status403, 409 => Status409,
        429 => Status429, 500 => Status500,
    }
);

status_variants_test!(
    delete_preset_error_variants,
    |config| presets_api::delete_preset(&config, "thumbnail").await,
    presets_api::DeletePresetError {
        401 => Status401, 403 => Status403, 404 => Status404, 429 => Status429,
        500 => Status500,
    }
);

status_variants_test!(
    get_preset_error_variants,
    |config| presets_api::get_preset(&config, ID).await,
    presets_api::GetPresetError {
        401 => Status401, 403 => Status403, 404 => Status404, 429 => Status429,
        500 => Status500,
    }
);

status_variants_test!(
    list_presets_error_variants,
    |config| presets_api::list_presets(&config).await,
    presets_api::ListPresetsError {
        401 => Status401, 403 => Status403, 429 => Status429, 500 => Status500,
    }
);

status_variants_test!(
    update_preset_error_variants,
    |config| presets_api::update_preset(&config, ID, UpdatePresetRequest::new()).await,
    presets_api::UpdatePresetError {
        400 => Status400, 401 => Status401, 403 => Status403, 404 => Status404,
        409 => Status409, 429 => Status429, 500 => Status500,
    }
);

status_variants_test!(
    get_settings_error_variants,
    |config| settings_api::get_settings(&config).await,
    settings_api::GetSettingsError {
        401 => Status401, 403 => Status403, 429 => Status429, 500 => Status500,
    }
);

status_variants_test!(
    update_settings_error_variants,
    |config| settings_api::update_settings(&config, UpdateSettingsRequest::new()).await,
    settings_api::UpdateSettingsError {
        400 => Status400, 401 => Status401, 403 => Status403, 404 => Status404,
        429 => Status429, 500 => Status500,
    }
);

status_variants_test!(
    get_usage_error_variants,
    |config| usage_api::get_usage(&config).await,
    usage_api::GetUsageError {
        401 => Status401, 403 => Status403, 429 => Status429, 500 => Status500,
    }
);

#[tokio::test]
async fn health_check_errors_are_unknown_value() {
    // The health endpoint documents no error responses.
    let (config, _server) = serve_json(503, error_body("UNAVAILABLE", 503)).await;
    let err = health_api::health_check(&config).await.unwrap_err();
    let Error::ResponseError(content) = err else {
        panic!("expected a response error, got {err:?}");
    };
    match content.entity {
        Some(health_api::HealthCheckError::UnknownValue(value)) => {
            assert_eq!(value["error"]["code"], "UNAVAILABLE")
        }
        other => panic!("expected UnknownValue, got {other:?}"),
    }
}

#[tokio::test]
async fn validation_error_keeps_details() {
    let body = json!({
        "error": {
            "code": "VALIDATION_ERROR",
            "message": "Request validation failed",
            "status": 400,
            "details": [{"path": "name", "message": "Too small", "code": "too_small"}]
        }
    });
    let (config, _server) = serve_json(400, body).await;

    let request = CreatePresetRequest::new(String::new(), HashMap::new());
    let err = presets_api::create_preset(&config, request)
        .await
        .unwrap_err();

    let Error::ResponseError(content) = err else {
        panic!("expected a response error, got {err:?}");
    };
    match content.entity {
        Some(presets_api::CreatePresetError::Status400(body)) => {
            assert_eq!(body.error.code, "VALIDATION_ERROR");
            assert_eq!(body.error.details.unwrap()[0]["path"], "name");
        }
        other => panic!("expected Status400, got {other:?}"),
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
async fn rate_limit_and_server_errors_are_not_retried() {
    // The SDK has no retry: one request, then the error goes back to the
    // caller, who can wait for Retry-After or `retry_after`.
    for status in [429, 500, 503] {
        let headers = [("content-type", "application/json"), ("retry-after", "1")];
        let body = error_body("ERROR", status).to_string();
        let (config, requests) = serve_counting(status, &headers, &body).await;

        let err = images_api::list_images(&config, None, None, None)
            .await
            .unwrap_err();

        assert!(
            matches!(&err, Error::ResponseError(c) if c.status == status),
            "{err:?}"
        );
        assert_eq!(requests.load(Ordering::SeqCst), 1, "status {status}");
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

#[tokio::test]
async fn json_content_type_with_charset_is_accepted() {
    let headers = [("content-type", "application/json; charset=utf-8")];
    let (config, _server) = serve(200, &headers, &health_body().to_string()).await;
    let resp = health_api::health_check(&config).await.unwrap();
    assert_eq!(resp.status, "ok");
}

#[tokio::test]
async fn success_without_content_type_is_serde_error() {
    let (config, _server) = serve(200, &[], &health_body().to_string()).await;
    let err = health_api::health_check(&config).await.unwrap_err();
    match err {
        Error::Serde(e) => assert!(e.to_string().contains("application/octet-stream"), "{e}"),
        other => panic!("expected a serde error, got {other:?}"),
    }
}

#[tokio::test]
async fn malformed_or_mismatched_success_body_is_serde_error() {
    for body in [r#"{"status":"#, r#"{"unexpected":true}"#] {
        let (config, _server) = serve(200, JSON, body).await;
        let err = health_api::health_check(&config).await.unwrap_err();
        assert!(matches!(err, Error::Serde(_)), "{body}: {err:?}");
    }
}

#[tokio::test]
async fn empty_error_body_has_no_entity() {
    let (config, _server) = serve(401, &[], "").await;
    let err = settings_api::get_settings(&config).await.unwrap_err();
    let Error::ResponseError(content) = err else {
        panic!("expected a response error, got {err:?}");
    };
    assert_eq!(content.status, 401);
    assert_eq!(content.content, "");
    assert!(content.entity.is_none());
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
    assert!(err.source().is_some());

    let err: Error<()> = Error::InvalidPathSegment("..".into());
    assert_eq!(
        err.to_string(),
        r#"error in request: invalid path segment "..""#
    );
    assert!(err.source().is_none());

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
