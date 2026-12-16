use img_src::models::*;
use serde_json::json;
use std::collections::HashMap;

// ============================================================
// Helper: serialize → deserialize round-trip assertion
// ============================================================
fn round_trip<T>(val: &T)
where
    T: serde::Serialize + serde::de::DeserializeOwned + PartialEq + std::fmt::Debug,
{
    let json = serde_json::to_string(val).expect("serialize");
    let back: T = serde_json::from_str(&json).expect("deserialize");
    assert_eq!(*val, back);
}

// ============================================================
// New models (added in spec alignment)
// ============================================================

#[test]
fn active_signed_url_serde_round_trip() {
    let m = ActiveSignedUrl::new(
        "https://cdn.img-src.io/signed/abc?sig=xyz".into(),
        1700000000,
    );
    round_trip(&m);
}

#[test]
fn active_signed_url_deserialize_from_json() {
    let json = json!({
        "signed_url": "https://cdn.img-src.io/signed/abc",
        "expires_at": 1700000000_i64
    });
    let m: ActiveSignedUrl = serde_json::from_value(json).unwrap();
    assert_eq!(m.signed_url, "https://cdn.img-src.io/signed/abc");
    assert_eq!(m.expires_at, 1700000000);
}

#[test]
fn credits_serde_round_trip() {
    let m = Credits::new(5_368_709_120, 100_000, 50_000);
    round_trip(&m);
}

#[test]
fn credits_large_values() {
    let json = json!({
        "storage_bytes": 10_737_418_240_i64,
        "api_requests": 999_999_999_i64,
        "transformations": 500_000_000_i64
    });
    let m: Credits = serde_json::from_value(json).unwrap();
    assert_eq!(m.storage_bytes, 10_737_418_240);
}

#[test]
fn update_visibility_request_serde_round_trip() {
    let m = UpdateVisibilityRequest::new(Visibility::Private);
    round_trip(&m);
    assert_eq!(
        serde_json::to_value(&m).unwrap(),
        json!({"visibility": "private"})
    );
}

#[test]
fn visibility_accepts_only_the_two_wire_values() {
    assert_eq!(Visibility::Public.as_str(), "public");
    assert_eq!(Visibility::Private.as_str(), "private");
    assert_eq!(Visibility::default(), Visibility::Public);
    assert!(serde_json::from_str::<Visibility>("\"Public\"").is_err());
    assert!(serde_json::from_str::<Visibility>("\"hidden\"").is_err());
}

#[test]
fn update_visibility_response_serde_round_trip() {
    let m = UpdateVisibilityResponse::new(
        "abc123".into(),
        Visibility::Public,
        "Visibility updated".into(),
    );
    round_trip(&m);
}

// ============================================================
// Modified models — type changes and new fields
// ============================================================

#[test]
fn upload_response_has_visibility_and_i64_size() {
    let json = json!({
        "id": "abc123",
        "hash": "deadbeef",
        "url": "https://cdn.img-src.io/user/photo.webp",
        "paths": ["user/photo.webp"],
        "is_new": true,
        "visibility": "public",
        "size": 5_368_709_120_i64,
        "format": "webp",
        "available_formats": { "webp": "u.webp", "avif": "u.avif", "jpeg": "u.jpeg", "png": "u.png", "jxl": "u.jxl" },
        "uploaded_at": "2024-01-01T00:00:00Z",
        "_links": { "self": "/api/v1/images/abc123", "delete": "/api/v1/images/abc123" }
    });
    let m: UploadResponse = serde_json::from_value(json).unwrap();
    assert_eq!(m.visibility, Visibility::Public);
    assert_eq!(m.size, 5_368_709_120);
    assert_eq!(m.is_new, Some(true));
}

#[test]
fn upload_response_constructor() {
    let m = UploadResponse::new(
        "id".into(),
        "hash".into(),
        "url".into(),
        vec!["p".into()],
        Visibility::Public,
        1024,
        "webp".into(),
        AvailableFormats::new("w".into(), "a".into(), "j".into(), "p".into(), "x".into()),
        "2024-01-01".into(),
        HateoasLinks::new("/self".into(), "/del".into()),
    );
    assert_eq!(m.visibility, Visibility::Public);
    assert_eq!(m.size, 1024);
    assert!(m.is_new.is_none());
    assert!(m.dimensions.is_none());
    round_trip(&m);
}

#[test]
fn image_list_item_has_visibility_and_active_signed_url() {
    let json = json!({
        "id": "img1",
        "original_filename": "photo.png",
        "sanitized_filename": "photo.png",
        "visibility": "private",
        "size": 2_147_483_648_i64,
        "uploaded_at": "2024-06-01T12:00:00Z",
        "url": "/api/v1/images/img1",
        "cdn_url": "https://cdn.img-src.io/user/photo.png",
        "paths": ["user/photo.png"],
        "active_signed_url": {
            "signed_url": "https://cdn.img-src.io/signed/img1",
            "expires_at": 1700000000
        }
    });
    let m: ImageListItem = serde_json::from_value(json).unwrap();
    assert_eq!(m.visibility, Visibility::Private);
    assert_eq!(m.size, 2_147_483_648);
    let signed = m.active_signed_url.as_ref().unwrap();
    assert_eq!(signed.expires_at, 1700000000);
}

#[test]
fn image_list_item_without_optional_fields() {
    let json = json!({
        "id": "img1",
        "original_filename": "photo.png",
        "visibility": "public",
        "size": 1024,
        "uploaded_at": "2024-01-01",
        "url": "/api",
        "paths": ["p"]
    });
    let m: ImageListItem = serde_json::from_value(json).unwrap();
    assert!(m.sanitized_filename.is_none());
    assert!(m.cdn_url.is_none());
    assert!(m.active_signed_url.is_none());
}

#[test]
fn image_list_item_constructor() {
    let m = ImageListItem::new(
        "id".into(),
        "file.png".into(),
        Visibility::Public,
        2048,
        "2024-01-01".into(),
        "/api".into(),
        vec!["p".into()],
    );
    assert_eq!(m.visibility, Visibility::Public);
    assert!(m.active_signed_url.is_none());
    round_trip(&m);
}

