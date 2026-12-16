use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct CreatePresetRequest {
    /// Preset name (1-50 characters)
    pub name: String,
    /// Optional description (max 200 characters)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Transformation parameters
    pub params: std::collections::HashMap<String, serde_json::Value>,
}

impl CreatePresetRequest {
    pub fn new(
        name: String,
        params: std::collections::HashMap<String, serde_json::Value>,
    ) -> CreatePresetRequest {
        CreatePresetRequest {
            name,
            description: None,
            params,
        }
    }
}
