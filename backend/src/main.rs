use std::net::SocketAddr;

use backend::{
    config::AppConfig,
    http::{app_router, AppState},
    storage::StorageClient,
};

#[tokio::main]
async fn main() {
    let config = AppConfig::from_env().expect("failed to load config");
    let state = AppState {
        config,
        storage: StorageClient::new(),
    };
    let app = app_router(state);
    let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("bind failed");
    axum::serve(listener, app).await.expect("server failed");
}