#[test]
fn search_result_has_visibility_and_i64_size() {
    let json = json!({
        "id": "s1",
        "original_filename": "test.jpg",
        "paths": ["u/test.jpg"],
        "visibility": "public",
        "size": 3_000_000_000_i64,
        "uploaded_at": "2024-01-01",
        "url": "/api/v1/images/s1"
    });
    let m: SearchResult = serde_json::from_value(json).unwrap();
    assert_eq!(m.visibility, Visibility::Public);
    assert_eq!(m.size, 3_000_000_000);
}

#[test]
fn search_result_constructor() {
    let m = SearchResult::new(
        "id".into(),
        "f.jpg".into(),
        vec!["p".into()],
        Visibility::Private,
        4096,
        "2024-01-01".into(),
        "/api".into(),
    );
    assert_eq!(m.visibility, Visibility::Private);
    assert_eq!(m.size, 4096);
    round_trip(&m);
}

#[test]
fn metadata_response_has_visibility() {
    let json = json!({
        "id": "m1",
        "visibility": "private",
        "metadata": {
            "hash": "deadbeef",
            "original_filename": "img.png",
            "size": 5_000_000_000_i64,
            "uploaded_at": "2024-01-01",
            "mime_type": "image/png"
        },
        "urls": {
            "original": "o", "webp": "w", "avif": "a", "jpeg": "j", "png": "p", "jxl": "x"
        },
        "_links": { "self": "/s", "delete": "/d" }
    });
    let m: MetadataResponse = serde_json::from_value(json).unwrap();
    assert_eq!(m.visibility, Visibility::Private);
    assert_eq!(m.metadata.size, 5_000_000_000);
}

#[test]
fn metadata_response_constructor() {
    let m = MetadataResponse::new(
        "id".into(),
        Visibility::Public,
        ImageMetadata::new("h".into(), "f".into(), 1024, "t".into(), "image/png".into()),
        CdnUrls::new(
            "o".into(),
            "w".into(),
            "a".into(),
            "j".into(),
            "p".into(),
            "x".into(),
        ),
        HateoasLinks::new("/s".into(), "/d".into()),
    );
    assert_eq!(m.visibility, Visibility::Public);
    round_trip(&m);
}

#[test]
fn user_settings_has_plan_and_i64_timestamps() {
    let json = json!({
        "id": "user_123",
        "username": "john",
        "email": "john@example.com",
        "plan": "pro",
        "delivery_formats": ["webp", "avif"],
        "default_quality": 85,
        "default_fit_mode": "cover",
        "default_max_width": 1920,
        "default_max_height": null,
        "theme": "dark",
        "language": "en",
        "created_at": 1700000000_i64,
        "updated_at": 1700100000_i64,
        "total_uploads": 42,
        "storage_used_bytes": 5_368_709_120_i64
    });
    let m: UserSettings = serde_json::from_value(json).unwrap();
    assert_eq!(m.plan, "pro");
    assert_eq!(m.created_at, 1700000000);
    assert_eq!(m.updated_at, 1700100000);
    assert_eq!(m.storage_used_bytes, 5_368_709_120);
    assert_eq!(m.email, Some("john@example.com".into()));
    assert_eq!(m.default_max_width, Some(1920));
    assert_eq!(m.default_max_height, None);
}

#[test]
fn user_settings_constructor() {
    let m = UserSettings::new(
        "id".into(),
        "user".into(),
        "free".into(),
        vec!["webp".into()],
        80,
        "cover".into(),
        "light".into(),
        "en".into(),
        1700000000,
        1700000000,
        10,
        1024,
    );
    assert_eq!(m.plan, "free");
    assert!(m.email.is_none());
    round_trip(&m);
}

#[test]
fn usage_response_nullable_subscription_ends_at_and_credits() {
    let json = json!({
        "plan": "pro",
        "plan_name": "Pro Plan",
        "plan_status": "active",
        "subscription_ends_at": null,
        "plan_limits": {
            "max_uploads_per_month": 10000,
            "max_storage_bytes": 10_737_418_240_i64,
            "max_bandwidth_per_month": null,
            "max_api_requests_per_month": null,
            "max_transformations_per_month": null
        },
        "total_images": 100,
        "storage_used_bytes": 5_368_709_120_i64,
        "storage_used_mb": 5120.0,
        "storage_used_gb": 5.0,
        "current_period": {
            "period": "2024-01",
            "period_start": 1704067200_i64,
            "period_end": 1706745600_i64,
            "uploads": 15,
            "bandwidth_bytes": 1_073_741_824_i64,
            "api_requests": 500,
            "transformations": 200
        },
        "credits": {
            "storage_bytes": 5_368_709_120_i64,
            "api_requests": 100000,
            "transformations": 50000
        }
    });
    let m: UsageResponse = serde_json::from_value(json).unwrap();
    assert_eq!(m.subscription_ends_at, None);
    assert_eq!(m.storage_used_bytes, 5_368_709_120);
    assert_eq!(m.credits.storage_bytes, 5_368_709_120);
    assert_eq!(m.plan_limits.max_uploads_per_month, Some(10000));
    assert_eq!(m.plan_limits.max_bandwidth_per_month, None);
    assert_eq!(m.current_period.period_start, 1704067200);
    assert_eq!(m.current_period.bandwidth_bytes, 1_073_741_824);
}

#[test]
fn usage_response_with_subscription_ends_at() {
    let json = json!({
        "plan": "pro",
        "plan_name": "Pro Plan",
        "plan_status": "cancelled",
        "subscription_ends_at": 1706745600_i64,
        "plan_limits": {},
        "total_images": 0,
        "storage_used_bytes": 0,
        "storage_used_mb": 0.0,
        "storage_used_gb": 0.0,
        "current_period": {
            "period": "2024-01",
            "period_start": 1704067200_i64,
            "period_end": 1706745600_i64,
            "uploads": 0,
            "bandwidth_bytes": 0,
            "api_requests": 0,
            "transformations": 0
        },
        "credits": {
            "storage_bytes": 0,
            "api_requests": 0,
            "transformations": 0
        }
    });
    let m: UsageResponse = serde_json::from_value(json).unwrap();
    assert_eq!(m.subscription_ends_at, Some(1706745600));
}

