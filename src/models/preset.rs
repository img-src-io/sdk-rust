use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct Preset {
    /// Preset ID
    pub id: String,
    /// Preset name
    pub name: String,
    /// Optional description
    pub description: Option<String>,
    /// Transformation parameters
    pub params: std::collections::HashMap<String, serde_json::Value>,
    /// Creation timestamp (Unix epoch)
    pub created_at: i64,
    /// Last update timestamp (Unix epoch)
    pub updated_at: i64,
    /// Number of times this preset has been used
    pub usage_count: i32,
}

impl Preset {
    pub fn new(
        id: String,
        name: String,
        params: std::collections::HashMap<String, serde_json::Value>,
        created_at: i64,
        updated_at: i64,
        usage_count: i32,
    ) -> Preset {
        Preset {
            id,
            name,
            description: None,
            params,
            created_at,
            updated_at,
            usage_count,
        }
    }
}
