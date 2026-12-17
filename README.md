# img-src Rust SDK

Rust client for the [img-src](https://img-src.io) image processing and delivery API.

[![Crates.io](https://img.shields.io/crates/v/img_src?style=for-the-badge&logo=rust&logoColor=white&label=crates.io&color=e6590a&labelColor=2b2d42)](https://crates.io/crates/img_src)
[![docs.rs](https://img.shields.io/docsrs/img_src?style=for-the-badge&logo=docs.rs&logoColor=white&label=docs.rs&color=1a73e8&labelColor=2b2d42)](https://docs.rs/img_src)
[![License: MIT](https://img.shields.io/badge/LICENSE_//_MIT-3b5bdb?style=for-the-badge&labelColor=eff6ff)](https://opensource.org/licenses/MIT)

img-src stores your original images and serves resized and converted versions
(WebP, AVIF, JPEG, PNG, JPEG XL) from its CDN, driven by URL parameters. This
crate wraps the management API: upload, list, search and delete images, create
signed URLs for private images, manage transformation presets, and read
settings and usage.

## Installation

```toml
[dependencies]
img_src = "0.4"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

The crate needs Rust 1.85 or newer and a Tokio runtime. TLS uses `native-tls`
by default; to use rustls instead:

```toml
img_src = { version = "0.4", default-features = false, features = ["rustls-tls"] }
```

## Usage

Create an API key (prefix `imgsrc_`) at <https://img-src.io/settings> and set it
as the bearer token. Every operation is an async function that takes the
configuration first.

```rust,no_run
use img_src::apis::configuration::Configuration;
use img_src::apis::images_api;
use img_src::models::Visibility;
use std::path::Path;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut config = Configuration::new();
    config.bearer_access_token = Some(std::env::var("IMGSRC_API_KEY")?);

    // `target_path` is a folder: this stores the image as blog/2024/photo.jpg.
    let uploaded = images_api::upload_image(
        &config,
        Path::new("photo.jpg"),
        Some("blog/2024"),
        Some(Visibility::Public),
    )
    .await?;
    println!("{} -> {}", uploaded.id, uploaded.available_formats.webp);

    // List the folder's images, 20 at a time.
    let page = images_api::list_images(&config, Some(20), None, Some("blog/2024")).await?;
    println!("{} images, more: {}", page.total, page.has_more);

    // Serve it resized through the CDN:
    // https://img-src.io/i/{username}/blog/2024/photo.webp?w=800&h=600&fit=cover&q=85
    Ok(())
}
```

## Operations

| Module | Function | Request |
|--------|----------|---------|
| [`images_api`](https://docs.rs/img_src/latest/img_src/apis/images_api/) | `upload_image` | `POST /api/v1/images` |
| | `list_images` | `GET /api/v1/images` |
| | `search_images` | `GET /api/v1/images/search` |
| | `get_image` | `GET /api/v1/images/{id}` |
| | `delete_image` | `DELETE /api/v1/images/{id}` |
| | `create_signed_url` (Pro) | `POST /api/v1/images/{id}/signed-url` |
| | `update_visibility` (Pro for private) | `PATCH /api/v1/images/{id}/visibility` |
| | `delete_image_path` | `DELETE /api/v1/images/path/{username}/{filepath}` |
| [`presets_api`](https://docs.rs/img_src/latest/img_src/apis/presets_api/) (Pro) | `list_presets` | `GET /api/v1/settings/presets` |
| | `create_preset` | `POST /api/v1/settings/presets` |
| | `get_preset` | `GET /api/v1/settings/presets/{id}` |
| | `update_preset` | `PUT /api/v1/settings/presets/{id}` |
| | `delete_preset` | `DELETE /api/v1/settings/presets/{name}` |
| [`settings_api`](https://docs.rs/img_src/latest/img_src/apis/settings_api/) | `get_settings` | `GET /api/v1/settings` |
| | `update_settings` | `PUT /api/v1/settings` |
| [`usage_api`](https://docs.rs/img_src/latest/img_src/apis/usage_api/) | `get_usage` | `GET /api/v1/usage` |
| [`health_api`](https://docs.rs/img_src/latest/img_src/apis/health_api/) | `health_check` | `GET /health` |

Request and response types live in [`img_src::models`](https://docs.rs/img_src/latest/img_src/models/).

`delete_image_path` takes the file path as it appears after the username, for
example `"blog/2024/photo.png"`. A path with a leading slash, an empty part
(`"blog//photo.png"`), `.` or `..` fails with `Error::InvalidPathSegment`
before any request is sent. Before 0.4.1 a leading slash was silently removed.
API key management, passkeys, account deletion and subscription changes need a
signed-in browser session, so this SDK does not include them.

In update requests, a field left as `None` is not changed. Fields that the API
lets you clear take `Option<Option<T>>`: `Some(None)` sends `null`.

```rust,no_run
# use img_src::apis::{configuration::Configuration, presets_api};
# use img_src::models::UpdatePresetRequest;
# async fn run(config: &Configuration) -> Result<(), Box<dyn std::error::Error>> {
let request = UpdatePresetRequest {
    description: Some(None), // clear the description
    ..UpdatePresetRequest::new()
};
presets_api::update_preset(config, "preset-id", request).await?;
# Ok(())
# }
```

## Error Handling

Operations return `Result<T, Error<E>>`, where `E` is the operation's error
enum. An HTTP error becomes `Error::ResponseError`, which carries the status,
headers, raw body and the body parsed into the variant for that status
(`UnknownValue` for any status the operation does not document).

```rust,no_run
use img_src::apis::configuration::Configuration;
use img_src::apis::{images_api::{self, GetImageError}, Error};

#[tokio::main]
async fn main() {
    let mut config = Configuration::new();
    config.bearer_access_token = Some("imgsrc_your_key".to_string());

    match images_api::get_image(&config, "a1b2c3d4e5f6a7b8").await {
        Ok(image) => println!("{:?}", image.urls.webp),
        Err(Error::ResponseError(response)) => match response.entity {
            Some(GetImageError::Status404(_)) => println!("no such image"),
            Some(GetImageError::Status429(body)) => {
                // The rate limit also sets Retry-After and X-RateLimit-* headers.
                println!("rate limited until {:?}", body.error.retry_after);
            }
            _ => println!("HTTP {}: {}", response.status, response.content),
        },
        Err(other) => println!("request failed: {other}"),
    }
}
```

Every request is rate limited per account: 100 requests per minute on Free,
500 on Pro.

## Configuration

`Configuration` holds the base URL (default `https://api.img-src.io`), the
user agent, the API key and the `reqwest::Client`. Supply your own client for
timeouts or proxies:

```rust,no_run
use img_src::apis::configuration::Configuration;
use std::time::Duration;

let mut config = Configuration::new();
config.client = reqwest::Client::builder()
    .timeout(Duration::from_secs(30))
    .build()
    .unwrap();
config.bearer_access_token = Some("imgsrc_your_key".to_string());
```

## Development

This crate was first generated from the API's OpenAPI specification and is now
maintained by hand. See [CONTRIBUTING.md](CONTRIBUTING.md). The crate is
pre-1.0, so minor versions may contain breaking changes; pin the version you
use.

Report bugs and request missing endpoints or parameters in this repository's
[issues](https://github.com/img-src-io/sdk-rust/issues). Full API documentation
is at <https://docs.img-src.io>.
