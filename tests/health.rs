use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use linea_rs::{Config, ConfigBuilder, build_app};
use tower::ServiceExt;

#[tokio::test]
async fn health_returns_ok() {
    let config: Config = ConfigBuilder::new().build().unwrap();
    let app = build_app(&config);
    let response = app
        .oneshot(
            Request::builder()
                .uri("/health")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK)
}
