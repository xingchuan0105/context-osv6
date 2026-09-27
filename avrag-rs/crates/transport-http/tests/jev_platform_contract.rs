//! Platform Jev endpoint contract (spec §6.1 / acceptance anchor A9).
//!
//! Covers the deterministic edge of the route — authentication shape, key
//! class discrimination, and guard ordering — without standing up a real Jev
//! upstream. Concurrency cap / bounded queue / per-key isolation are unit
//! tested in `routes::jev::tests` (JevPlatformGate); wallet debit and
//! `api_key_id` ledger attribution flow through the shared usage observer
//! covered by `app-billing` tests.

use app_bootstrap::AppState;
use app_core::AppConfig;
use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode, header},
};
use common::{CreateApiKeyRequest, CreateWorkspaceRequest};
use tower::ServiceExt;
use transport_http::build_router;

const ENDPOINT: &str = "/api/v1/jev/v1/systemone";

fn test_app_state() -> AppState {
    AppState::new(AppConfig::default())
}

async fn post_jev(app: &axum::Router, bearer: Option<&str>) -> (StatusCode, serde_json::Value) {
    let mut builder = Request::builder()
        .method("POST")
        .uri(ENDPOINT)
        .header(header::CONTENT_TYPE, "application/json");
    if let Some(token) = bearer {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    let response = app
        .clone()
        .oneshot(
            builder
                .body(Body::from(
                    serde_json::json!({"state": {}, "questions": {"q": {"type": "noul", "instructions": "i", "criteria": {"true": "t", "false": "f"}}}}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    let status = response.status();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let payload =
        serde_json::from_slice::<serde_json::Value>(&bytes).unwrap_or(serde_json::Value::Null);
    (status, payload)
}

fn error_code(payload: &serde_json::Value) -> &str {
    payload
        .pointer("/error/code")
        .and_then(|v| v.as_str())
        .unwrap_or("")
}

#[tokio::test]
async fn rejects_missing_bearer() {
    let app = build_router(test_app_state());
    let (status, payload) = post_jev(&app, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(error_code(&payload), "contextlm_key_required");
}

#[tokio::test]
async fn rejects_typesafe_official_key() {
    // A9: `apikey_*` is the TypeSafe official shape — direct user key only; the
    // platform endpoint must never treat it as an account credential.
    let app = build_router(test_app_state());
    let (status, payload) = post_jev(&app, Some("apikey_2120ed72deadbeef")).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(error_code(&payload), "official_key_not_accepted");
}

#[tokio::test]
async fn rejects_unknown_contextlm_key() {
    let app = build_router(test_app_state());
    let (status, payload) = post_jev(&app, Some("ctx_nonexistent_key")).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(error_code(&payload), "invalid_api_key");
}

#[tokio::test]
async fn accepts_workspace_key_past_auth_guard() {
    // A valid contextlm workspace key must clear the guard; downstream the
    // call lands on upstream-config / balance / relay stages — any status is
    // fine as long as it is NOT an authentication rejection, proving the key
    // authenticated and was attributed.
    let state = test_app_state();
    let notebook = state
        .workspace()
        .create_workspace(CreateWorkspaceRequest {
            name: "jev-a9".to_string(),
            description: String::new(),
        })
        .await
        .unwrap();
    let key = state
        .admin_api()
        .create_api_key(
            &notebook.id,
            CreateApiKeyRequest {
                name: "jev-mcp".to_string(),
                permissions: vec!["query".to_string()],
                rate_limit_rpm: Some(60),
                expires_at: None,
            },
        )
        .await
        .unwrap();
    let app = build_router(state);

    let (status, payload) = post_jev(&app, Some(&key.plaintext_key)).await;
    assert_ne!(
        status,
        StatusCode::UNAUTHORIZED,
        "valid contextlm key must authenticate; got {payload}"
    );
    let code = error_code(&payload);
    assert!(
        !matches!(
            code,
            "contextlm_key_required" | "invalid_api_key" | "official_key_not_accepted"
        ),
        "unexpected auth rejection for valid key: {payload}"
    );
}

#[tokio::test]
async fn jwt_session_token_is_not_an_api_key_credential() {
    // The platform endpoint authenticates workspace API keys only — a user
    // JWT must not unlock key-scoped billing attribution.
    let app = build_router(test_app_state());
    let fake_jwt = "eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiJ4In0.invalid";
    let (status, _payload) = post_jev(&app, Some(fake_jwt)).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}
