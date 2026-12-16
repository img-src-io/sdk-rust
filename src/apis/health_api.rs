use reqwest::Method;

use super::configuration::Configuration;
use super::{Error, api_error, request, send};
use crate::models;

api_error! {
    /// Errors of [`health_check`]. The endpoint documents no error responses.
    HealthCheckError {}
}

/// Checks that the API is up. Needs no API key.
pub async fn health_check(
    configuration: &Configuration,
) -> Result<models::HealthResponse, Error<HealthCheckError>> {
    let req = request(configuration, Method::GET, &["health"])?;
    send(configuration, req).await
}
