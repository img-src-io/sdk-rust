//! Full integration test exercising every SDK API function against the live server.
//!
//! Requires `IMGSRC_API_KEY` environment variable to be set.
//!
//! Run with:
//! ```sh
//! IMGSRC_API_KEY=imgsrc_... cargo test --test integration_test -- --ignored --nocapture
//! ```

use img_src::apis::configuration::Configuration;
use img_src::apis::{health_api, images_api, presets_api, settings_api, usage_api};
use img_src::models::{
    CreatePresetRequest, CreateSignedUrlRequest, UpdatePresetRequest, UpdateSettingsRequest,
    UpdateVisibilityRequest, Visibility,
};
use std::io::Write;
use std::time::{Duration, Instant};

/// Valid 8x8 red PNG (314 bytes) — above API minimum of 100 bytes.
const TINY_PNG: &[u8] = &[
    0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, // PNG signature
    0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44, 0x52, // IHDR chunk
    0x00, 0x00, 0x00, 0x08, 0x00, 0x00, 0x00, 0x08, // 8x8
    0x08, 0x02, 0x00, 0x00, 0x00, 0x4B, 0x6D, 0x29, // 8-bit RGB
    0xDC, 0x00, 0x00, 0x00, 0x22, 0x74, 0x45, 0x58, // tEXt chunk
    0x74, 0x43, 0x6F, 0x6D, 0x6D, 0x65, 0x6E, 0x74, 0x00, 0x53, 0x44, 0x4B, 0x20, 0x69, 0x6E, 0x74,
    0x65, 0x67, 0x72, 0x61, 0x74, 0x69, 0x6F, 0x6E, 0x20, 0x74, 0x65, 0x73, 0x74, 0x20, 0x69, 0x6D,
    0x61, 0x67, 0x65, 0x37, 0x51, 0x99, 0xD1, 0x00, // IDAT chunk
    0x00, 0x00, 0xD3, 0x49, 0x44, 0x41, 0x54, 0x78, 0x01, 0x01, 0xC8, 0x00, 0x37, 0xFF, 0x00, 0xFF,
    0x00, 0x00, 0xFF, 0x00, 0x00, 0xFF, 0x00, 0x00, 0xFF, 0x00, 0x00, 0xFF, 0x00, 0x00, 0xFF, 0x00,
    0x00, 0xFF, 0x00, 0x00, 0xFF, 0x00, 0x00, 0x00, 0xFF, 0x00, 0x00, 0xFF, 0x00, 0x00, 0xFF, 0x00,
    0x00, 0xFF, 0x00, 0x00, 0xFF, 0x00, 0x00, 0xFF, 0x00, 0x00, 0xFF, 0x00, 0x00, 0xFF, 0x00, 0x00,
    0x00, 0xFF, 0x00, 0x00, 0xFF, 0x00, 0x00, 0xFF, 0x00, 0x00, 0xFF, 0x00, 0x00, 0xFF, 0x00, 0x00,
    0xFF, 0x00, 0x00, 0xFF, 0x00, 0x00, 0xFF, 0x00, 0x00, 0x00, 0xFF, 0x00, 0x00, 0xFF, 0x00, 0x00,
    0xFF, 0x00, 0x00, 0xFF, 0x00, 0x00, 0xFF, 0x00, 0x00, 0xFF, 0x00, 0x00, 0xFF, 0x00, 0x00, 0xFF,
    0x00, 0x00, 0x00, 0xFF, 0x00, 0x00, 0xFF, 0x00, 0x00, 0xFF, 0x00, 0x00, 0xFF, 0x00, 0x00, 0xFF,
    0x00, 0x00, 0xFF, 0x00, 0x00, 0xFF, 0x00, 0x00, 0xFF, 0x00, 0x00, 0x00, 0xFF, 0x00, 0x00, 0xFF,
    0x00, 0x00, 0xFF, 0x00, 0x00, 0xFF, 0x00, 0x00, 0xFF, 0x00, 0x00, 0xFF, 0x00, 0x00, 0xFF, 0x00,
    0x00, 0xFF, 0x00, 0x00, 0x00, 0xFF, 0x00, 0x00, 0xFF, 0x00, 0x00, 0xFF, 0x00, 0x00, 0xFF, 0x00,
    0x00, 0xFF, 0x00, 0x00, 0xFF, 0x00, 0x00, 0xFF, 0x00, 0x00, 0xFF, 0x00, 0x00, 0x00, 0xFF, 0x00,
    0x00, 0xFF, 0x00, 0x00, 0xFF, 0x00, 0x00, 0xFF, 0x00, 0x00, 0xFF, 0x00, 0x00, 0xFF, 0x00, 0x00,
    0xFF, 0x00, 0x00, 0xFF, 0x00, 0x00, 0x28, 0xFF, 0x3F, 0xC1, 0x82, 0x65, 0x0C, 0x10, 0x00,
    0x00, // IEND chunk
    0x00, 0x00, 0x49, 0x45, 0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82,
];

