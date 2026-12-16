use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct ImageListItem {
    /// Image ID
    pub id: String,
    /// Original filename as uploaded
    pub original_filename: String,
    /// Sanitized filename (URL-safe)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sanitized_filename: Option<String>,
    /// Image visibility
    pub visibility: models::Visibility,
    /// File size in bytes
    pub size: i64,
    /// Upload timestamp
    pub uploaded_at: String,
    /// API endpoint URL
    pub url: String,
    /// CDN URL for direct access
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cdn_url: Option<String>,
    /// All paths for this image
    pub paths: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_signed_url: Option<models::ActiveSignedUrl>,
}

impl ImageListItem {
    pub fn new(
        id: String,
        original_filename: String,
        visibility: models::Visibility,
        size: i64,
        uploaded_at: String,
        url: String,
        paths: Vec<String>,
    ) -> ImageListItem {
        ImageListItem {
            id,
            original_filename,
            sanitized_filename: None,
            visibility,
            size,
            uploaded_at,
            url,
            cdn_url: None,
            paths,
            active_signed_url: None,
        }
    }
}
