use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct DeletePresetResponse {
    /// Operation success flag
    pub success: bool,
    /// Human-readable message
    pub message: String,
}

impl DeletePresetResponse {
    pub fn new(success: bool, message: String) -> DeletePresetResponse {
        DeletePresetResponse { success, message }
    }
}
