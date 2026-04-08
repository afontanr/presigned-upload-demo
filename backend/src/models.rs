use std::collections::HashMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct PresignRequest {
    pub filename: String,
    pub content_type: String,
    pub size_bytes: Option<u64>,
}

#[derive(Debug, Serialize)]
pub struct PresignResponse {
    pub upload_url: String,
    pub object_key: String,
    pub expires_in: u64,
    pub method: String,
    pub required_headers: HashMap<String, String>,
}
