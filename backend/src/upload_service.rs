use std::time::{SystemTime, UNIX_EPOCH};
use crate::error::UploadError;

pub fn build_object_key(filename: &str) -> Result<String, UploadError> {
    if filename.trim().is_empty() {
        return Err(UploadError::InvalidFilename);
    }

    let id = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| UploadError::InvalidFilename)?
        .as_nanos();
    let sanitized = sanitize_filename(filename);
    Ok(format!("uploads/{id}-{sanitized}"))
}

pub fn validate_upload(
    filename: &str,
    content_type: &str,
    size: Option<u64>,
    allowed: &[String],
    max_size: u64,
) -> Result<(), UploadError> {
    if filename.trim().is_empty() {
        return Err(UploadError::InvalidFilename);
    }
    if !allowed.iter().any(|v| v == content_type) {
        return Err(UploadError::InvalidContentType);
    }
    if let Some(value) = size {
        if value > max_size {
            return Err(UploadError::FileTooLarge);
        }
    }
    Ok(())
}

fn sanitize_filename(value: &str) -> String {
    let lowered = value.trim().to_ascii_lowercase();
    let mut result = String::with_capacity(lowered.len());
    let mut last_dash = false;

    for ch in lowered.chars() {
        let allowed = ch.is_ascii_alphanumeric() || ch == '.';
        if allowed {
            result.push(ch);
            last_dash = false;
            continue;
        }
        if !last_dash {
            result.push('-');
            last_dash = true;
        }
    }

    result.trim_matches('-').to_string()
}

#[cfg(test)]
mod tests {
    use super::{build_object_key, validate_upload};

    #[test]
    fn generates_object_key_with_uuid_and_sanitized_filename() {
        let key = build_object_key("my file.pdf").unwrap();
        assert!(key.starts_with("uploads/"));
        assert!(key.ends_with("-my-file.pdf"));
    }

    #[test]
    fn rejects_disallowed_content_type() {
        let allowed = vec!["image/png".to_string()];
        let err = validate_upload("x.png", "application/pdf", Some(100), &allowed, 1024).unwrap_err();
        assert_eq!(err.code(), "INVALID_CONTENT_TYPE");
    }
}