#[test]
fn usage_response_constructor() {
    let m = UsageResponse::new(
        "free".into(),
        "Free Plan".into(),
        PlanStatus::Active,
        PlanLimits::new(),
        10,
        2048,
        0.002,
        0.0,
        CurrentPeriod::new("2024-01".into(), 1704067200, 1706745600, 5, 1024, 100, 50),
        Credits::new(1024, 100, 50),
    );
    assert!(m.subscription_ends_at.is_none());
    assert_eq!(m.credits.api_requests, 100);
    round_trip(&m);
}

#[test]
fn plan_status_serde() {
    let active = PlanStatus::Active;
    let json = serde_json::to_string(&active).unwrap();
    assert_eq!(json, "\"active\"");

    // The four values the API writes to plan_status.
    for (wire, status) in [
        ("active", PlanStatus::Active),
        ("cancelled", PlanStatus::Cancelled),
        ("expired", PlanStatus::Expired),
        ("none", PlanStatus::None),
    ] {
        let parsed: PlanStatus = serde_json::from_str(&format!("\"{wire}\"")).unwrap();
        assert_eq!(parsed, status);
    }

    // A value added on the server later must not fail the whole usage response.
    let unknown: PlanStatus = serde_json::from_str("\"past_due\"").unwrap();
    assert_eq!(unknown, PlanStatus::Unknown);
}

#[test]
fn plan_limits_all_nullable() {
    let json = json!({
        "max_uploads_per_month": null,
        "max_storage_bytes": null,
        "max_bandwidth_per_month": null,
        "max_api_requests_per_month": null,
        "max_transformations_per_month": null
    });
    let m: PlanLimits = serde_json::from_value(json).unwrap();
    assert!(m.max_uploads_per_month.is_none());
    assert!(m.max_storage_bytes.is_none());
    assert!(m.max_bandwidth_per_month.is_none());
    assert!(m.max_api_requests_per_month.is_none());
    assert!(m.max_transformations_per_month.is_none());
}

#[test]
fn plan_limits_with_large_values() {
    let json = json!({
        "max_uploads_per_month": 100_000,
        "max_storage_bytes": 10_737_418_240_i64,
        "max_bandwidth_per_month": 5_368_709_120_i64,
        "max_api_requests_per_month": 1_000_000,
        "max_transformations_per_month": 500_000
    });
    let m: PlanLimits = serde_json::from_value(json).unwrap();
    assert_eq!(m.max_storage_bytes, Some(10_737_418_240));
    assert_eq!(m.max_bandwidth_per_month, Some(5_368_709_120));
}

#[test]
fn plan_limits_default_and_constructor() {
    let m = PlanLimits::new();
    assert!(m.max_uploads_per_month.is_none());
    assert!(m.max_storage_bytes.is_none());
    round_trip(&m);
}

#[test]
fn plan_limits_omitted_fields_deserialize_as_none() {
    let json = json!({});
    let m: PlanLimits = serde_json::from_value(json).unwrap();
    assert!(m.max_uploads_per_month.is_none());
}

#[test]
fn plan_limits_none_serialized_as_null() {
    let m = PlanLimits::new();
    let json = serde_json::to_value(&m).unwrap();
    let obj = json.as_object().unwrap();
    assert_eq!(obj.len(), 5, "all 5 fields must be present");
    assert!(obj["max_uploads_per_month"].is_null());
    assert!(obj["max_storage_bytes"].is_null());
    assert!(obj["max_bandwidth_per_month"].is_null());
    assert!(obj["max_api_requests_per_month"].is_null());
    assert!(obj["max_transformations_per_month"].is_null());
}

#[test]
fn current_period_i64_timestamps_and_bandwidth() {
    let m = CurrentPeriod::new(
        "2024-06".into(),
        1717200000,
        1719792000,
        100,
        10_737_418_240,
        5000,
        2000,
    );
    assert_eq!(m.period_start, 1717200000);
    assert_eq!(m.period_end, 1719792000);
    assert_eq!(m.bandwidth_bytes, 10_737_418_240);
    assert_eq!(m.uploads, 100);
    round_trip(&m);
}

#[test]
fn preset_nullable_description_and_i64_timestamps() {
    let json = json!({
        "id": "preset1",
        "name": "thumbnail",
        "description": null,
        "params": { "w": 200, "h": 200, "fit": "cover" },
        "created_at": 1700000000_i64,
        "updated_at": 1700100000_i64,
        "usage_count": 42
    });
    let m: Preset = serde_json::from_value(json).unwrap();
    assert!(m.description.is_none());
    assert_eq!(m.created_at, 1700000000);
    assert_eq!(m.updated_at, 1700100000);
}

#[test]
fn preset_with_description() {
    let json = json!({
        "id": "p1",
        "name": "banner",
        "description": "Banner crop",
        "params": { "w": 1200 },
        "created_at": 1700000000_i64,
        "updated_at": 1700000000_i64,
        "usage_count": 0
    });
    let m: Preset = serde_json::from_value(json).unwrap();
    assert_eq!(m.description, Some("Banner crop".into()));
}

#[test]
fn preset_constructor_no_description() {
    let mut params = HashMap::new();
    params.insert("w".into(), json!(800));
    let m = Preset::new(
        "id".into(),
        "thumb".into(),
        params,
        1700000000,
        1700000000,
        0,
    );
    assert!(m.description.is_none());
    round_trip(&m);
}

#[test]
fn create_signed_url_request_no_transformation_field() {
    let m = CreateSignedUrlRequest::new();
    let json = serde_json::to_value(&m).unwrap();
    let obj = json.as_object().unwrap();
    assert!(
        !obj.contains_key("transformation"),
        "transformation field should not exist"
    );
    assert!(m.expires_in_seconds.is_none());
}

