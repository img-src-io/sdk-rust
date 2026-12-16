use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct PathDeleteResponse {
    /// Operation success flag
    pub success: bool,
    /// Human-readable message
    pub message: String,
    /// Remaining paths for the image
    pub remaining_paths: Vec<String>,
    /// Whether the image itself was deleted (last path removed)
    pub image_deleted: bool,
    /// Deletion timestamp
    pub deleted_at: String,
}

impl PathDeleteResponse {
    pub fn new(
        success: bool,
        message: String,
        remaining_paths: Vec<String>,
        image_deleted: bool,
        deleted_at: String,
    ) -> PathDeleteResponse {
        PathDeleteResponse {
            success,
            message,
            remaining_paths,
            image_deleted,
            deleted_at,
        }
    }
}
