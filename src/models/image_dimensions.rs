use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct ImageDimensions {
    /// Image width in pixels
    pub width: i32,
    /// Image height in pixels
    pub height: i32,
}

impl ImageDimensions {
    pub fn new(width: i32, height: i32) -> ImageDimensions {
        ImageDimensions { width, height }
    }
}
