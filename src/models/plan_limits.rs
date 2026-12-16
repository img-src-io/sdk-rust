use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct PlanLimits {
    /// Maximum uploads per month (null = unlimited)
    pub max_uploads_per_month: Option<i64>,
    /// Maximum storage in bytes (null = unlimited)
    pub max_storage_bytes: Option<i64>,
    /// Maximum bandwidth per month in bytes (null = unlimited)
    pub max_bandwidth_per_month: Option<i64>,
    /// Maximum API requests per month (null = unlimited)
    pub max_api_requests_per_month: Option<i64>,
    /// Maximum image transformations per month (null = unlimited)
    pub max_transformations_per_month: Option<i64>,
}

impl PlanLimits {
    pub fn new() -> PlanLimits {
        PlanLimits::default()
    }
}
