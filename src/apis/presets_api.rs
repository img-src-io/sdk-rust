//! Transformation presets. Every operation needs the Pro plan.

use reqwest::Method;

use super::configuration::Configuration;
use super::{Error, api_error, request, send};
use crate::models;

api_error! {
    /// Errors of [`create_preset`].
    CreatePresetError {
        400 => Status400(models::ErrorResponse),
        401 => Status401(models::ErrorResponse),
        403 => Status403(models::ErrorResponse),
        409 => Status409(models::ErrorResponse),
        429 => Status429(models::ErrorResponse),
        500 => Status500(models::ErrorResponse),
    }
}

api_error! {
    /// Errors of [`delete_preset`].
    DeletePresetError {
        401 => Status401(models::ErrorResponse),
        403 => Status403(models::ErrorResponse),
        404 => Status404(models::ErrorResponse),
        429 => Status429(models::ErrorResponse),
        500 => Status500(models::ErrorResponse),
    }
}

api_error! {
    /// Errors of [`get_preset`].
    GetPresetError {
        401 => Status401(models::ErrorResponse),
        403 => Status403(models::ErrorResponse),
        404 => Status404(models::ErrorResponse),
        429 => Status429(models::ErrorResponse),
        500 => Status500(models::ErrorResponse),
    }
}

api_error! {
    /// Errors of [`list_presets`].
    ListPresetsError {
        401 => Status401(models::ErrorResponse),
        403 => Status403(models::ErrorResponse),
        429 => Status429(models::ErrorResponse),
        500 => Status500(models::ErrorResponse),
    }
}

api_error! {
    /// Errors of [`update_preset`].
    UpdatePresetError {
        400 => Status400(models::ErrorResponse),
        401 => Status401(models::ErrorResponse),
        403 => Status403(models::ErrorResponse),
        404 => Status404(models::ErrorResponse),
        409 => Status409(models::ErrorResponse),
        429 => Status429(models::ErrorResponse),
        500 => Status500(models::ErrorResponse),
    }
}

/// Creates a preset. Use it in CDN URLs as `?p:{name}`.
pub async fn create_preset(
    configuration: &Configuration,
    create_preset_request: models::CreatePresetRequest,
) -> Result<models::Preset, Error<CreatePresetError>> {
    let req = request(
        configuration,
        Method::POST,
        &["api", "v1", "settings", "presets"],
    )?
    .json(&create_preset_request);
    send(configuration, req).await
}

/// Deletes a preset by its **name** (not its ID).
pub async fn delete_preset(
    configuration: &Configuration,
    name: &str,
) -> Result<models::DeletePresetResponse, Error<DeletePresetError>> {
    let req = request(
        configuration,
        Method::DELETE,
        &["api", "v1", "settings", "presets", name],
    )?;
    send(configuration, req).await
}

/// Returns a preset by its ID.
pub async fn get_preset(
    configuration: &Configuration,
    id: &str,
) -> Result<models::Preset, Error<GetPresetError>> {
    let req = request(
        configuration,
        Method::GET,
        &["api", "v1", "settings", "presets", id],
    )?;
    send(configuration, req).await
}

/// Lists all presets.
pub async fn list_presets(
    configuration: &Configuration,
) -> Result<models::ListPresetsResponse, Error<ListPresetsError>> {
    let req = request(
        configuration,
        Method::GET,
        &["api", "v1", "settings", "presets"],
    )?;
    send(configuration, req).await
}

/// Updates a preset by its ID. Fields left as `None` are not changed.
pub async fn update_preset(
    configuration: &Configuration,
    id: &str,
    update_preset_request: models::UpdatePresetRequest,
) -> Result<models::Preset, Error<UpdatePresetError>> {
    let req = request(
        configuration,
        Method::PUT,
        &["api", "v1", "settings", "presets", id],
    )?
    .json(&update_preset_request);
    send(configuration, req).await
}
