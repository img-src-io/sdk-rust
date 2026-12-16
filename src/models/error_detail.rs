use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct ErrorDetail {
    /// Error code (e.g., NOT_FOUND, UNAUTHORIZED, VALIDATION_ERROR, RATE_LIMIT_EXCEEDED)
    pub code: String,
    /// Human-readable error message
    pub message: String,
    /// HTTP status code
    pub status: i32,
    /// Request path (optional)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// Unix timestamp when the rate limit window resets (429 `RATE_LIMIT_EXCEEDED` only)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retry_after: Option<i64>,
    /// Per-field validation issues (400 `VALIDATION_ERROR` only)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<serde_json::Value>,
}

impl ErrorDetail {
    pub fn new(code: String, message: String, status: i32) -> ErrorDetail {
        ErrorDetail {
            code,
            message,
            status,
            ..Default::default()
        }
    }
}
