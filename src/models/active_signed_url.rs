use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct ActiveSignedUrl {
    /// Time-limited signed URL
    pub signed_url: String,
    /// Expiration timestamp (Unix epoch)
    pub expires_at: i64,
}

impl ActiveSignedUrl {
    pub fn new(signed_url: String, expires_at: i64) -> ActiveSignedUrl {
        ActiveSignedUrl {
            signed_url,
            expires_at,
        }
    }
}
