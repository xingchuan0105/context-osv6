use super::support::*;

#[tokio::test]
async fn health_handler_returns_ok() {
    let state = test_app_state();
    let app = build_router(state);
    let req = Request::builder()
        .uri("/health")
        .method("GET")
        .body(Body::empty())
        .unwrap();
    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn ready_handler_returns_ok() {
    let state = test_app_state();
    let app = build_router(state);
    let req = Request::builder()
        .uri("/ready")
        .method("GET")
        .body(Body::empty())
        .unwrap();
    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn metrics_endpoint_exposes_prometheus_text() {
    let state = test_app_state();
    let app = build_router(state);
    let req = Request::builder()
        .uri("/metrics")
        .method("GET")
        .body(Body::empty())
        .unwrap();
    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let text = String::from_utf8(body.to_vec()).unwrap();
    assert!(text.contains("http_requests_total"));
}

#[tokio::test]
async fn public_routes_bypass_auth() {
    let state = test_app_state();
    let app = build_router(state);
    let req = Request::builder()
        .uri("/api/auth/login")
        .method("POST")
        .header("Content-Type", "application/json")
        .body(Body::from(r#"{"email":"a@b.c","password":"12345678"}"#))
        .unwrap();
    let response = app.oneshot(req).await.unwrap();
    // Should NOT be 401 — login is public (it'll be 500/503 since no DB)
    assert_ne!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn billing_plans_is_public_for_pricing_page() {
    let state = test_app_state();
    let app = build_router(state);
    let req = Request::builder()
        .uri("/api/v1/billing/plans")
        .method("GET")
        .body(Body::empty())
        .unwrap();
    let response = app.oneshot(req).await.unwrap();
    // 匿名可见：定价页注册前即渲染套餐。无 DB 时会到 handler 报内部错误，
    // 但绝不能是 401（未过鉴权中间件）或 404。
    assert_ne!(response.status(), StatusCode::UNAUTHORIZED);
    assert_ne!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn source_groups_routes_require_auth() {
    // 匿名一律 401：GET 读分组要鉴权，POST/DELETE 是写侧操作更要鉴权。
    let ws = format!("/api/v1/workspaces/{}/sources/group", Uuid::new_v4());
    for method in ["GET", "POST", "DELETE"] {
        let state = test_app_state();
        let app = build_router(state);
        let req = Request::builder()
            .uri(&ws)
            .method(method)
            .body(Body::empty())
            .unwrap();
        let response = app.oneshot(req).await.unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED, "{method}");
    }
}

#[tokio::test]
async fn protected_routes_require_auth() {
    let state = test_app_state();
    let app = build_router(state);
    let req = Request::builder()
        .uri("/api/v1/workspaces")
        .method("GET")
        .body(Body::empty())
        .unwrap();
    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[test]
fn rate_limit_allows_then_blocks() {
    let key = format!("test-{}", Uuid::new_v4());
    for _ in 0..middleware::DEFAULT_RATE_LIMIT_RPM {
        let (allowed, _, _) =
            middleware::check_rate_limit(&key, middleware::DEFAULT_RATE_LIMIT_RPM);
        assert!(allowed);
    }
    let (allowed, _, _) = middleware::check_rate_limit(&key, middleware::DEFAULT_RATE_LIMIT_RPM);
    assert!(!allowed, "should be blocked after exceeding limit");
}
