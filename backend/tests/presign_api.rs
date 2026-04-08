use axum::{body::Body, http::Request};
use backend::{
    config::AppConfig,
    http::{app_router, AppState},
    storage::StorageClient,
};
use http_body_util::BodyExt;
use tower::ServiceExt;

#[tokio::test]
async fn presign_returns_upload_url_and_metadata() {
    let state = AppState {
        config: AppConfig {
            presign_ttl_seconds: 300,
        },
        storage: StorageClient::new(),
    };
    let app = app_router(state);

    let req = Request::builder()
        .uri("/api/upload/presign")
        .method("POST")
        .header("content-type", "application/json")
        .body(Body::from(
            r#"{"filename":"doc.pdf","content_type":"application/pdf","size_bytes":1234}"#,
        ))
        .unwrap();

    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), 200);
    let body = response.into_body().collect().await.unwrap().to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();

    assert!(json.get("upload_url").is_some());
    assert!(json.get("object_key").is_some());
    assert!(json.get("expires_in").is_some());
    assert_eq!(json.get("method").unwrap(), "PUT");
    assert!(json.get("required_headers").is_some());
}
