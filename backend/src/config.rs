#[derive(Clone, Debug)]
pub struct AppConfig {
    pub presign_ttl_seconds: u64,
}

impl AppConfig {
    pub fn from_env() -> Result<Self, String> {
        let ttl = std::env::var("PRESIGN_TTL_SECONDS")
            .unwrap_or_else(|_| "300".to_string())
            .parse::<u64>()
            .map_err(|_| "invalid PRESIGN_TTL_SECONDS".to_string())?;
        Ok(Self {
            presign_ttl_seconds: ttl,
        })
    }
}
