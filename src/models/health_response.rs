use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct HealthResponse {
    /// Service status, `"ok"` when healthy
    pub status: String,
    /// Current server time (RFC 3339)
    pub timestamp: String,
}
