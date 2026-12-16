use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct UpdateSettingsRequest {
    /// Preferred delivery formats (ordered)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delivery_formats: Option<Vec<String>>,
    /// Default image quality (1-100)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_quality: Option<i32>,
    /// Default fit mode
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_fit_mode: Option<String>,
    /// Default maximum width. `Some(None)` sends `null`, which clears it.
    #[serde(
        default,
        deserialize_with = "super::deserialize_some",
        skip_serializing_if = "Option::is_none"
    )]
    pub default_max_width: Option<Option<i32>>,
    /// Default maximum height. `Some(None)` sends `null`, which clears it.
    #[serde(
        default,
        deserialize_with = "super::deserialize_some",
        skip_serializing_if = "Option::is_none"
    )]
    pub default_max_height: Option<Option<i32>>,
    /// UI theme
    #[serde(skip_serializing_if = "Option::is_none")]
    pub theme: Option<String>,
    /// UI language
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
}

impl UpdateSettingsRequest {
    pub fn new() -> UpdateSettingsRequest {
        UpdateSettingsRequest::default()
    }
}
