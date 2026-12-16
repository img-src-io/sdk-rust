pub mod active_signed_url;
pub use self::active_signed_url::ActiveSignedUrl;
pub mod available_formats;
pub use self::available_formats::AvailableFormats;
pub mod cdn_urls;
pub use self::cdn_urls::CdnUrls;
pub mod create_preset_request;
pub use self::create_preset_request::CreatePresetRequest;
pub mod create_signed_url_request;
pub use self::create_signed_url_request::CreateSignedUrlRequest;
pub mod credits;
pub use self::credits::Credits;
pub mod current_period;
pub use self::current_period::CurrentPeriod;
pub mod delete_preset_response;
pub use self::delete_preset_response::DeletePresetResponse;
pub mod delete_response;
pub use self::delete_response::DeleteResponse;
pub mod duplicate_image_response;
pub use self::duplicate_image_response::DuplicateImageResponse;
pub mod error_detail;
pub use self::error_detail::ErrorDetail;
pub mod error_response;
pub use self::error_response::ErrorResponse;
pub mod folder_item;
pub use self::folder_item::FolderItem;
pub mod hateoas_links;
pub use self::hateoas_links::HateoasLinks;
pub mod health_response;
pub use self::health_response::HealthResponse;
pub mod image_dimensions;
pub use self::image_dimensions::ImageDimensions;
pub mod image_list_item;
pub use self::image_list_item::ImageListItem;
pub mod image_list_response;
pub use self::image_list_response::ImageListResponse;
pub mod image_metadata;
pub use self::image_metadata::ImageMetadata;
pub mod list_presets_response;
pub use self::list_presets_response::ListPresetsResponse;
pub mod metadata_response;
pub use self::metadata_response::MetadataResponse;
pub mod path_delete_response;
pub use self::path_delete_response::PathDeleteResponse;
pub mod plan_limits;
pub use self::plan_limits::PlanLimits;
pub mod preset;
pub use self::preset::Preset;
pub mod search_response;
pub use self::search_response::SearchResponse;
pub mod search_result;
pub use self::search_result::SearchResult;
pub mod settings_response;
pub use self::settings_response::SettingsResponse;
pub mod settings_update_response;
pub use self::settings_update_response::SettingsUpdateResponse;
pub mod signed_url_response;
pub use self::signed_url_response::SignedUrlResponse;
pub mod update_preset_request;
pub use self::update_preset_request::UpdatePresetRequest;
pub mod update_settings_request;
pub use self::update_settings_request::UpdateSettingsRequest;
pub mod update_visibility_request;
pub use self::update_visibility_request::UpdateVisibilityRequest;
pub mod update_visibility_response;
pub use self::update_visibility_response::UpdateVisibilityResponse;
pub mod upload_response;
pub use self::upload_response::UploadResponse;
pub mod usage_response;
pub use self::usage_response::{PlanStatus, UsageResponse};
pub mod user_settings;
pub use self::user_settings::UserSettings;
pub mod visibility;
pub use self::visibility::Visibility;

/// Deserializes a present field, `null` included, as `Some`, so that
/// `Option<Option<T>>` tells a missing field (`None`) from `null` (`Some(None)`).
fn deserialize_some<'de, T, D>(deserializer: D) -> Result<Option<T>, D::Error>
where
    T: serde::Deserialize<'de>,
    D: serde::Deserializer<'de>,
{
    T::deserialize(deserializer).map(Some)
}
