use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct MetadataResponse {
    /// Image ID
    pub id: String,
    /// Image visibility
    pub visibility: models::Visibility,
    pub metadata: models::ImageMetadata,
    pub urls: models::CdnUrls,
    pub _links: models::HateoasLinks,
}

impl MetadataResponse {
    pub fn new(
        id: String,
        visibility: models::Visibility,
        metadata: models::ImageMetadata,
        urls: models::CdnUrls,
        _links: models::HateoasLinks,
    ) -> MetadataResponse {
        MetadataResponse {
            id,
            visibility,
            metadata,
            urls,
            _links,
        }
    }
}