#[test]
fn create_signed_url_request_with_expiry() {
    let json = json!({ "expires_in_seconds": 7200 });
    let m: CreateSignedUrlRequest = serde_json::from_value(json).unwrap();
    assert_eq!(m.expires_in_seconds, Some(7200));
    round_trip(&m);
}

#[test]
fn signed_url_response_i64_expires_at() {
    let json = json!({
        "signed_url": "https://cdn.img-src.io/signed/x",
        "expires_at": 1700000000_i64,
        "expires_in_seconds": 3600
    });
    let m: SignedUrlResponse = serde_json::from_value(json).unwrap();
    assert_eq!(m.expires_at, 1700000000);
    assert_eq!(m.expires_in_seconds, 3600);
}

#[test]
fn signed_url_response_constructor() {
    let m = SignedUrlResponse::new("url".into(), 1700000000, 3600);
    assert_eq!(m.expires_at, 1700000000_i64);
    round_trip(&m);
}

#[test]
fn image_metadata_i64_size() {
    let json = json!({
        "hash": "deadbeef",
        "original_filename": "big.raw",
        "size": 4_294_967_296_i64,
        "uploaded_at": "2024-01-01",
        "mime_type": "image/raw",
        "width": 8000,
        "height": 6000,
        "dominant_color": "ff5500"
    });
    let m: ImageMetadata = serde_json::from_value(json).unwrap();
    assert_eq!(m.size, 4_294_967_296);
    assert_eq!(m.width, Some(8000));
    assert_eq!(m.dominant_color, Some("ff5500".into()));
}

#[test]
fn image_metadata_constructor() {
    let m = ImageMetadata::new(
        "h".into(),
        "f.png".into(),
        2048,
        "t".into(),
        "image/png".into(),
    );
    assert_eq!(m.size, 2048_i64);
    assert!(m.width.is_none());
    assert!(m.height.is_none());
    assert!(m.dominant_color.is_none());
    round_trip(&m);
}

// ============================================================
// Untouched models — verify they still work
// ============================================================

#[test]
fn available_formats_serde() {
    let m = AvailableFormats::new(
        "w.webp".into(),
        "a.avif".into(),
        "j.jpeg".into(),
        "p.png".into(),
        "x.jxl".into(),
    );
    round_trip(&m);
}

#[test]
fn cdn_urls_serde() {
    let m = CdnUrls::new(
        "o".into(),
        "w".into(),
        "a".into(),
        "j".into(),
        "p".into(),
        "x".into(),
    );
    round_trip(&m);
}

#[test]
fn hateoas_links_serde() {
    let m = HateoasLinks::new("/self".into(), "/delete".into());
    round_trip(&m);
    let json = serde_json::to_value(&m).unwrap();
    assert_eq!(json["self"], "/self");
    assert_eq!(json["delete"], "/delete");
}

#[test]
fn image_dimensions_serde() {
    let m = ImageDimensions::new(1920, 1080);
    round_trip(&m);
}

#[test]
fn error_detail_serde() {
    let m = ErrorDetail::new("NOT_FOUND".into(), "Image not found".into(), 404);
    round_trip(&m);
    assert!(m.path.is_none());
}

#[test]
fn error_detail_with_path() {
    let json = json!({
        "code": "UNAUTHORIZED",
        "message": "Invalid token",
        "status": 401,
        "path": "/api/v1/images"
    });
    let m: ErrorDetail = serde_json::from_value(json).unwrap();
    assert_eq!(m.path, Some("/api/v1/images".into()));
}

#[test]
fn error_detail_rate_limit_body() {
    // The rate limiter's 429 body carries retry_after next to the usual fields.
    let json = json!({
        "error": {
            "code": "RATE_LIMIT_EXCEEDED",
            "message": "Too many requests. Please try again later.",
            "status": 429,
            "retry_after": 1704067260
        }
    });
    let m: ErrorResponse = serde_json::from_value(json).unwrap();
    assert_eq!(m.error.status, 429);
    assert_eq!(m.error.retry_after, Some(1704067260));
    assert!(m.error.details.is_none());
}

#[test]
fn error_detail_validation_body() {
    let json = json!({
        "error": {
            "code": "VALIDATION_ERROR",
            "message": "Request validation failed",
            "status": 400,
            "details": [{"path": "limit", "message": "Too big", "code": "too_big"}]
        }
    });
    let m: ErrorResponse = serde_json::from_value(json).unwrap();
    assert_eq!(m.error.details.unwrap()[0]["path"], "limit");
}

#[test]
fn duplicate_image_response_from_server_body() {
    let json = json!({
        "error": {
            "code": "DUPLICATE_IMAGE",
            "message": "Image with same content already exists",
            "status": 409
        },
        "existing_image": {
            "id": "a1b2c3d4e5f6a7b8",
            "hash": "a1b2c3d4e5f6a7b8c9d0a1b2c3d4e5f6a7b8c9d0a1b2c3d4e5f6a7b8c9d0a1b2",
            "url": "/john/blog/2024/cat.png",
            "paths": ["blog/2024/cat.png"],
            "is_new": false,
            "size": 2048,
            "format": "png",
            "available_formats": {
                "webp": "https://img-src.io/i/john/blog/2024/cat.webp",
                "avif": "https://img-src.io/i/john/blog/2024/cat.avif",
                "jpeg": "https://img-src.io/i/john/blog/2024/cat.jpeg",
                "png": "https://img-src.io/i/john/blog/2024/cat.png",
                "jxl": "https://img-src.io/i/john/blog/2024/cat.jxl"
            },
            "uploaded_at": "2026-12-01T00:00:00.000Z",
            "visibility": "public",
            "_links": {
                "self": "/api/v1/images/a1b2c3d4e5f6a7b8",
                "delete": "/api/v1/images/a1b2c3d4e5f6a7b8"
            }
        }
    });
    let m: DuplicateImageResponse = serde_json::from_value(json).unwrap();
    assert_eq!(m.error.code, "DUPLICATE_IMAGE");
    let existing = m.existing_image.unwrap();
    assert_eq!(existing.id, "a1b2c3d4e5f6a7b8");
    assert_eq!(existing.is_new, Some(false));

    // PATH_CONFLICT may come without existing_image.
    let json = json!({"error": {"code": "PATH_CONFLICT", "message": "taken", "status": 409}});
    let m: DuplicateImageResponse = serde_json::from_value(json).unwrap();
    assert!(m.existing_image.is_none());
}

