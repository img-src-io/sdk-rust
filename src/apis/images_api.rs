use std::path::Path;

use reqwest::Method;
use reqwest::multipart::Form;

use super::configuration::Configuration;
use super::{Error, api_error, request, send};
use crate::models;

api_error! {
    /// Errors of [`create_signed_url`].
    CreateSignedUrlError {
        400 => Status400(models::ErrorResponse),
        401 => Status401(models::ErrorResponse),
        403 => Status403(models::ErrorResponse),
        404 => Status404(models::ErrorResponse),
        429 => Status429(models::ErrorResponse),
        500 => Status500(models::ErrorResponse),
    }
}

api_error! {
    /// Errors of [`delete_image`].
    DeleteImageError {
        400 => Status400(models::ErrorResponse),
        401 => Status401(models::ErrorResponse),
        403 => Status403(models::ErrorResponse),
        404 => Status404(models::ErrorResponse),
        429 => Status429(models::ErrorResponse),
        500 => Status500(models::ErrorResponse),
    }
}

api_error! {
    /// Errors of [`delete_image_path`].
    DeleteImagePathError {
        400 => Status400(models::ErrorResponse),
        401 => Status401(models::ErrorResponse),
        403 => Status403(models::ErrorResponse),
        404 => Status404(models::ErrorResponse),
        429 => Status429(models::ErrorResponse),
        500 => Status500(models::ErrorResponse),
    }
}

api_error! {
    /// Errors of [`get_image`].
    GetImageError {
        400 => Status400(models::ErrorResponse),
        401 => Status401(models::ErrorResponse),
        403 => Status403(models::ErrorResponse),
        404 => Status404(models::ErrorResponse),
        429 => Status429(models::ErrorResponse),
        500 => Status500(models::ErrorResponse),
    }
}

api_error! {
    /// Errors of [`list_images`].
    ListImagesError {
        400 => Status400(models::ErrorResponse),
        401 => Status401(models::ErrorResponse),
        403 => Status403(models::ErrorResponse),
        429 => Status429(models::ErrorResponse),
        500 => Status500(models::ErrorResponse),
    }
}

api_error! {
    /// Errors of [`search_images`].
    SearchImagesError {
        400 => Status400(models::ErrorResponse),
        401 => Status401(models::ErrorResponse),
        403 => Status403(models::ErrorResponse),
        429 => Status429(models::ErrorResponse),
        500 => Status500(models::ErrorResponse),
    }
}

api_error! {
    /// Errors of [`upload_image`].
    UploadImageError {
        400 => Status400(models::ErrorResponse),
        401 => Status401(models::ErrorResponse),
        403 => Status403(models::ErrorResponse),
        404 => Status404(models::ErrorResponse),
        409 => Status409(Box<models::DuplicateImageResponse>),
        413 => Status413(models::ErrorResponse),
        429 => Status429(models::ErrorResponse),
        500 => Status500(models::ErrorResponse),
    }
}

api_error! {
    /// Errors of [`update_visibility`].
    UpdateVisibilityError {
        400 => Status400(models::ErrorResponse),
        401 => Status401(models::ErrorResponse),
        403 => Status403(models::ErrorResponse),
        404 => Status404(models::ErrorResponse),
        429 => Status429(models::ErrorResponse),
        500 => Status500(models::ErrorResponse),
    }
}

/// Creates a time-limited signed URL for an image. Pro plan only.
///
/// Send `CreateSignedUrlRequest::default()` for the server's default
/// expiry of 3600 seconds.
pub async fn create_signed_url(
    configuration: &Configuration,
    id: &str,
    create_signed_url_request: models::CreateSignedUrlRequest,
) -> Result<models::SignedUrlResponse, Error<CreateSignedUrlError>> {
    let req = request(
        configuration,
        Method::POST,
        &["api", "v1", "images", id, "signed-url"],
    )?
    .json(&create_signed_url_request);
    send(configuration, req).await
}

