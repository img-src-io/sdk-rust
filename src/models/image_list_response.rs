use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct ImageListResponse {
    pub images: Vec<models::ImageListItem>,
    pub folders: Vec<models::FolderItem>,
    /// Total count of images (in current path)
    pub total: i32,
    /// Maximum items per page
    pub limit: i32,
    /// Current offset
    pub offset: i32,
    /// Whether more items exist
    pub has_more: bool,
    /// Current path filter (if any)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path_filter: Option<String>,
}

impl ImageListResponse {
    pub fn new(
        images: Vec<models::ImageListItem>,
        folders: Vec<models::FolderItem>,
        total: i32,
        limit: i32,
        offset: i32,
        has_more: bool,
    ) -> ImageListResponse {
        ImageListResponse {
            images,
            folders,
            total,
            limit,
            offset,
            has_more,
            path_filter: None,
        }
    }
}
