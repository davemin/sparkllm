use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use sparkllm::{runtime::config::SparkConfig, server::app_state::AppState, server::router};
use tower::ServiceExt;

#[tokio::test]
async fn api_key_is_required_when_configured() {
    let mut config = SparkConfig::default();
    config.server.api_key = Some("local-key".to_string());
    let app = router::build_router(AppState::mock(config));

    let response = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/v1/models")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn health_does_not_require_api_key() {
    let mut config = SparkConfig::default();
    config.server.api_key = Some("local-key".to_string());
    let app = router::build_router(AppState::mock(config));

    let response = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/health")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
}