fn make_config() -> Configuration {
    let api_key =
        std::env::var("IMGSRC_API_KEY").expect("IMGSRC_API_KEY environment variable must be set");
    let mut config = Configuration::new();
    config.bearer_access_token = Some(api_key);
    if let Ok(server_url) = std::env::var("IMGSRC_SERVER_URL") {
        config.base_path = server_url;
    }
    config
}

fn write_temp_png() -> (tempfile::NamedTempFile, std::path::PathBuf) {
    // The API strips leading dots from file names, so avoid tempfile's ".tmp" prefix.
    let mut tmp = tempfile::Builder::new()
        .prefix("sdk-test-")
        .suffix(".png")
        .tempfile()
        .expect("failed to create temp file");
    tmp.write_all(TINY_PNG).expect("failed to write temp PNG");
    // Append unique data after IEND so each run produces a different content hash.
    // PNG parsers ignore trailing data after IEND.
    let unique = format!("unique:{}:{}", std::process::id(), chrono_like_now());
    tmp.write_all(unique.as_bytes())
        .expect("failed to write unique suffix");
    tmp.flush().expect("failed to flush temp file");
    let path = tmp.path().to_path_buf();
    (tmp, path)
}

/// Name prefix of the presets this test creates. Other SDKs' tests use their
/// own names, so deleting leftovers with this prefix leaves their runs alone.
const PRESET_PREFIX: &str = "__sdk_test_rust_";

/// Undoes what the test changed on the account, also when it panics: deletes
/// the image and the preset, and restores the default quality.
struct CleanupGuard<'a> {
    config: &'a Configuration,
    image_id: Option<String>,
    preset_name: Option<String>,
    original_quality: Option<i32>,
}

impl Drop for CleanupGuard<'_> {
    fn drop(&mut self) {
        let (image_id, preset_name, quality) = (
            self.image_id.take(),
            self.preset_name.take(),
            self.original_quality.take(),
        );
        if image_id.is_none() && preset_name.is_none() && quality.is_none() {
            return;
        }
        let mut config = self.config.clone();
        // Drop cannot await, and the test's runtime may be panicking: run the
        // cleanup on its own runtime in another thread. It needs its own client
        // too: the pooled connections of the test's client are driven by the
        // test's runtime, which is blocked in `join()` below, so reusing one
        // would hang. The timeout bounds the cleanup if the API does not answer.
        config.client = reqwest::Client::builder()
            .timeout(Duration::from_secs(30))
            .build()
            .unwrap();
        let _ = std::thread::spawn(move || {
            let rt = tokio::runtime::Runtime::new().unwrap();
            rt.block_on(async {
                if let Some(id) = image_id {
                    eprintln!("[CLEANUP] deleting test image {id}");
                    let _ = images_api::delete_image(&config, &id).await;
                }
                if let Some(name) = preset_name {
                    eprintln!("[CLEANUP] deleting test preset {name}");
                    let _ = presets_api::delete_preset(&config, &name).await;
                }
                if let Some(quality) = quality {
                    eprintln!("[CLEANUP] restoring default_quality {quality}");
                    let request = UpdateSettingsRequest {
                        default_quality: Some(quality),
                        ..UpdateSettingsRequest::new()
                    };
                    let _ = settings_api::update_settings(&config, request).await;
                }
            });
        })
        .join();
    }
}

