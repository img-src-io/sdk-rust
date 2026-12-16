use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct UpdatePresetRequest {
    /// New preset name (1-50 characters)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// New description (max 200 characters). `Some(None)` sends `null`, which clears it.
    #[serde(
        default,
        deserialize_with = "super::deserialize_some",
        skip_serializing_if = "Option::is_none"
    )]
    pub description: Option<Option<String>>,
    /// New transformation parameters
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<std::collections::HashMap<String, serde_json::Value>>,
}

impl UpdatePresetRequest {
    pub fn new() -> UpdatePresetRequest {
        UpdatePresetRequest::default()
    }
}
