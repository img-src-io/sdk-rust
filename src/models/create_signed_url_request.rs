use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct CreateSignedUrlRequest {
    /// Expiration time in seconds (60-604800, default 3600)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_in_seconds: Option<i32>,
}

impl CreateSignedUrlRequest {
    pub fn new() -> CreateSignedUrlRequest {
        CreateSignedUrlRequest::default()
    }
}
