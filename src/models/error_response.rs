use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct ErrorResponse {
    pub error: models::ErrorDetail,
}

impl ErrorResponse {
    pub fn new(error: models::ErrorDetail) -> ErrorResponse {
        ErrorResponse { error }
    }
}
