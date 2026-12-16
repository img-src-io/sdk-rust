use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct SettingsResponse {
    pub settings: models::UserSettings,
}

impl SettingsResponse {
    pub fn new(settings: models::UserSettings) -> SettingsResponse {
        SettingsResponse { settings }
    }
}
