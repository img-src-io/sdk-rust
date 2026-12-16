use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct HateoasLinks {
    /// Link to the resource itself
    #[serde(rename = "self")]
    pub param_self: String,
    /// Link to delete the resource
    pub delete: String,
}

impl HateoasLinks {
    pub fn new(param_self: String, delete: String) -> HateoasLinks {
        HateoasLinks { param_self, delete }
    }
}