/// Runs `check` until it returns `Some`, for at most `bound`. The API is
/// eventually consistent, so a new upload can take a moment to show in list
/// and search; polling returns as soon as it does. The wait between attempts
/// starts at 250 ms and doubles up to 2 s, which keeps a slow index from
/// spending the free plan's 100 requests a minute.
async fn poll_until<T>(
    what: &str,
    bound: Duration,
    mut check: impl AsyncFnMut() -> Option<T>,
) -> Option<T> {
    let start = Instant::now();
    let mut attempt = 0;
    let mut delay = Duration::from_millis(250);
    loop {
        attempt += 1;
        if let Some(found) = check().await {
            println!(
                "[POLL] {what}: found on attempt {attempt} after {:?}",
                start.elapsed()
            );
            return Some(found);
        }
        if start.elapsed() >= bound {
            println!("[POLL] {what}: not found after {attempt} attempts in {bound:?}");
            return None;
        }
        tokio::time::sleep(delay).await;
        delay = (delay * 2).min(Duration::from_secs(2));
    }
}

#[tokio::test]
#[ignore] // requires IMGSRC_API_KEY env var — run with: cargo test --test integration_test -- --ignored
async fn full_integration() {
    let started = Instant::now();
    let config = make_config();
    let mut cleanup = CleanupGuard {
        config: &config,
        image_id: None,
        preset_name: None,
        original_quality: None,
    };

    // ── 0. health_check ──────────────────────────────────────────────
    let health = health_api::health_check(&config)
        .await
        .expect("health_check failed");
    assert_eq!(health.status, "ok");
    println!("[PASS] health_check");

    // ── 1. get_settings ──────────────────────────────────────────────
    let settings_resp = settings_api::get_settings(&config)
        .await
        .expect("get_settings failed");
    let settings = &settings_resp.settings;
    let username = settings.username.clone();
    let plan = settings.plan.clone();
    let original_quality = settings.default_quality;
    println!("[PASS] get_settings: plan={plan}");

    let is_pro = plan == "pro";

    // ── 2. get_usage ─────────────────────────────────────────────────
    let usage = usage_api::get_usage(&config)
        .await
        .expect("get_usage failed");
    assert_eq!(usage.plan, plan, "usage plan should match settings plan");
    println!(
        "[PASS] get_usage: plan={}, total_images={}, storage={:.2} MB",
        usage.plan, usage.total_images, usage.storage_used_mb
    );

    // ── 3. upload_image ──────────────────────────────────────────────
    let (_tmp_file, tmp_path) = write_temp_png();
    let file_name = tmp_path.file_name().unwrap().to_str().unwrap().to_owned();
    let upload = images_api::upload_image(
        &config,
        &tmp_path,
        Some("__sdk_test"),
        Some(Visibility::Public),
    )
    .await
    .expect("upload_image failed");
    let image_id = upload.id.clone();
    cleanup.image_id = Some(image_id.clone());
    assert!(!image_id.is_empty(), "image ID should not be empty");
    assert_eq!(upload.visibility, Visibility::Public);
    // target_path is a folder: the API appends the file's own name.
    assert_eq!(upload.paths, vec![format!("__sdk_test/{file_name}")]);
    assert_eq!(upload.url, format!("/{username}/__sdk_test/{file_name}"));
    println!("[PASS] upload_image: id={image_id}, size={}", upload.size);

    // ── 4. list_images ───────────────────────────────────────────────
    let list = poll_until("list_images", Duration::from_secs(15), async || {
        let list = images_api::list_images(&config, Some(100), Some(0), Some("__sdk_test"))
            .await
            .expect("list_images failed");
        list.images
            .iter()
            .any(|img| img.id == image_id)
            .then_some(list)
    })
    .await
    .expect("uploaded image should appear in list_images");
    println!("[PASS] list_images: total={}", list.total);

    // ── 5. search_images ─────────────────────────────────────────────
    let stem = file_name.trim_end_matches(".png");
    let search = poll_until("search_images", Duration::from_secs(10), async || {
        let search = images_api::search_images(&config, stem, Some(10))
            .await
            .expect("search_images failed");
        search
            .results
            .iter()
            .any(|r| r.id == image_id)
            .then_some(search)
    })
    .await;
    match search {
        Some(search) => println!("[PASS] search_images: results={}", search.total),
        None => println!(
            "[WARN] search_images: image not found within the bound (dev indexing delay), continuing..."
        ),
    }

    // ── 6. get_image ─────────────────────────────────────────────────
    let meta = images_api::get_image(&config, &image_id)
        .await
        .expect("get_image failed");
    assert_eq!(meta.id, image_id);
    assert_eq!(meta.visibility, Visibility::Public);
    println!(
        "[PASS] get_image: id={}, visibility={:?}, hash={}",
        meta.id, meta.visibility, meta.metadata.hash
    );

    // ── 7. update_visibility → private ───────────────────────────────
    if is_pro {
        let vis_resp = images_api::update_visibility(
            &config,
            &image_id,
            UpdateVisibilityRequest::new(Visibility::Private),
        )
        .await
        .expect("update_visibility (to private) failed");
        assert_eq!(vis_resp.visibility, Visibility::Private);
        println!("[PASS] update_visibility: → private");

        // ── 8. update_visibility → public ────────────────────────────────
        let vis_resp = images_api::update_visibility(
            &config,
            &image_id,
            UpdateVisibilityRequest::new(Visibility::Public),
        )
        .await
        .expect("update_visibility (to public) failed");
        assert_eq!(vis_resp.visibility, Visibility::Public);
        println!("[PASS] update_visibility: → public");
    } else {
        println!("[SKIP] update_visibility: requires Pro plan");
    }

    // ── 9. create_signed_url (Pro only) ──────────────────────────────
    if is_pro {
        let signed = images_api::create_signed_url(
            &config,
            &image_id,
            CreateSignedUrlRequest {
                expires_in_seconds: Some(300),
            },
        )
        .await
        .expect("create_signed_url failed");
        assert!(
            !signed.signed_url.is_empty(),
            "signed URL should not be empty"
        );
        assert_eq!(signed.expires_in_seconds, 300);
        println!(
            "[PASS] create_signed_url: expires_at={}, len={}",
            signed.expires_at,
            signed.signed_url.len()
        );
    } else {
        println!("[SKIP] create_signed_url: requires Pro plan");
    }

    // ── 10-14. Presets (Pro only) ────────────────────────────────────
    if is_pro {
        // 10. list_presets
        let presets_before = presets_api::list_presets(&config)
            .await
            .expect("list_presets failed");
        println!("[PASS] list_presets: total={}", presets_before.total);

        // A run killed before its guard ran (Ctrl-C, a CI timeout) leaves its
        // preset behind. Delete those so they cannot pile up towards the
        // account's preset limit, but only after 10 minutes: a younger one may
        // belong to a run still going on the same account.
        let now = chrono_like_now();
        let is_leftover = |name: &str| {
            name.strip_prefix(PRESET_PREFIX)
                .and_then(|rest| rest.rsplit('_').next())
                .and_then(|secs| secs.parse::<u64>().ok())
                .is_some_and(|created| now.saturating_sub(created) > 600)
        };
        for leftover in presets_before
            .presets
            .iter()
            .filter(|p| is_leftover(&p.name))
        {
            let result = presets_api::delete_preset(&config, &leftover.name).await;
            println!(
                "[CLEANUP] deleting leftover preset {}: {}",
                leftover.name,
                if result.is_ok() { "ok" } else { "failed" }
            );
        }

        // 11. create_preset
        // A unique name, so a preset left by an interrupted run cannot make
        // this run fail with 409.
        let preset_name = format!(
            "{PRESET_PREFIX}{}_{}",
            std::process::id(),
            chrono_like_now()
        );
        let mut params = std::collections::HashMap::new();
        params.insert("w".to_string(), serde_json::json!(200));
        params.insert("h".to_string(), serde_json::json!(200));
        params.insert("fit".to_string(), serde_json::json!("cover"));
        let preset = presets_api::create_preset(
            &config,
            CreatePresetRequest {
                name: preset_name.clone(),
                description: Some("SDK integration test preset".to_string()),
                params,
            },
        )
        .await
        .expect("create_preset failed");
        cleanup.preset_name = Some(preset_name.clone());
        let preset_id = preset.id.clone();
        assert_eq!(preset.name, preset_name);
        println!("[PASS] create_preset: id={preset_id}, name={}", preset.name);

        // 12. get_preset
        let fetched = presets_api::get_preset(&config, &preset_id)
            .await
            .expect("get_preset failed");
        assert_eq!(fetched.id, preset_id);
        assert_eq!(fetched.name, preset_name);
        println!(
            "[PASS] get_preset: id={}, name={}",
            fetched.id, fetched.name
        );

        // 13. update_preset
        let updated = presets_api::update_preset(
            &config,
            &preset_id,
            UpdatePresetRequest {
                description: Some(Some("Updated SDK test preset".to_string())),
                ..UpdatePresetRequest::new()
            },
        )
        .await
        .expect("update_preset failed");
        assert_eq!(
            updated.description.as_deref(),
            Some("Updated SDK test preset")
        );
        println!("[PASS] update_preset: description updated");

        // 14. delete_preset
        let deleted = presets_api::delete_preset(&config, &preset_name)
            .await
            .expect("delete_preset failed");
        assert!(deleted.success);
        cleanup.preset_name = None;
        println!("[PASS] delete_preset: success={}", deleted.success);
    } else {
        println!("[SKIP] presets (10-14): requires Pro plan");
    }

    // ── 15. delete_image ─────────────────────────────────────────────
    let del = images_api::delete_image(&config, &image_id)
        .await
        .expect("delete_image failed");
    assert!(del.success);
    // Disarm the cleanup guard since we deleted manually
    cleanup.image_id = None;
    println!(
        "[PASS] delete_image: id={image_id}, success=true, message={}",
        del.message
    );

    // ── 16. update_settings ──────────────────────────────────────────
    let new_quality = if original_quality == 85 { 80 } else { 85 };
    cleanup.original_quality = Some(original_quality);
    let updated_settings = settings_api::update_settings(
        &config,
        UpdateSettingsRequest {
            default_quality: Some(new_quality),
            ..UpdateSettingsRequest::new()
        },
    )
    .await
    .expect("update_settings failed");
    assert_eq!(updated_settings.settings.default_quality, new_quality);
    println!(
        "[PASS] update_settings: default_quality {} → {}",
        original_quality, new_quality
    );

    // ── 17. revert settings ──────────────────────────────────────────
    let reverted = settings_api::update_settings(
        &config,
        UpdateSettingsRequest {
            default_quality: Some(original_quality),
            ..UpdateSettingsRequest::new()
        },
    )
    .await
    .expect("update_settings (revert) failed");
    assert_eq!(reverted.settings.default_quality, original_quality);
    cleanup.original_quality = None;
    println!(
        "[PASS] update_settings (revert): default_quality → {}",
        original_quality
    );

    println!("\nAll integration tests passed in {:?}", started.elapsed());
}

/// Simple timestamp for unique filenames (no chrono dependency needed).
fn chrono_like_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs()
}
