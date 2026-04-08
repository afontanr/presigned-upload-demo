use std::collections::HashMap;

#[derive(Clone, Debug)]
pub struct PresignedUpload {
    pub upload_url: String,
    pub required_headers: HashMap<String, String>,
}

#[derive(Clone, Debug, Default)]
pub struct StorageClient;

impl StorageClient {
    pub fn new() -> Self {
        Self
    }

    pub fn presign_put(&self, object_key: &str, content_type: &str) -> PresignedUpload {
        let mut headers = HashMap::new();
        headers.insert("Content-Type".to_string(), content_type.to_string());
        PresignedUpload {
            upload_url: format!("http://minio:9000/uploads/{object_key}?signature=dummy"),
            required_headers: headers,
        }
    }
}
