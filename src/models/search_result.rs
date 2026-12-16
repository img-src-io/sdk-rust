use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct SearchResult {
    /// Image ID
    pub id: String,
    /// Original filename
    pub original_filename: String,
    /// Sanitized filename
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sanitized_filename: Option<String>,
    /// All paths for this image
    pub paths: Vec<String>,
    /// Image visibility
    pub visibility: models::Visibility,
    /// File size in bytes
    pub size: i64,
    /// Upload timestamp
    pub uploaded_at: String,
    /// API endpoint URL
    pub url: String,
    /// CDN URL
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cdn_url: Option<String>,
}

impl SearchResult {
    pub fn new(
        id: String,
        original_filename: String,
        paths: Vec<String>,
        visibility: models::Visibility,
        size: i64,
        uploaded_at: String,
        url: String,
    ) -> SearchResult {
        SearchResult {
            id,
            original_filename,
            sanitized_filename: None,
            paths,
            visibility,
            size,
            uploaded_at,
            url,
            cdn_url: None,
        }
    }
}
