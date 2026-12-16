use crate::models;
use serde::{Deserialize, Serialize};

/// Body of a 409 from `upload_image`: the content (`DUPLICATE_IMAGE`) or the
/// file name (`PATH_CONFLICT`) already exists.
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct DuplicateImageResponse {
    pub error: models::ErrorDetail,
    /// The image that already exists, when the server can find it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub existing_image: Option<models::UploadResponse>,
}