#[test]
fn health_response_serde() {
    let m: HealthResponse =
        serde_json::from_value(json!({"status": "ok", "timestamp": "2026-12-16T00:00:00Z"}))
            .unwrap();
    assert_eq!(m.status, "ok");
    round_trip(&m);
}

#[test]
fn error_response_serde() {
    let m = ErrorResponse::new(ErrorDetail::new("ERR".into(), "msg".into(), 500));
    round_trip(&m);
}

#[test]
fn folder_item_serde() {
    let m = FolderItem::new("photos".into(), 42);
    round_trip(&m);
}

#[test]
fn delete_response_serde() {
    let m = DeleteResponse::new(true, "Deleted".into(), "2024-01-01T00:00:00Z".into());
    round_trip(&m);
    assert!(m.deleted_paths.is_none());
}

#[test]
fn delete_response_with_paths() {
    let json = json!({
        "success": true,
        "message": "Deleted",
        "deleted_paths": ["user/a.png", "user/b.png"],
        "deleted_at": "2024-01-01"
    });
    let m: DeleteResponse = serde_json::from_value(json).unwrap();
    assert_eq!(m.deleted_paths.as_ref().unwrap().len(), 2);
}

#[test]
fn path_delete_response_serde() {
    let m = PathDeleteResponse::new(
        true,
        "Path removed".into(),
        vec!["user/other.png".into()],
        false,
        "2024-01-01".into(),
    );
    round_trip(&m);
    assert!(!m.image_deleted);
}

#[test]
fn delete_preset_response_serde() {
    let m = DeletePresetResponse::new(true, "Preset deleted".into());
    round_trip(&m);
}

#[test]
fn create_preset_request_serde() {
    let mut params = HashMap::new();
    params.insert("w".into(), json!(800));
    params.insert("q".into(), json!(85));
    let m = CreatePresetRequest::new("thumb".into(), params);
    assert!(m.description.is_none());
    round_trip(&m);
}

#[test]
fn update_preset_request_serde() {
    let m = UpdatePresetRequest::new();
    assert!(m.name.is_none());
    assert!(m.description.is_none());
    assert!(m.params.is_none());
    round_trip(&m);
}

#[test]
fn update_preset_request_description_none_null_or_value() {
    // None leaves the description alone: the field is omitted.
    let keep = UpdatePresetRequest::new();
    assert_eq!(serde_json::to_value(&keep).unwrap(), json!({}));

    // Some(None) clears it: the API takes null.
    let clear = UpdatePresetRequest {
        description: Some(None),
        ..UpdatePresetRequest::new()
    };
    assert_eq!(
        serde_json::to_value(&clear).unwrap(),
        json!({"description": null})
    );
    round_trip(&clear);

    let set = UpdatePresetRequest {
        description: Some(Some("Small square".into())),
        ..UpdatePresetRequest::new()
    };
    assert_eq!(
        serde_json::to_value(&set).unwrap(),
        json!({"description": "Small square"})
    );
    round_trip(&set);
}

#[test]
fn update_settings_request_serde() {
    let m = UpdateSettingsRequest::new();
    assert!(m.delivery_formats.is_none());
    assert!(m.default_quality.is_none());
    round_trip(&m);
    assert_eq!(serde_json::to_value(&m).unwrap(), json!({}));
}

#[test]
fn update_settings_request_clears_max_dimensions_with_null() {
    let m = UpdateSettingsRequest {
        default_max_width: Some(None),
        default_max_height: Some(Some(1080)),
        ..UpdateSettingsRequest::new()
    };
    assert_eq!(
        serde_json::to_value(&m).unwrap(),
        json!({"default_max_width": null, "default_max_height": 1080})
    );
    round_trip(&m);
}

#[test]
fn update_settings_request_with_values() {
    let json = json!({
        "delivery_formats": ["webp", "avif"],
        "default_quality": 90,
        "theme": "dark"
    });
    let m: UpdateSettingsRequest = serde_json::from_value(json).unwrap();
    assert_eq!(m.delivery_formats.as_ref().unwrap().len(), 2);
    assert_eq!(m.default_quality, Some(90));
    assert_eq!(m.theme, Some("dark".into()));
}

#[test]
fn settings_response_serde() {
    let settings = UserSettings::new(
        "id".into(),
        "user".into(),
        "free".into(),
        vec!["webp".into()],
        80,
        "cover".into(),
        "light".into(),
        "en".into(),
        1700000000,
        1700000000,
        0,
        0,
    );
    let m = SettingsResponse::new(settings);
    round_trip(&m);
}

#[test]
fn settings_update_response_serde() {
    let settings = UserSettings::new(
        "id".into(),
        "user".into(),
        "pro".into(),
        vec!["webp".into()],
        85,
        "contain".into(),
        "dark".into(),
        "ko".into(),
        1700000000,
        1700100000,
        5,
        1024,
    );
    let m = SettingsUpdateResponse::new(settings, "Settings updated".into());
    round_trip(&m);
}

#[test]
fn list_presets_response_serde() {
    let m = ListPresetsResponse::new(vec![], 0);
    round_trip(&m);
}

#[test]
fn search_response_serde() {
    let m = SearchResponse::new(vec![], 0, "test".into());
    round_trip(&m);
}

#[test]
fn image_list_response_serde() {
    let m = ImageListResponse::new(vec![], vec![], 0, 20, 0, false);
    assert!(m.path_filter.is_none());
    round_trip(&m);
}

