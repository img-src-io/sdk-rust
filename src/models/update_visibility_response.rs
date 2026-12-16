use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct UpdateVisibilityResponse {
    /// Image ID
    pub id: String,
    /// Image visibility
    pub visibility: models::Visibility,
    /// Success message
    pub message: String,
}

impl UpdateVisibilityResponse {
    pub fn new(
        id: String,
        visibility: models::Visibility,
        message: String,
    ) -> UpdateVisibilityResponse {
        UpdateVisibilityResponse {
            id,
            visibility,
            message,
        }
    }
}
