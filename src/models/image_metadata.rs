use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct ImageMetadata {
    /// Full SHA256 hash
    pub hash: String,
    /// Original filename as uploaded
    pub original_filename: String,
    /// File size in bytes
    pub size: i64,
    /// Upload timestamp
    pub uploaded_at: String,
    /// MIME type
    pub mime_type: String,
    /// Image width in pixels
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<i32>,
    /// Image height in pixels
    #[serde(skip_serializing_if = "Option::is_none")]
    pub height: Option<i32>,
    /// Dominant color as 6-digit hex (without #)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dominant_color: Option<String>,
}

impl ImageMetadata {
    pub fn new(
        hash: String,
        original_filename: String,
        size: i64,
        uploaded_at: String,
        mime_type: String,
    ) -> ImageMetadata {
        ImageMetadata {
            hash,
            original_filename,
            size,
            uploaded_at,
            mime_type,
            width: None,
            height: None,
            dominant_color: None,
        }
    }
}
