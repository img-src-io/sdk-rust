use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct ListPresetsResponse {
    pub presets: Vec<models::Preset>,
    /// Total number of presets
    pub total: i32,
}

impl ListPresetsResponse {
    pub fn new(presets: Vec<models::Preset>, total: i32) -> ListPresetsResponse {
        ListPresetsResponse { presets, total }
    }
}
