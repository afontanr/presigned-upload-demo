#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UploadError {
    InvalidFilename,
    InvalidContentType,
    FileTooLarge,
}

impl UploadError {
    pub fn code(&self) -> &'static str {
        match self {
            UploadError::InvalidFilename => "INVALID_FILENAME",
            UploadError::InvalidContentType => "INVALID_CONTENT_TYPE",
            UploadError::FileTooLarge => "FILE_TOO_LARGE",
        }
    }
}