#[test]
fn image_list_response_with_path_filter() {
    let json = json!({
        "images": [],
        "folders": [],
        "total": 0,
        "limit": 20,
        "offset": 0,
        "has_more": false,
        "path_filter": "photos/2024"
    });
    let m: ImageListResponse = serde_json::from_value(json).unwrap();
    assert_eq!(m.path_filter, Some("photos/2024".into()));
}

// ============================================================
// Default trait
// ============================================================

// ============================================================
// Clone trait
// ============================================================

// ============================================================
// Edge cases: empty/minimal JSON payloads
// ============================================================

#[test]
fn upload_response_minimal_required_fields() {
    let json = json!({
        "id": "",
        "hash": "",
        "url": "",
        "paths": [],
        "visibility": "public",
        "size": 0,
        "format": "",
        "available_formats": { "webp": "", "avif": "", "jpeg": "", "png": "", "jxl": "" },
        "uploaded_at": "",
        "_links": { "self": "", "delete": "" }
    });
    let m: UploadResponse = serde_json::from_value(json).unwrap();
    assert_eq!(m.size, 0);
    assert!(m.is_new.is_none());
}

// ============================================================
// Serialization: verify skip_serializing_if for Option fields
// ============================================================

#[test]
fn optional_fields_omitted_when_none() {
    let m = ImageListItem::new(
        "id".into(),
        "f".into(),
        Visibility::Public,
        0,
        "t".into(),
        "u".into(),
        vec![],
    );
    let json = serde_json::to_value(&m).unwrap();
    let obj = json.as_object().unwrap();
    assert!(!obj.contains_key("sanitized_filename"));
    assert!(!obj.contains_key("cdn_url"));
    assert!(!obj.contains_key("active_signed_url"));
}

#[test]
fn preset_description_serialized_as_null_when_none() {
    let m = Preset::new("id".into(), "name".into(), HashMap::new(), 0, 0, 0);
    let json = serde_json::to_value(&m).unwrap();
    let obj = json.as_object().unwrap();
    assert!(
        obj.contains_key("description"),
        "description must be present"
    );
    assert!(obj["description"].is_null());
}

#[test]
fn error_detail_path_omitted_when_none() {
    let m = ErrorDetail::new("ERR".into(), "msg".into(), 500);
    let json = serde_json::to_value(&m).unwrap();
    assert!(!json.as_object().unwrap().contains_key("path"));
}

// ============================================================
// Required-nullable serialization tests
// ============================================================

#[test]
fn usage_response_subscription_ends_at_serialized_as_null() {
    let m = UsageResponse::new(
        "free".into(),
        "Free Plan".into(),
        PlanStatus::Active,
        PlanLimits::new(),
        0,
        0,
        0.0,
        0.0,
        CurrentPeriod::new("2024-01".into(), 1704067200, 1706745600, 0, 0, 0, 0),
        Credits::new(0, 0, 0),
    );
    let json = serde_json::to_value(&m).unwrap();
    let obj = json.as_object().unwrap();
    assert!(
        obj.contains_key("subscription_ends_at"),
        "subscription_ends_at must be present"
    );
    assert!(obj["subscription_ends_at"].is_null());
}

#[test]
fn plan_limits_mixed_null_and_values() {
    let m = PlanLimits {
        max_uploads_per_month: Some(1000),
        max_storage_bytes: None,
        max_bandwidth_per_month: Some(5_368_709_120),
        max_api_requests_per_month: None,
        max_transformations_per_month: Some(50_000),
    };
    let json = serde_json::to_value(&m).unwrap();
    let obj = json.as_object().unwrap();
    assert_eq!(obj.len(), 5);
    assert_eq!(obj["max_uploads_per_month"], 1000);
    assert!(obj["max_storage_bytes"].is_null());
    assert_eq!(obj["max_bandwidth_per_month"], 5_368_709_120_i64);
    assert!(obj["max_api_requests_per_month"].is_null());
    assert_eq!(obj["max_transformations_per_month"], 50_000);
    round_trip(&m);
}

// ============================================================
// Realistic API response deserialization tests
// ============================================================

#[test]
fn realistic_upload_response_full() {
    let json = json!({
        "id": "img_abc123def456",
        "hash": "a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4e5f6a1b2",
        "url": "https://cdn.img-src.io/johndoe/photos/vacation/beach.webp",
        "paths": ["johndoe/photos/vacation/beach.webp", "johndoe/photos/favorites/beach.webp"],
        "is_new": false,
        "visibility": "public",
        "size": 2_457_600_i64,
        "format": "webp",
        "dimensions": { "width": 3840, "height": 2160 },
        "available_formats": {
            "webp": "johndoe/photos/vacation/beach.webp",
            "avif": "johndoe/photos/vacation/beach.avif",
            "jpeg": "johndoe/photos/vacation/beach.jpeg",
            "png": "johndoe/photos/vacation/beach.png",
            "jxl": "johndoe/photos/vacation/beach.jxl"
        },
        "uploaded_at": "2024-07-15T14:30:00Z",
        "_links": {
            "self": "/api/v1/images/img_abc123def456",
            "delete": "/api/v1/images/img_abc123def456"
        }
    });
    let m: UploadResponse = serde_json::from_value(json).unwrap();
    assert_eq!(m.id, "img_abc123def456");
    assert_eq!(m.paths.len(), 2);
    assert_eq!(m.is_new, Some(false));
    assert_eq!(m.visibility, Visibility::Public);
    assert_eq!(m.size, 2_457_600);
    let dims = m.dimensions.as_ref().unwrap();
    assert_eq!(dims.width, 3840);
    assert_eq!(dims.height, 2160);
    round_trip(&m);
}

