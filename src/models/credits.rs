use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct Credits {
    /// Storage credits in bytes
    pub storage_bytes: i64,
    /// API request credits
    pub api_requests: i64,
    /// Transformation credits
    pub transformations: i64,
}

impl Credits {
    pub fn new(storage_bytes: i64, api_requests: i64, transformations: i64) -> Credits {
        Credits {
            storage_bytes,
            api_requests,
            transformations,
        }
    }
}
