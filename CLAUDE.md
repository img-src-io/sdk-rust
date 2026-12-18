# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

Rust SDK for the [img-src](https://img-src.io) image processing and delivery API (crate `img_src`). It was first generated from the API's OpenAPI specification and is now maintained by hand: edit the source directly. There is no generator step.

The SDK covers the operations an `imgsrc_` API key can call: images, presets, settings, usage and health. API key management, passkeys, account deletion and subscription changes need a session JWT and are left out on purpose.

## Commands

```bash
cargo build                               # Build the library
cargo test                                # Unit, contract and README doc tests
cargo fmt --check                         # Check formatting
cargo clippy --all-targets -- -D warnings # Lint
cargo doc --open                          # Generate and view API docs
```

### CI Checks (all must pass)

```bash
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo build && cargo test
```

CI (`.github/workflows/ci.yml`) runs these on stable and `cargo build` on the MSRV, Rust 1.85 (`rust-version` in `Cargo.toml`). Raising a dependency that needs a newer Rust means raising `rust-version` and the CI MSRV job together.

## Architecture

```
src/
├── lib.rs              # Crate root; includes README.md as crate docs (its examples are doctests)
├── apis/
│   ├── mod.rs          # Error<T>, ResponseContent<T>, api_error! macro, request()/send() helpers
│   ├── configuration.rs # Configuration (base_path, user_agent, client, bearer_access_token)
│   ├── images_api.rs   # Upload, list, search, get, delete, signed URL, visibility, delete by path
│   ├── presets_api.rs  # Transformation preset CRUD (Pro)
│   ├── settings_api.rs # User settings get/update
│   ├── usage_api.rs    # Usage statistics
│   └── health_api.rs   # Health check (no auth)
└── models/
    ├── mod.rs          # Re-exports every model; deserialize_some helper
    └── *.rs            # Serde request/response structs and enums
```

All API functions are async, take `&Configuration` first, and return `Result<T, Error<OperationError>>`. An operation is three lines: `request(config, method, &[path segments])`, optional `.query()`/`.json()`/`.multipart()`, then `send(config, req)`.

### Key Patterns

- **Error enums**: declare them with `api_error!`, listing each documented status and its body type. The variant is picked by HTTP status, then the body is parsed; any other status, or a body that does not parse, becomes `UnknownValue`. Do not go back to `#[serde(untagged)]`: every error body has the same shape, so untagged parsing always picks the first variant. Every authenticated operation lists 403 (API key scope) and 429 (rate limit) besides its own statuses.
- **Path parameters**: pass them as separate segments to `request()`, which percent-encodes each one (space is `%20`, not `+`). `delete_image_path` splits `filepath` on `/` so nested paths keep their slashes. `request()` refuses empty, `.` and `..` segments with `Error::InvalidPathSegment`, because the URL parser would resolve them and send the request to another endpoint (`images/path/john/../../{id}` becomes `DELETE images/{id}`). A leading `/` in `filepath` is not trimmed: it makes an empty first segment and fails with `InvalidPathSegment("")` before any request, as in the other SDKs.
- **`Configuration`'s `Debug` is hand-written** to redact `bearer_access_token`; keep it that way when adding fields.
- **Request bodies are required parameters**, never `Option`: `.json(&None)` sends `null`, which the API rejects with 400. `CreateSignedUrlRequest::default()` sends `{}`.
- **Upload**: `reqwest::multipart::Form::file` streams the file with its name and a MIME type guessed from the extension. `target_path` is a folder; the API stores the image at `{target_path}/{file name}`.
- **Auth**: bearer token from `config.bearer_access_token`. The default user agent is `img-src-rust/<crate version>`.
- **TLS features**: `native-tls` (default) or `rustls-tls`.

### Optional, Nullable and Required-Nullable Fields

- Optional response fields are `Option<T>` with `skip_serializing_if = "Option::is_none"`.
- Fields that are `required` and `nullable` in the API must serialize as `null`, so they carry no `skip_serializing_if`: all 5 fields of `plan_limits.rs`, `preset.rs` `description`, `usage_response.rs` `subscription_ends_at`.
- Request fields the API lets you clear with `null` are `Option<Option<T>>` with `default`, `deserialize_with = "super::deserialize_some"` and `skip_serializing_if = "Option::is_none"`: `update_preset_request.rs` `description`, `update_settings_request.rs` `default_max_width`/`default_max_height`. `None` omits the field, `Some(None)` sends `null`.
- `PlanStatus` has a `#[serde(other)] Unknown` variant because the server writes `plan_status` from the database without validating it.

## Source of Truth

The API is defined in the main img-src repository (`api/openapi.json`, generated from the server's Zod schemas). When the spec and the server code disagree, follow the server code. Known case: the spec documents upload's 409 as a plain `ErrorResponse`, but the server returns `DuplicateImageResponse` with `existing_image`. Mirror API changes here by hand.

## Deployment

### Publishing to crates.io

1. Update `version` in `Cargo.toml`
2. Commit: `git commit -am "Bump version to X.Y.Z"`
3. Tag and push: `git tag vX.Y.Z && git push origin main --tags`
4. CD workflow (`.github/workflows/cd.yml`) auto-publishes to crates.io

The CD workflow verifies the tag matches `Cargo.toml` version, runs build + tests, then publishes. Requires `CARGO_REGISTRY_TOKEN` GitHub secret (from https://crates.io/settings/tokens).

## Testing

```bash
cargo test
```

- `tests/apis_test.rs` — contract tests. Each operation runs against a one-shot local HTTP server (`serve()`, plain Tokio, no mock crate), which records the method, path, query, headers and body the SDK sends and answers with a response shaped like the API's. `status_variants_test!` checks every documented status of every operation against its error variant; extend its list when an operation gains a status. Other error tests cover 429 headers, the absence of retries (`serve_counting()`), client timeouts and non-JSON bodies. Add a test here for every request or response change.
- `tests/models_test.rs` — serde round-trips, realistic API responses, null vs omitted fields, enums.
- README examples compile as doctests (`no_run`).

### Integration Tests

Full end-to-end test against the live API. Marked `#[ignore]` to avoid CI failures.

```bash
IMGSRC_API_KEY=imgsrc_... cargo test --test integration_test -- --ignored --nocapture
```

Requires a valid API key; `IMGSRC_SERVER_URL` overrides the base URL. List and search poll until the new upload shows, waiting 250 ms at first and doubling up to 2 s, within a fixed bound; a guard deletes the image and preset and restores `default_quality` if the test panics, and the preset step first deletes `__sdk_test_rust_` presets older than 10 minutes, left by runs that were killed. Covers: health, upload, list, search, get, update visibility, delete, settings, usage, presets (Pro), signed URLs (Pro).

## Pull Requests

Write PR titles and bodies in English. The body follows `.github/PULL_REQUEST_TEMPLATE.md`: Summary, Problem, Changes, Testing, Compatibility, Not covered, Follow-ups, Checklist. Drop sections that do not apply.