#[test]
fn realistic_usage_response_free_plan() {
    let json = json!({
        "plan": "free",
        "plan_name": "Free",
        "plan_status": "active",
        "subscription_ends_at": null,
        "plan_limits": {
            "max_uploads_per_month": 100,
            "max_storage_bytes": 1_073_741_824_i64,
            "max_bandwidth_per_month": 5_368_709_120_i64,
            "max_api_requests_per_month": 10_000,
            "max_transformations_per_month": 5_000
        },
        "total_images": 47,
        "storage_used_bytes": 524_288_000_i64,
        "storage_used_mb": 500.0,
        "storage_used_gb": 0.49,
        "current_period": {
            "period": "2024-07",
            "period_start": 1719792000,
            "period_end": 1722470400,
            "uploads": 23,
            "bandwidth_bytes": 2_147_483_648_i64,
            "api_requests": 4500,
            "transformations": 2100
        },
        "credits": {
            "storage_bytes": 0,
            "api_requests": 0,
            "transformations": 0
        }
    });
    let m: UsageResponse = serde_json::from_value(json).unwrap();
    assert_eq!(m.plan, "free");
    assert_eq!(m.plan_status, PlanStatus::Active);
    assert!(m.subscription_ends_at.is_none());
    assert_eq!(m.plan_limits.max_uploads_per_month, Some(100));
    assert_eq!(m.plan_limits.max_storage_bytes, Some(1_073_741_824));
    assert_eq!(m.total_images, 47);
    assert_eq!(m.current_period.uploads, 23);
    round_trip(&m);
}

#[test]
fn realistic_usage_response_pro_cancelling() {
    let json = json!({
        "plan": "pro",
        "plan_name": "Pro",
        "plan_status": "cancelled",
        "subscription_ends_at": 1722470400_i64,
        "plan_limits": {
            "max_uploads_per_month": null,
            "max_storage_bytes": null,
            "max_bandwidth_per_month": null,
            "max_api_requests_per_month": null,
            "max_transformations_per_month": null
        },
        "total_images": 1250,
        "storage_used_bytes": 10_737_418_240_i64,
        "storage_used_mb": 10240.0,
        "storage_used_gb": 10.0,
        "current_period": {
            "period": "2024-07",
            "period_start": 1719792000,
            "period_end": 1722470400,
            "uploads": 89,
            "bandwidth_bytes": 53_687_091_200_i64,
            "api_requests": 45000,
            "transformations": 22000
        },
        "credits": {
            "storage_bytes": 5_368_709_120_i64,
            "api_requests": 100_000,
            "transformations": 50_000
        }
    });
    let m: UsageResponse = serde_json::from_value(json).unwrap();
    assert_eq!(m.plan_status, PlanStatus::Cancelled);
    assert_eq!(m.subscription_ends_at, Some(1722470400));
    assert!(m.plan_limits.max_uploads_per_month.is_none());
    assert_eq!(m.credits.storage_bytes, 5_368_709_120);
    round_trip(&m);
}

#[test]
fn realistic_image_list_response_with_signed_urls() {
    let json = json!({
        "images": [
            {
                "id": "img_pub1",
                "original_filename": "logo.png",
                "sanitized_filename": "logo.png",
                "visibility": "public",
                "size": 45_000,
                "uploaded_at": "2024-06-01T10:00:00Z",
                "url": "/api/v1/images/img_pub1",
                "cdn_url": "https://cdn.img-src.io/user/logo.png",
                "paths": ["user/logo.png"]
            },
            {
                "id": "img_priv1",
                "original_filename": "secret-doc.png",
                "sanitized_filename": "secret-doc.png",
                "visibility": "private",
                "size": 1_200_000,
                "uploaded_at": "2024-06-15T14:30:00Z",
                "url": "/api/v1/images/img_priv1",
                "cdn_url": "https://cdn.img-src.io/user/secret-doc.png",
                "paths": ["user/secret-doc.png"],
                "active_signed_url": {
                    "signed_url": "https://cdn.img-src.io/signed/img_priv1?sig=abc123&exp=1700100000",
                    "expires_at": 1700100000
                }
            }
        ],
        "folders": [
            { "name": "photos", "image_count": 25 },
            { "name": "documents", "image_count": 10 }
        ],
        "total": 35,
        "limit": 20,
        "offset": 0,
        "has_more": true,
        "path_filter": "user"
    });
    let m: ImageListResponse = serde_json::from_value(json).unwrap();
    assert_eq!(m.images.len(), 2);
    assert_eq!(m.images[0].visibility, Visibility::Public);
    assert!(m.images[0].active_signed_url.is_none());
    assert_eq!(m.images[1].visibility, Visibility::Private);
    let signed = m.images[1].active_signed_url.as_ref().unwrap();
    assert_eq!(signed.expires_at, 1700100000);
    assert_eq!(m.folders.len(), 2);
    assert_eq!(m.total, 35);
    assert!(m.has_more);
    assert_eq!(m.path_filter, Some("user".into()));
    round_trip(&m);
}

#[test]
fn realistic_preset_with_complex_params() {
    let json = json!({
        "id": "preset_thumb_hd",
        "name": "thumbnail-hd",
        "description": "High-definition thumbnail with cover crop and quality 90",
        "params": {
            "w": 400,
            "h": 300,
            "fit": "cover",
            "q": 90,
            "format": "webp"
        },
        "created_at": 1704067200_i64,
        "updated_at": 1719792000_i64,
        "usage_count": 15782
    });
    let m: Preset = serde_json::from_value(json).unwrap();
    assert_eq!(m.name, "thumbnail-hd");
    assert_eq!(
        m.description,
        Some("High-definition thumbnail with cover crop and quality 90".into())
    );
    assert_eq!(m.params.len(), 5);
    assert_eq!(m.params["w"], 400);
    assert_eq!(m.params["fit"], "cover");
    assert_eq!(m.usage_count, 15782);
    round_trip(&m);
}

