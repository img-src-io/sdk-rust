use reqwest::Method;

use super::configuration::Configuration;
use super::{Error, api_error, request, send};
use crate::models;

api_error! {
    /// Errors of [`get_settings`].
    GetSettingsError {
        401 => Status401(models::ErrorResponse),
        403 => Status403(models::ErrorResponse),
        429 => Status429(models::ErrorResponse),
        500 => Status500(models::ErrorResponse),
    }
}

api_error! {
    /// Errors of [`update_settings`].
    UpdateSettingsError {
        400 => Status400(models::ErrorResponse),
        401 => Status401(models::ErrorResponse),
        403 => Status403(models::ErrorResponse),
        404 => Status404(models::ErrorResponse),
        429 => Status429(models::ErrorResponse),
        500 => Status500(models::ErrorResponse),
    }
}

/// Returns the account's settings.
pub async fn get_settings(
    configuration: &Configuration,
) -> Result<models::SettingsResponse, Error<GetSettingsError>> {
    let req = request(configuration, Method::GET, &["api", "v1", "settings"])?;
    send(configuration, req).await
}

/// Updates the account's settings. Fields left as `None` are not changed.
pub async fn update_settings(
    configuration: &Configuration,
    update_settings_request: models::UpdateSettingsRequest,
) -> Result<models::SettingsUpdateResponse, Error<UpdateSettingsError>> {
    let req = request(configuration, Method::PUT, &["api", "v1", "settings"])?
        .json(&update_settings_request);
    send(configuration, req).await
}
