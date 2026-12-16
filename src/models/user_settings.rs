use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct UserSettings {
    /// Clerk user ID
    pub id: String,
    /// Username
    pub username: String,
    /// Email address
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// User's plan
    pub plan: String,
    /// Preferred delivery formats (ordered)
    pub delivery_formats: Vec<String>,
    /// Default image quality (1-100)
    pub default_quality: i32,
    /// Default fit mode
    pub default_fit_mode: String,
    /// Default maximum width
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_max_width: Option<i32>,
    /// Default maximum height
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_max_height: Option<i32>,
    /// UI theme
    pub theme: String,
    /// UI language
    pub language: String,
    /// Account creation timestamp (Unix epoch)
    pub created_at: i64,
    /// Last update timestamp (Unix epoch)
    pub updated_at: i64,
    /// Total number of uploads
    pub total_uploads: i32,
    /// Total storage used in bytes
    pub storage_used_bytes: i64,
}

impl UserSettings {
    pub fn new(
        id: String,
        username: String,
        plan: String,
        delivery_formats: Vec<String>,
        default_quality: i32,
        default_fit_mode: String,
        theme: String,
        language: String,
        created_at: i64,
        updated_at: i64,
        total_uploads: i32,
        storage_used_bytes: i64,
    ) -> UserSettings {
        UserSettings {
            id,
            username,
            email: None,
            plan,
            delivery_formats,
            default_quality,
            default_fit_mode,
            default_max_width: None,
            default_max_height: None,
            theme,
            language,
            created_at,
            updated_at,
            total_uploads,
            storage_used_bytes,
        }
    }
}