/// Deletes an image and all its paths.
pub async fn delete_image(
    configuration: &Configuration,
    id: &str,
) -> Result<models::DeleteResponse, Error<DeleteImageError>> {
    let req = request(configuration, Method::DELETE, &["api", "v1", "images", id])?;
    send(configuration, req).await
}

/// Deletes one path of an image, e.g. `username = "john"` and
/// `filepath = "blog/2024/photo.png"`. Deleting the last path deletes the image.
///
/// `filepath` may contain slashes; each part is encoded as its own path segment.
/// An empty, `.` or `..` part fails with [`Error::InvalidPathSegment`] before
/// anything is sent. That includes a leading slash (`"/blog/photo.png"`), whose
/// first part is empty.
pub async fn delete_image_path(
    configuration: &Configuration,
    username: &str,
    filepath: &str,
) -> Result<models::PathDeleteResponse, Error<DeleteImagePathError>> {
    let mut segments = vec!["api", "v1", "images", "path", username];
    segments.extend(filepath.split('/'));
    let req = request(configuration, Method::DELETE, &segments)?;
    send(configuration, req).await
}

/// Returns the metadata and CDN URLs of one image.
pub async fn get_image(
    configuration: &Configuration,
    id: &str,
) -> Result<models::MetadataResponse, Error<GetImageError>> {
    let req = request(configuration, Method::GET, &["api", "v1", "images", id])?;
    send(configuration, req).await
}

/// Lists images and subfolders.
///
/// - `limit`: 1-100, server default 50.
/// - `offset`: server default 0.
/// - `path`: folder to list, e.g. `"blog/2024"`. Omit for the root.
pub async fn list_images(
    configuration: &Configuration,
    limit: Option<i32>,
    offset: Option<i32>,
    path: Option<&str>,
) -> Result<models::ImageListResponse, Error<ListImagesError>> {
    let req = request(configuration, Method::GET, &["api", "v1", "images"])?
        .query(&[("limit", limit), ("offset", offset)])
        .query(&[("path", path)]);
    send(configuration, req).await
}

/// Searches images by filename.
///
/// - `q`: 1-100 characters.
/// - `limit`: 1-100, server default 20.
pub async fn search_images(
    configuration: &Configuration,
    q: &str,
    limit: Option<i32>,
) -> Result<models::SearchResponse, Error<SearchImagesError>> {
    let req = request(
        configuration,
        Method::GET,
        &["api", "v1", "images", "search"],
    )?
    .query(&[("q", q)])
    .query(&[("limit", limit)]);
    send(configuration, req).await
}

/// Uploads an image file (5 MB max).
///
/// The image is stored as `{target_path}/{file name}`: `target_path` is a
/// folder such as `"blog/2024"`, and the file name comes from `file`.
/// Omit `target_path` to store the image at the root. `visibility` defaults
/// to public on the server; private images need the Pro plan.
///
/// Uploading content that already exists, or a file name that is already
/// taken, fails with [`UploadImageError::Status409`], which carries the
/// existing image when the server returns it.
pub async fn upload_image(
    configuration: &Configuration,
    file: &Path,
    target_path: Option<&str>,
    visibility: Option<models::Visibility>,
) -> Result<models::UploadResponse, Error<UploadImageError>> {
    let mut form = Form::new().file("file", file).await?;
    if let Some(target_path) = target_path {
        form = form.text("target_path", target_path.to_owned());
    }
    if let Some(visibility) = visibility {
        form = form.text("visibility", visibility.as_str());
    }
    let req = request(configuration, Method::POST, &["api", "v1", "images"])?.multipart(form);
    send(configuration, req).await
}

/// Makes an image public or private. Making an image private needs the Pro plan.
pub async fn update_visibility(
    configuration: &Configuration,
    id: &str,
    update_visibility_request: models::UpdateVisibilityRequest,
) -> Result<models::UpdateVisibilityResponse, Error<UpdateVisibilityError>> {
    let req = request(
        configuration,
        Method::PATCH,
        &["api", "v1", "images", id, "visibility"],
    )?
    .json(&update_visibility_request);
    send(configuration, req).await
}
