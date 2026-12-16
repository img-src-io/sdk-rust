use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct SettingsUpdateResponse {
    pub settings: models::UserSettings,
    /// Human-readable message
    pub message: String,
}

impl SettingsUpdateResponse {
    pub fn new(settings: models::UserSettings, message: String) -> SettingsUpdateResponse {
        SettingsUpdateResponse { settings, message }
    }
}
