use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct SignedUrlResponse {
    /// Time-limited signed URL
    pub signed_url: String,
    /// Expiration timestamp (Unix epoch)
    pub expires_at: i64,
    /// Seconds until expiration
    pub expires_in_seconds: i32,
}

impl SignedUrlResponse {
    pub fn new(signed_url: String, expires_at: i64, expires_in_seconds: i32) -> SignedUrlResponse {
        SignedUrlResponse {
            signed_url,
            expires_at,
            expires_in_seconds,
        }
    }
}
