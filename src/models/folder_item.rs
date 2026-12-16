use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct FolderItem {
    /// Folder name
    pub name: String,
    /// Number of images in folder (including subfolders)
    pub image_count: i32,
}

impl FolderItem {
    pub fn new(name: String, image_count: i32) -> FolderItem {
        FolderItem { name, image_count }
    }
}
