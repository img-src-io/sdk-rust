use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct SearchResponse {
    pub results: Vec<models::SearchResult>,
    /// Total number of matches
    pub total: i32,
    /// Original search query
    pub query: String,
}

impl SearchResponse {
    pub fn new(results: Vec<models::SearchResult>, total: i32, query: String) -> SearchResponse {
        SearchResponse {
            results,
            total,
            query,
        }
    }
}
