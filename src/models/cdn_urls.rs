use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct CdnUrls {
    /// Original format URL
    pub original: String,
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

impl CdnUrls {
    pub fn new(
        original: String,
        webp: String,
        avif: String,
        jpeg: String,
        png: String,
        jxl: String,
    ) -> CdnUrls {
        CdnUrls {
            original,
            webp,
            avif,
            jpeg,
            png,
            jxl,
        }
    }
}
