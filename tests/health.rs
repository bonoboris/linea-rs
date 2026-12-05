use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use linea_rs::build_app;
use tower::ServiceExt;

#[tokio::test]
async fn health_returns_ok() {
    let app = build_app();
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
