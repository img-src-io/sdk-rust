use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct UploadResponse {
    /// Image ID (first 16 characters of SHA256 hash)
    pub id: String,
    /// Full SHA256 hash of the image content
    pub hash: String,
    /// Primary CDN URL for the image
    pub url: String,
    /// All paths where this image is accessible
    pub paths: Vec<String>,
    /// Whether this is a newly uploaded image (false if duplicate)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_new: Option<bool>,
    /// Image visibility
    pub visibility: models::Visibility,
    /// File size in bytes
    pub size: i64,
    /// Detected image format
    pub format: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dimensions: Option<models::ImageDimensions>,
    pub available_formats: models::AvailableFormats,
    /// Upload timestamp (RFC3339 format)
    pub uploaded_at: String,
    pub _links: models::HateoasLinks,
}

impl UploadResponse {
    pub fn new(
        id: String,
        hash: String,
        url: String,
        paths: Vec<String>,
        visibility: models::Visibility,
        size: i64,
        format: String,
        available_formats: models::AvailableFormats,
        uploaded_at: String,
        _links: models::HateoasLinks,
    ) -> UploadResponse {
        UploadResponse {
            id,
            hash,
            url,
            paths,
            is_new: None,
            visibility,
            size,
            format,
            dimensions: None,
            available_formats,
            uploaded_at,
            _links,
        }
    }
}
