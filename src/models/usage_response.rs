use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct UsageResponse {
    /// User's plan ID
    pub plan: String,
    /// Human-readable plan name
    pub plan_name: String,
    /// Current plan status
    pub plan_status: PlanStatus,
    /// Unix timestamp when the subscription ends (for cancelled plans)
    pub subscription_ends_at: Option<i64>,
    pub plan_limits: models::PlanLimits,
    /// Number of images currently stored
    pub total_images: i32,
    /// Total storage used in bytes
    pub storage_used_bytes: i64,
    /// Total storage used in MB
    pub storage_used_mb: f64,
    /// Total storage used in GB
    pub storage_used_gb: f64,
    pub current_period: models::CurrentPeriod,
    pub credits: models::Credits,
}

impl UsageResponse {
    pub fn new(
        plan: String,
        plan_name: String,
        plan_status: PlanStatus,
        plan_limits: models::PlanLimits,
        total_images: i32,
        storage_used_bytes: i64,
        storage_used_mb: f64,
        storage_used_gb: f64,
        current_period: models::CurrentPeriod,
        credits: models::Credits,
    ) -> UsageResponse {
        UsageResponse {
            plan,
            plan_name,
            plan_status,
            subscription_ends_at: None,
            plan_limits,
            total_images,
            storage_used_bytes,
            storage_used_mb,
            storage_used_gb,
            current_period,
            credits,
        }
    }
}
/// Current plan status
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PlanStatus {
    #[default]
    Active,
    Cancelled,
    Expired,
    None,
    /// A status this SDK version does not know yet.
    #[serde(other)]
    Unknown,
}
