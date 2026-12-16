use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct DeleteResponse {
    /// Operation success flag
    pub success: bool,
    /// Human-readable message
    pub message: String,
    /// List of deleted paths
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deleted_paths: Option<Vec<String>>,
    /// Deletion timestamp
    pub deleted_at: String,
}

impl DeleteResponse {
    pub fn new(success: bool, message: String, deleted_at: String) -> DeleteResponse {
        DeleteResponse {
            success,
            message,
            deleted_paths: None,
            deleted_at,
        }
    }
}
