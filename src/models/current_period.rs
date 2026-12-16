use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct CurrentPeriod {
    /// Period identifier (YYYY-MM format)
    pub period: String,
    /// Unix timestamp of period start
    pub period_start: i64,
    /// Unix timestamp of period end
    pub period_end: i64,
    /// Uploads this period
    pub uploads: i32,
    /// Bandwidth used this period in bytes
    pub bandwidth_bytes: i64,
    /// API requests this period
    pub api_requests: i32,
    /// Image transformations this period
    pub transformations: i32,
}

impl CurrentPeriod {
    pub fn new(
        period: String,
        period_start: i64,
        period_end: i64,
        uploads: i32,
        bandwidth_bytes: i64,
        api_requests: i32,
        transformations: i32,
    ) -> CurrentPeriod {
        CurrentPeriod {
            period,
            period_start,
            period_end,
            uploads,
            bandwidth_bytes,
            api_requests,
            transformations,
        }
    }
}
