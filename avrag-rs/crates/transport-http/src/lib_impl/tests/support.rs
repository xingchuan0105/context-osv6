//! Shared fixtures for lib_impl HTTP tests (W3).

pub(super) use app_bootstrap::AppState;
pub(super) use axum::body::{Body, to_bytes};
pub(super) use axum::http::Request;
pub(super) use axum::http::StatusCode;
pub(super) use common::CreateWorkspaceRequest;
pub(super) use serde_json::json;
pub(super) use std::env;
pub(super) use tower::ServiceExt;
pub(super) use uuid::Uuid;

pub(super) use super::super::{build_router, issue_jwt, issue_jwt_for_auth_version, verify_jwt};
pub(super) use crate::middleware;

pub(super) fn test_app_state() -> AppState {
    ensure_test_upload_signing_secret();
    let mut config = app_core::AppConfig::default();
    config.owner_user_id = "00000000-0000-0000-0000-000000000001".to_string();
    config.user_id = "00000000-0000-0000-0000-000000000002".to_string();
    AppState::new(config)
}

fn ensure_test_upload_signing_secret() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        if std::env::var("AVRAG_UPLOAD_SIGNING_SECRET")
            .ok()
            .filter(|value| !value.trim().is_empty())
            .is_none()
        {
            unsafe {
                std::env::set_var("AVRAG_UPLOAD_SIGNING_SECRET", "test-upload-signing-secret");
            }
        }
    });
}

pub(super) async fn pg_test_app_state() -> Option<AppState> {
    let database_url = env::var("DATABASE_URL").ok()?;
    // Migrations live behind the migrator binary; tests run them inline, in
    // the migrator role context (pre-provisioning dev DBs fail environment-class
    // guard checks otherwise).
    unsafe {
        env::set_var("AVRAG_MIGRATION_ROLE_ONLY", "true");
    }
    let repo = avrag_storage_pg::BootstrapRepository::connect(&database_url)
        .await
        .ok()?;
    repo.migrate().await.ok()?;
    // Hermetic tests: a dev `.env` that exports real SMTP credentials would
    // make the password-reset flow attempt a live send and 500 on connect
    // errors. Force the debug delivery path for this test process.
    unsafe {
        env::set_var("EMAIL_PROVIDER", "debug");
    }
    let mut config = app_core::AppConfig::default();
    config.database_url = Some(database_url);
    AppState::bootstrap(config).await.ok()
}

pub(super) fn register_body(email: &str, full_name: &str) -> String {
    format!(
        r#"{{"email":"{email}","password":"password123","full_name":"{full_name}","terms_version":"{}","privacy_version":"{}"}}"#,
        app_core::PUBLISHED_TERMS_VERSION,
        app_core::PUBLISHED_PRIVACY_VERSION,
    )
}
