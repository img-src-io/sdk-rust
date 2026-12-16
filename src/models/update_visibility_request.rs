use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct UpdateVisibilityRequest {
    /// Image visibility
    pub visibility: models::Visibility,
}

impl UpdateVisibilityRequest {
    pub fn new(visibility: models::Visibility) -> UpdateVisibilityRequest {
        UpdateVisibilityRequest { visibility }
    }
}