#[test]
fn realistic_metadata_response() {
    let json = json!({
        "id": "img_meta123",
        "visibility": "public",
        "metadata": {
            "hash": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
            "original_filename": "sunset-beach-4k.heic",
            "size": 8_500_000_i64,
            "uploaded_at": "2024-03-15T09:45:00Z",
            "mime_type": "image/heic",
            "width": 4032,
            "height": 3024,
            "dominant_color": "ff7733"
        },
        "urls": {
            "original": "https://cdn.img-src.io/user/sunset-beach-4k.heic",
            "webp": "https://cdn.img-src.io/user/sunset-beach-4k.webp",
            "avif": "https://cdn.img-src.io/user/sunset-beach-4k.avif",
            "jpeg": "https://cdn.img-src.io/user/sunset-beach-4k.jpeg",
            "png": "https://cdn.img-src.io/user/sunset-beach-4k.png",
            "jxl": "https://cdn.img-src.io/user/sunset-beach-4k.jxl"
        },
        "_links": {
            "self": "/api/v1/images/img_meta123",
            "delete": "/api/v1/images/img_meta123"
        }
    });
    let m: MetadataResponse = serde_json::from_value(json).unwrap();
    assert_eq!(m.id, "img_meta123");
    assert_eq!(m.visibility, Visibility::Public);
    assert_eq!(m.metadata.width, Some(4032));
    assert_eq!(m.metadata.height, Some(3024));
    assert_eq!(m.metadata.dominant_color, Some("ff7733".into()));
    assert_eq!(m.metadata.mime_type, "image/heic");
    assert_eq!(m.metadata.size, 8_500_000);
    round_trip(&m);
}

#[test]
fn realistic_settings_response() {
    let json = json!({
        "settings": {
            "id": "user_abc123",
            "username": "johndoe",
            "email": "john@example.com",
            "plan": "pro",
            "delivery_formats": ["webp", "avif", "jpeg"],
            "default_quality": 85,
            "default_fit_mode": "cover",
            "default_max_width": 3840,
            "default_max_height": 2160,
            "theme": "dark",
            "language": "en",
            "created_at": 1672531200_i64,
            "updated_at": 1719792000_i64,
            "total_uploads": 1250,
            "storage_used_bytes": 10_737_418_240_i64
        }
    });
    let m: SettingsResponse = serde_json::from_value(json).unwrap();
    assert_eq!(m.settings.username, "johndoe");
    assert_eq!(m.settings.plan, "pro");
    assert_eq!(m.settings.email, Some("john@example.com".into()));
    assert_eq!(m.settings.delivery_formats.len(), 3);
    assert_eq!(m.settings.default_quality, 85);
    assert_eq!(m.settings.default_max_width, Some(3840));
    assert_eq!(m.settings.default_max_height, Some(2160));
    assert_eq!(m.settings.storage_used_bytes, 10_737_418_240);
    round_trip(&m);
}

// ============================================================
// Boundary value tests
// ============================================================

#[test]
fn user_settings_quality_boundary_values() {
    let min_json = json!({
        "id": "u1", "username": "u", "plan": "free",
        "delivery_formats": ["webp"], "default_quality": 1,
        "default_fit_mode": "cover", "theme": "light", "language": "en",
        "created_at": 0, "updated_at": 0, "total_uploads": 0, "storage_used_bytes": 0
    });
    let m: UserSettings = serde_json::from_value(min_json).unwrap();
    assert_eq!(m.default_quality, 1);

    let max_json = json!({
        "id": "u2", "username": "u", "plan": "free",
        "delivery_formats": ["webp"], "default_quality": 100,
        "default_fit_mode": "cover", "theme": "light", "language": "en",
        "created_at": 0, "updated_at": 0, "total_uploads": 0, "storage_used_bytes": 0
    });
    let m: UserSettings = serde_json::from_value(max_json).unwrap();
    assert_eq!(m.default_quality, 100);
}

#[test]
fn create_signed_url_expires_in_boundary_values() {
    // Minimum: 60 seconds
    let min_json = json!({ "expires_in_seconds": 60 });
    let m: CreateSignedUrlRequest = serde_json::from_value(min_json).unwrap();
    assert_eq!(m.expires_in_seconds, Some(60));

    // Maximum: 604800 seconds (7 days)
    let max_json = json!({ "expires_in_seconds": 604800 });
    let m: CreateSignedUrlRequest = serde_json::from_value(max_json).unwrap();
    assert_eq!(m.expires_in_seconds, Some(604800));
}

#[test]
fn plan_limits_large_boundary_values() {
    let m = PlanLimits {
        max_uploads_per_month: Some(i64::MAX),
        max_storage_bytes: Some(i64::MAX),
        max_bandwidth_per_month: Some(i64::MAX),
        max_api_requests_per_month: Some(i64::MAX),
        max_transformations_per_month: Some(i64::MAX),
    };
    round_trip(&m);
    assert_eq!(m.max_uploads_per_month, Some(i64::MAX));
}

// ============================================================
// Missing required non-optional field error tests
// ============================================================

#[test]
fn upload_response_missing_visibility_fails() {
    let json = json!({
        "id": "abc",
        "hash": "h",
        "url": "u",
        "paths": [],
        "size": 0,
        "format": "webp",
        "available_formats": { "webp": "w", "avif": "a", "jpeg": "j", "png": "p", "jxl": "x" },
        "uploaded_at": "t",
        "_links": { "self": "/s", "delete": "/d" }
    });
    let result = serde_json::from_value::<UploadResponse>(json);
    assert!(result.is_err(), "missing 'visibility' should fail");
}

#[test]
fn metadata_response_missing_id_fails() {
    let json = json!({
        "visibility": "public",
        "metadata": {
            "hash": "h", "original_filename": "f", "size": 0,
            "uploaded_at": "t", "mime_type": "image/png"
        },
        "urls": { "original": "o", "webp": "w", "avif": "a", "jpeg": "j", "png": "p", "jxl": "x" },
        "_links": { "self": "/s", "delete": "/d" }
    });
    let result = serde_json::from_value::<MetadataResponse>(json);
    assert!(result.is_err(), "missing 'id' should fail");
}

#[test]
fn search_response_missing_query_fails() {
    let json = json!({
        "results": [],
        "total": 0
    });
    let result = serde_json::from_value::<SearchResponse>(json);
    assert!(result.is_err(), "missing 'query' should fail");
}
