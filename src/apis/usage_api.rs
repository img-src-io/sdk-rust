use reqwest::Method;

use super::configuration::Configuration;
use super::{Error, api_error, request, send};
use crate::models;

api_error! {
    /// Errors of [`get_usage`].
    GetUsageError {
        401 => Status401(models::ErrorResponse),
        403 => Status403(models::ErrorResponse),
        429 => Status429(models::ErrorResponse),
        500 => Status500(models::ErrorResponse),
    }
}

/// Returns the plan, its limits and this billing period's usage.
pub async fn get_usage(
    configuration: &Configuration,
) -> Result<models::UsageResponse, Error<GetUsageError>> {
    let req = request(configuration, Method::GET, &["api", "v1", "usage"])?;
    send(configuration, req).await
}
