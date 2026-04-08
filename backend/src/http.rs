use axum::{extract::State, http::StatusCode, routing::post, Json, Router};
use serde_json::json;

use crate::{
    config::AppConfig,
    models::{PresignRequest, PresignResponse},
    storage::StorageClient,
    upload_service::{build_object_key, validate_upload},
};

#[derive(Clone)]
pub struct AppState {
    pub config: AppConfig,
    pub storage: StorageClient,
}

pub fn app_router(state: AppState) -> Router {
    Router::new()
        .route("/api/upload/presign", post(presign))
        .with_state(state)
}

async fn presign(
    State(state): State<AppState>,
    Json(payload): Json<PresignRequest>,
) -> Result<Json<PresignResponse>, (StatusCode, Json<serde_json::Value>)> {
    let allowed = vec![
        "image/png".to_string(),
        "image/jpeg".to_string(),
        "application/pdf".to_string(),
        "text/plain".to_string(),
    ];

    if let Err(err) = validate_upload(
        &payload.filename,
        &payload.content_type,
        payload.size_bytes,
        &allowed,
        10 * 1024 * 1024,
    ) {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({
                "code": err.code(),
                "message": "Invalid upload request"
            })),
        ));
    }

    let object_key = build_object_key(&payload.filename).map_err(|err| {
        (
            StatusCode::BAD_REQUEST,
            Json(json!({
                "code": err.code(),
                "message": "Invalid upload request"
            })),
        )
    })?;
    let signed = state.storage.presign_put(&object_key, &payload.content_type);

    Ok(Json(PresignResponse {
        upload_url: signed.upload_url,
        object_key,
        expires_in: state.config.presign_ttl_seconds,
        method: "PUT".to_string(),
        required_headers: signed.required_headers,
    }))
}
