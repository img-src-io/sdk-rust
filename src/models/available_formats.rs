use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct AvailableFormats {
    /// WebP format URL
    pub webp: String,
    /// AVIF format URL
    pub avif: String,
    /// JPEG format URL
    pub jpeg: String,
    /// PNG format URL
    pub png: String,
    /// JXL format URL
    pub jxl: String,
}

impl AvailableFormats {
    pub fn new(
        webp: String,
        avif: String,
        jpeg: String,
        png: String,
        jxl: String,
    ) -> AvailableFormats {
        AvailableFormats {
            webp,
            avif,
            jpeg,
            png,
            jxl,
        }
    }
}
