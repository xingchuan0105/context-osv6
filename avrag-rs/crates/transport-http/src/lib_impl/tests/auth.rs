use super::support::*;

#[tokio::test]
async fn workspace_routes_with_auth_headers() {
    let state = test_app_state();
    let app = build_router(state);
    let owner_user_id = "11111111-1111-1111-1111-111111111111";
    let user_id = "22222222-2222-2222-2222-222222222222";
    let req = Request::builder()
        .uri("/api/v1/workspaces")
        .method("GET")
        .header(middleware::HEADER_OWNER_USER_ID, owner_user_id)
        .header(middleware::HEADER_USER_ID, user_id)
        .body(Body::empty())
        .unwrap();
    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn chat_session_routes_work_with_auth_headers() {
    let state = test_app_state();
    let notebook = state
        .workspace()
        .create_workspace(CreateWorkspaceRequest {
            name: "Session Test".to_string(),
            description: String::new(),
        })
        .await
        .expect("notebook should create");
    let app = build_router(state);
    let owner_user_id = "00000000-0000-0000-0000-000000000001";
    let user_id = "00000000-0000-0000-0000-000000000002";

    let create_req = Request::builder()
        .uri("/api/v1/chat/sessions")
        .method("POST")
        .header("Content-Type", "application/json")
        .header(middleware::HEADER_OWNER_USER_ID, owner_user_id)
        .header(middleware::HEADER_USER_ID, user_id)
        .body(Body::from(format!(
            r#"{{"workspace_id":"{}","title":"My Session","agent_type":"chat"}}"#,
            notebook.id
        )))
        .unwrap();
    let create_resp = app.clone().oneshot(create_req).await.unwrap();
    assert_eq!(create_resp.status(), StatusCode::CREATED);
    let create_body = to_bytes(create_resp.into_body(), usize::MAX).await.unwrap();
    let session: serde_json::Value = serde_json::from_slice(&create_body).unwrap();
    let session_id = session["id"].as_str().unwrap().to_string();

    let list_req = Request::builder()
        .uri(format!(
            "/api/v1/chat/sessions?workspace_id={}",
            notebook.id
        ))
        .method("GET")
        .header(middleware::HEADER_OWNER_USER_ID, owner_user_id)
        .header(middleware::HEADER_USER_ID, user_id)
        .body(Body::empty())
        .unwrap();
    let list_resp = app.clone().oneshot(list_req).await.unwrap();
    assert_eq!(list_resp.status(), StatusCode::OK);

    let get_req = Request::builder()
        .uri(format!("/api/v1/chat/sessions/{}", session_id))
        .method("GET")
        .header(middleware::HEADER_OWNER_USER_ID, owner_user_id)
        .header(middleware::HEADER_USER_ID, user_id)
        .body(Body::empty())
        .unwrap();
    let get_resp = app.clone().oneshot(get_req).await.unwrap();
    assert_eq!(get_resp.status(), StatusCode::OK);

    let messages_req = Request::builder()
        .uri(format!("/api/v1/chat/sessions/{}/messages", session_id))
        .method("GET")
        .header(middleware::HEADER_OWNER_USER_ID, owner_user_id)
        .header(middleware::HEADER_USER_ID, user_id)
        .body(Body::empty())
        .unwrap();
    let messages_resp = app.clone().oneshot(messages_req).await.unwrap();
    assert_eq!(messages_resp.status(), StatusCode::OK);
}

#[tokio::test]
async fn personal_chat_session_defaults_to_quick_chat_without_workspace() {
    let app = build_router(test_app_state());
    let owner_user_id = "00000000-0000-0000-0000-000000000001";
    let user_id = "00000000-0000-0000-0000-000000000002";

    let create_req = Request::builder()
        .uri("/api/v1/chat/sessions")
        .method("POST")
        .header("Content-Type", "application/json")
        .header(middleware::HEADER_OWNER_USER_ID, owner_user_id)
        .header(middleware::HEADER_USER_ID, user_id)
        .body(Body::from(r#"{"title":"Personal"}"#))
        .unwrap();
    let create_resp = app.oneshot(create_req).await.unwrap();
    assert_eq!(create_resp.status(), StatusCode::CREATED);
    let create_body = to_bytes(create_resp.into_body(), usize::MAX).await.unwrap();
    let session: serde_json::Value = serde_json::from_slice(&create_body).unwrap();
    assert_eq!(session["owner_user_id"].as_str(), Some(owner_user_id));
    assert_eq!(session["workspace_id"], serde_json::Value::Null);
    assert_eq!(session["agent_type"].as_str(), Some("chat"));
    assert_eq!(session["model_role"].as_str(), Some("quick_chat"));
}

#[tokio::test]
async fn listing_sessions_rejects_malformed_workspace_id() {
    let app = build_router(test_app_state());
    let owner_user_id = "00000000-0000-0000-0000-000000000001";
    let user_id = "00000000-0000-0000-0000-000000000002";
    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/chat/sessions?workspace_id=not-a-uuid")
                .method("GET")
                .header(middleware::HEADER_OWNER_USER_ID, owner_user_id)
                .header(middleware::HEADER_USER_ID, user_id)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let payload: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(payload["error"], "invalid_workspace_id");
}

#[tokio::test]
async fn change_password_allows_login_with_new_secret_when_database_available() {
    let Some(state) = pg_test_app_state().await else {
        return;
    };
    let app = build_router(state);
    let email = format!("password-{}@example.test", Uuid::new_v4());
    let register_req = Request::builder()
        .uri("/api/auth/register")
        .method("POST")
        .header("Content-Type", "application/json")
        .body(Body::from(register_body(&email, "Password User")))
        .unwrap();
    let register_resp = app.clone().oneshot(register_req).await.unwrap();
    assert_eq!(register_resp.status(), StatusCode::CREATED);
    let register_body = to_bytes(register_resp.into_body(), usize::MAX)
        .await
        .unwrap();
    let register_payload: serde_json::Value = serde_json::from_slice(&register_body).unwrap();
    let token = register_payload["data"]["token"]
        .as_str()
        .unwrap()
        .to_string();

    let change_req = Request::builder()
        .uri("/api/auth/change-password")
        .method("POST")
        .header("Content-Type", "application/json")
        .header("Authorization", format!("Bearer {token}"))
        .body(Body::from(
            r#"{"old_password":"password123","new_password":"password456"}"#,
        ))
        .unwrap();
    let change_resp = app.clone().oneshot(change_req).await.unwrap();
    assert_eq!(change_resp.status(), StatusCode::OK);

    let stale_token_req = Request::builder()
        .uri("/api/auth/me")
        .method("GET")
        .header("Authorization", format!("Bearer {token}"))
        .body(Body::empty())
        .unwrap();
    let stale_token_resp = app.clone().oneshot(stale_token_req).await.unwrap();
    assert_eq!(stale_token_resp.status(), StatusCode::UNAUTHORIZED);

    let login_req = Request::builder()
        .uri("/api/auth/login")
        .method("POST")
        .header("Content-Type", "application/json")
        .body(Body::from(format!(
            r#"{{"email":"{email}","password":"password456"}}"#
        )))
        .unwrap();
    let login_resp = app.oneshot(login_req).await.unwrap();
    assert_eq!(login_resp.status(), StatusCode::OK);
}

#[tokio::test]
async fn local_reregister_resets_password_when_database_available() {
    let Some(state) = pg_test_app_state().await else {
        return;
    };
    let app = build_router(state);
    let email = format!("local-reset-{}@example.test", Uuid::new_v4());
    let register_req = Request::builder()
        .uri("/api/auth/register")
        .method("POST")
        .header("Content-Type", "application/json")
        .body(Body::from(register_body(&email, "Local Reset User")))
        .unwrap();
    let register_resp = app.clone().oneshot(register_req).await.unwrap();
    assert_eq!(register_resp.status(), StatusCode::CREATED);

    let previous = env::var("NEXT_PUBLIC_DEV_OWNER_USER_ID").ok();
    unsafe {
        env::set_var(
            "NEXT_PUBLIC_DEV_OWNER_USER_ID",
            "00000000-0000-0000-0000-000000000001",
        );
    }

    // Desktop cold boot: credential file regenerated → new random password →
    // re-register with local:true must reset, not 409.
    let re_register_req = Request::builder()
        .uri("/api/auth/register")
        .method("POST")
        .header("Content-Type", "application/json")
        .body(Body::from(format!(
            r#"{{"email":"{email}","password":"password456","full_name":"Local Reset User","terms_version":"{}","privacy_version":"{}","local":true}}"#,
            app_core::PUBLISHED_TERMS_VERSION,
            app_core::PUBLISHED_PRIVACY_VERSION,
        )))
        .unwrap();
    let re_register_resp = app.clone().oneshot(re_register_req).await.unwrap();
    assert_eq!(re_register_resp.status(), StatusCode::OK);
    let re_register_body = to_bytes(re_register_resp.into_body(), usize::MAX)
        .await
        .unwrap();
    let re_register_payload: serde_json::Value = serde_json::from_slice(&re_register_body).unwrap();
    assert!(
        re_register_payload["data"]["token"]
            .as_str()
            .is_some_and(|token| !token.is_empty())
    );

    let login_req = Request::builder()
        .uri("/api/auth/login")
        .method("POST")
        .header("Content-Type", "application/json")
        .body(Body::from(format!(
            r#"{{"email":"{email}","password":"password456"}}"#
        )))
        .unwrap();
    let login_resp = app.clone().oneshot(login_req).await.unwrap();
    assert_eq!(login_resp.status(), StatusCode::OK);

    let old_password_req = Request::builder()
        .uri("/api/auth/login")
        .method("POST")
        .header("Content-Type", "application/json")
        .body(Body::from(format!(
            r#"{{"email":"{email}","password":"password123"}}"#
        )))
        .unwrap();
    let old_password_resp = app.oneshot(old_password_req).await.unwrap();
    assert_eq!(old_password_resp.status(), StatusCode::UNAUTHORIZED);

    if let Some(value) = previous {
        unsafe {
            env::set_var("NEXT_PUBLIC_DEV_OWNER_USER_ID", value);
        }
    } else {
        unsafe {
            env::remove_var("NEXT_PUBLIC_DEV_OWNER_USER_ID");
        }
    }
}

#[tokio::test]
async fn register_still_conflicts_for_existing_email_without_local_flag() {
    let Some(state) = pg_test_app_state().await else {
        return;
    };
    let app = build_router(state);
    let email = format!("conflict-{}@example.test", Uuid::new_v4());
    let register_req = Request::builder()
        .uri("/api/auth/register")
        .method("POST")
        .header("Content-Type", "application/json")
        .body(Body::from(register_body(&email, "Conflict User")))
        .unwrap();
    let register_resp = app.clone().oneshot(register_req).await.unwrap();
    assert_eq!(register_resp.status(), StatusCode::CREATED);

    // Even with the local deployment env present, cloud-shaped requests
    // (no local:true) must keep getting the plain 409.
    let previous = env::var("NEXT_PUBLIC_DEV_OWNER_USER_ID").ok();
    unsafe {
        env::set_var(
            "NEXT_PUBLIC_DEV_OWNER_USER_ID",
            "00000000-0000-0000-0000-000000000001",
        );
    }
    let duplicate_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/auth/register")
                .method("POST")
                .header("Content-Type", "application/json")
                .body(Body::from(register_body(&email, "Conflict User")))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(duplicate_resp.status(), StatusCode::CONFLICT);

    if let Some(value) = previous {
        unsafe {
            env::set_var("NEXT_PUBLIC_DEV_OWNER_USER_ID", value);
        }
    } else {
        unsafe {
            env::remove_var("NEXT_PUBLIC_DEV_OWNER_USER_ID");
        }
    }
}

#[tokio::test]
async fn login_returns_distinct_codes_for_missing_account_and_wrong_password() {
    let Some(state) = pg_test_app_state().await else {
        return;
    };
    let app = build_router(state);
    let missing_email = format!("missing-{}@example.test", Uuid::new_v4());
    let missing_login_req = Request::builder()
        .uri("/api/auth/login")
        .method("POST")
        .header("Content-Type", "application/json")
        .body(Body::from(format!(
            r#"{{"email":"{missing_email}","password":"password123"}}"#
        )))
        .unwrap();
    let missing_login_resp = app.clone().oneshot(missing_login_req).await.unwrap();
    assert_eq!(missing_login_resp.status(), StatusCode::UNAUTHORIZED);
    let missing_login_body = to_bytes(missing_login_resp.into_body(), usize::MAX)
        .await
        .unwrap();
    let missing_login_payload: serde_json::Value =
        serde_json::from_slice(&missing_login_body).unwrap();
    assert_eq!(
        missing_login_payload["error"].as_str(),
        Some("account_not_registered")
    );

    let email = format!("wrong-password-{}@example.test", Uuid::new_v4());
    let register_req = Request::builder()
        .uri("/api/auth/register")
        .method("POST")
        .header("Content-Type", "application/json")
        .body(Body::from(register_body(&email, "Password User")))
        .unwrap();
    let register_resp = app.clone().oneshot(register_req).await.unwrap();
    assert_eq!(register_resp.status(), StatusCode::CREATED);

    let wrong_password_req = Request::builder()
        .uri("/api/auth/login")
        .method("POST")
        .header("Content-Type", "application/json")
        .body(Body::from(format!(
            r#"{{"email":"{email}","password":"wrong-password"}}"#
        )))
        .unwrap();
    let wrong_password_resp = app.oneshot(wrong_password_req).await.unwrap();
    assert_eq!(wrong_password_resp.status(), StatusCode::UNAUTHORIZED);
    let wrong_password_body = to_bytes(wrong_password_resp.into_body(), usize::MAX)
        .await
        .unwrap();
    let wrong_password_payload: serde_json::Value =
        serde_json::from_slice(&wrong_password_body).unwrap();
    assert_eq!(
        wrong_password_payload["error"].as_str(),
        Some("invalid_password")
    );
}

#[tokio::test]
async fn logout_invalidates_existing_token_when_database_available() {
    let Some(state) = pg_test_app_state().await else {
        return;
    };
    let app = build_router(state);
    let email = format!("logout-{}@example.test", Uuid::new_v4());
    let register_req = Request::builder()
        .uri("/api/auth/register")
        .method("POST")
        .header("Content-Type", "application/json")
        .body(Body::from(register_body(&email, "Logout User")))
        .unwrap();
    let register_resp = app.clone().oneshot(register_req).await.unwrap();
    assert_eq!(register_resp.status(), StatusCode::CREATED);
    let register_body = to_bytes(register_resp.into_body(), usize::MAX)
        .await
        .unwrap();
    let register_payload: serde_json::Value = serde_json::from_slice(&register_body).unwrap();
    let token = register_payload["data"]["token"]
        .as_str()
        .unwrap()
        .to_string();

    let logout_req = Request::builder()
        .uri("/api/auth/logout")
        .method("POST")
        .header("Content-Type", "application/json")
        .header("Authorization", format!("Bearer {token}"))
        .body(Body::from(r#"{}"#))
        .unwrap();
    let logout_resp = app.clone().oneshot(logout_req).await.unwrap();
    assert_eq!(logout_resp.status(), StatusCode::OK);

    let me_req = Request::builder()
        .uri("/api/auth/me")
        .method("GET")
        .header("Authorization", format!("Bearer {token}"))
        .body(Body::empty())
        .unwrap();
    let me_resp = app.oneshot(me_req).await.unwrap();
    assert_eq!(me_resp.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn password_reset_code_flow_allows_login_with_new_secret_when_database_available() {
    let Some(state) = pg_test_app_state().await else {
        return;
    };
    let app = build_router(state);
    let email = format!("reset-{}@example.test", Uuid::new_v4());
    let register_req = Request::builder()
        .uri("/api/auth/register")
        .method("POST")
        .header("Content-Type", "application/json")
        .body(Body::from(register_body(&email, "Reset User")))
        .unwrap();
    let register_resp = app.clone().oneshot(register_req).await.unwrap();
    assert_eq!(register_resp.status(), StatusCode::CREATED);

    let send_req = Request::builder()
        .uri("/api/auth/reset/send-code")
        .method("POST")
        .header("Content-Type", "application/json")
        .body(Body::from(format!(r#"{{"email":"{email}"}}"#)))
        .unwrap();
    let send_resp = app.clone().oneshot(send_req).await.unwrap();
    assert_eq!(send_resp.status(), StatusCode::ACCEPTED);
    let send_body = to_bytes(send_resp.into_body(), usize::MAX).await.unwrap();
    let send_payload: serde_json::Value = serde_json::from_slice(&send_body).unwrap();
    let code = send_payload["debug_code"]
        .as_str()
        .expect("test mode should expose debug code")
        .to_string();

    let verify_req = Request::builder()
        .uri("/api/auth/reset/verify-code")
        .method("POST")
        .header("Content-Type", "application/json")
        .body(Body::from(format!(
            r#"{{"email":"{email}","code":"{code}"}}"#
        )))
        .unwrap();
    let verify_resp = app.clone().oneshot(verify_req).await.unwrap();
    assert_eq!(verify_resp.status(), StatusCode::OK);
    let verify_body = to_bytes(verify_resp.into_body(), usize::MAX).await.unwrap();
    let verify_payload: serde_json::Value = serde_json::from_slice(&verify_body).unwrap();
    let reset_ticket = verify_payload["data"]["reset_ticket"]
        .as_str()
        .expect("verify flow should return reset ticket")
        .to_string();

    let confirm_req = Request::builder()
        .uri("/api/auth/reset/confirm")
        .method("POST")
        .header("Content-Type", "application/json")
        .body(Body::from(format!(
            r#"{{"reset_ticket":"{reset_ticket}","new_password":"password456"}}"#
        )))
        .unwrap();
    let confirm_resp = app.clone().oneshot(confirm_req).await.unwrap();
    assert_eq!(confirm_resp.status(), StatusCode::OK);

    let login_req = Request::builder()
        .uri("/api/auth/login")
        .method("POST")
        .header("Content-Type", "application/json")
        .body(Body::from(format!(
            r#"{{"email":"{email}","password":"password456"}}"#
        )))
        .unwrap();
    let login_resp = app.oneshot(login_req).await.unwrap();
    assert_eq!(login_resp.status(), StatusCode::OK);
}

#[tokio::test]
async fn auth_register_writes_product_event_when_database_available() {
    let Some(state) = pg_test_app_state().await else {
        return;
    };
    let app = build_router(state.clone());
    let email = format!("event-{}@example.test", uuid::Uuid::new_v4());

    let req = Request::builder()
        .uri("/api/auth/register")
        .method("POST")
        .header("Content-Type", "application/json")
        .body(Body::from(register_body(&email, "Events User")))
        .unwrap();
    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::CREATED);
}

#[tokio::test]
async fn auth_register_records_first_touch_marketing_when_database_available() {
    let Some(state) = pg_test_app_state().await else {
        return;
    };
    let Some(database_url) = std::env::var("DATABASE_URL").ok() else {
        return;
    };
    let app = build_router(state);
    let email = format!("attribution-{}@example.test", uuid::Uuid::new_v4());
    // 唯一 campaign 值：断言只命中本次注册写入的那条事件。
    let campaign = format!("signup-{}", uuid::Uuid::new_v4());

    let req = Request::builder()
        .uri("/api/auth/register")
        .method("POST")
        .header("Content-Type", "application/json")
        .body(Body::from(format!(
            r#"{{"email":"{email}","password":"password123","full_name":"Attributed","terms_version":"{}","privacy_version":"{}","marketing":{{"utm_source":"portal","utm_medium":"hero","utm_campaign":"{campaign}","landing_path":"/scenarios/pdf-qa","referrer":"https://www.google.com"}}}}"#,
            app_core::PUBLISHED_TERMS_VERSION,
            app_core::PUBLISHED_PRIVACY_VERSION,
        )))
        .unwrap();
    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::CREATED);

    let pool = sqlx::PgPool::connect(&database_url).await.unwrap();
    let metadata: serde_json::Value = sqlx::query_scalar(
        "select metadata from product_events \
         where event_name = 'user_registered' and metadata->>'utm_campaign' = $1 \
         order by event_time desc limit 1",
    )
    .bind(&campaign)
    .fetch_one(&pool)
    .await
    .expect("registration event carries marketing metadata");

    assert_eq!(metadata["utm_source"].as_str(), Some("portal"));
    assert_eq!(metadata["utm_medium"].as_str(), Some("hero"));
    assert_eq!(metadata["landing_path"].as_str(), Some("/scenarios/pdf-qa"));
    assert_eq!(
        metadata["referrer"].as_str(),
        Some("https://www.google.com")
    );
    assert_eq!(metadata["email_domain"].as_str(), Some("example.test"));
}

#[tokio::test]
async fn auth_register_rejects_stale_legal_versions_when_database_available() {
    let Some(state) = pg_test_app_state().await else {
        return;
    };
    let app = build_router(state);
    let email = format!("stale-legal-{}@example.test", uuid::Uuid::new_v4());

    let req = Request::builder()
        .uri("/api/auth/register")
        .method("POST")
        .header("Content-Type", "application/json")
        .body(Body::from(format!(
            r#"{{"email":"{email}","password":"password123","full_name":"Stale","terms_version":"2025-01-01","privacy_version":"{}"}}"#,
            app_core::PUBLISHED_PRIVACY_VERSION
        )))
        .unwrap();
    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let payload: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(payload["error"].as_str(), Some("invalid_terms_version"));
}

#[tokio::test]
async fn auth_register_requires_legal_versions_when_database_available() {
    let Some(state) = pg_test_app_state().await else {
        return;
    };
    let app = build_router(state);
    let email = format!("missing-legal-{}@example.test", uuid::Uuid::new_v4());

    let req = Request::builder()
        .uri("/api/auth/register")
        .method("POST")
        .header("Content-Type", "application/json")
        .body(Body::from(format!(
            r#"{{"email":"{email}","password":"password123","full_name":"No Legal"}}"#
        )))
        .unwrap();
    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let payload: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(payload["error"].as_str(), Some("consent_required"));
}

#[tokio::test]
async fn auth_legal_acceptance_records_payment_context_when_database_available() {
    let Some(state) = pg_test_app_state().await else {
        return;
    };
    let app = build_router(state.clone());
    let email = format!("legal-pay-{}@example.test", uuid::Uuid::new_v4());

    let register_req = Request::builder()
        .uri("/api/auth/register")
        .method("POST")
        .header("Content-Type", "application/json")
        .body(Body::from(register_body(&email, "Payment User")))
        .unwrap();
    let register_resp = app.clone().oneshot(register_req).await.unwrap();
    assert_eq!(register_resp.status(), StatusCode::CREATED);
    let register_body = to_bytes(register_resp.into_body(), usize::MAX)
        .await
        .unwrap();
    let register_payload: serde_json::Value = serde_json::from_slice(&register_body).unwrap();
    let token = register_payload["data"]["token"]
        .as_str()
        .unwrap()
        .to_string();

    let legal_req = Request::builder()
        .uri("/api/auth/legal-acceptance")
        .method("POST")
        .header("Content-Type", "application/json")
        .header("Authorization", format!("Bearer {token}"))
        .body(Body::from(format!(
            r#"{{"terms_version":"{}","privacy_version":"{}","context":"payment"}}"#,
            app_core::PUBLISHED_TERMS_VERSION,
            app_core::PUBLISHED_PRIVACY_VERSION,
        )))
        .unwrap();
    let legal_resp = app.oneshot(legal_req).await.unwrap();
    assert_eq!(legal_resp.status(), StatusCode::CREATED);

    let user_id = uuid::Uuid::parse_str(
        register_payload["data"]["user"]["id"]
            .as_str()
            .expect("user id"),
    )
    .expect("uuid");
    let pool = state.postgres_pool().expect("postgres pool");
    let row = sqlx::query_as::<_, (String, String, String)>(
        "SELECT context, terms_version, privacy_version
         FROM legal_acceptances
         WHERE user_id = $1
         ORDER BY accepted_at DESC
         LIMIT 1",
    )
    .bind(user_id)
    .fetch_one(pool)
    .await
    .expect("payment legal acceptance row");
    assert_eq!(row.0, "payment");
    assert_eq!(row.1, app_core::PUBLISHED_TERMS_VERSION);
    assert_eq!(row.2, app_core::PUBLISHED_PRIVACY_VERSION);
}

#[tokio::test]
async fn auth_legal_status_needs_re_acceptance_when_acceptance_missing_when_database_available() {
    let Some(state) = pg_test_app_state().await else {
        return;
    };
    let app = build_router(state.clone());
    let email = format!("legal-missing-{}@example.test", uuid::Uuid::new_v4());

    let register_req = Request::builder()
        .uri("/api/auth/register")
        .method("POST")
        .header("Content-Type", "application/json")
        .body(Body::from(register_body(&email, "Missing Acceptance User")))
        .unwrap();
    let register_resp = app.clone().oneshot(register_req).await.unwrap();
    assert_eq!(register_resp.status(), StatusCode::CREATED);
    let register_body_bytes = to_bytes(register_resp.into_body(), usize::MAX)
        .await
        .unwrap();
    let register_payload: serde_json::Value = serde_json::from_slice(&register_body_bytes).unwrap();
    let token = register_payload["data"]["token"]
        .as_str()
        .unwrap()
        .to_string();
    let user_id = uuid::Uuid::parse_str(
        register_payload["data"]["user"]["id"]
            .as_str()
            .expect("user id"),
    )
    .expect("uuid");

    let pool = state.postgres_pool().expect("postgres pool");
    sqlx::query("DELETE FROM legal_acceptances WHERE user_id = $1")
        .bind(user_id)
        .execute(pool)
        .await
        .expect("delete legal acceptances");

    let status_req = Request::builder()
        .uri("/api/auth/legal-status")
        .method("GET")
        .header("Authorization", format!("Bearer {token}"))
        .body(Body::empty())
        .unwrap();
    let status_resp = app.oneshot(status_req).await.unwrap();
    assert_eq!(status_resp.status(), StatusCode::OK);
    let status_body = to_bytes(status_resp.into_body(), usize::MAX).await.unwrap();
    let status_payload: serde_json::Value = serde_json::from_slice(&status_body).unwrap();
    assert_eq!(status_payload["data"]["needs_re_acceptance"], json!(true));
}

#[tokio::test]
async fn auth_legal_acceptance_records_re_acceptance_context_when_database_available() {
    let Some(state) = pg_test_app_state().await else {
        return;
    };
    let app = build_router(state.clone());
    let email = format!("legal-reaccept-{}@example.test", uuid::Uuid::new_v4());

    let register_req = Request::builder()
        .uri("/api/auth/register")
        .method("POST")
        .header("Content-Type", "application/json")
        .body(Body::from(register_body(&email, "Reaccept User")))
        .unwrap();
    let register_resp = app.clone().oneshot(register_req).await.unwrap();
    assert_eq!(register_resp.status(), StatusCode::CREATED);
    let register_body_bytes = to_bytes(register_resp.into_body(), usize::MAX)
        .await
        .unwrap();
    let register_payload: serde_json::Value = serde_json::from_slice(&register_body_bytes).unwrap();
    let token = register_payload["data"]["token"]
        .as_str()
        .unwrap()
        .to_string();
    let user_id = uuid::Uuid::parse_str(
        register_payload["data"]["user"]["id"]
            .as_str()
            .expect("user id"),
    )
    .expect("uuid");

    let pool = state.postgres_pool().expect("postgres pool");
    sqlx::query("DELETE FROM legal_acceptances WHERE user_id = $1")
        .bind(user_id)
        .execute(pool)
        .await
        .expect("delete legal acceptances");

    let legal_req = Request::builder()
        .uri("/api/auth/legal-acceptance")
        .method("POST")
        .header("Content-Type", "application/json")
        .header("Authorization", format!("Bearer {token}"))
        .body(Body::from(format!(
            r#"{{"terms_version":"{}","privacy_version":"{}","context":"re_acceptance"}}"#,
            app_core::PUBLISHED_TERMS_VERSION,
            app_core::PUBLISHED_PRIVACY_VERSION,
        )))
        .unwrap();
    let legal_resp = app.clone().oneshot(legal_req).await.unwrap();
    assert_eq!(legal_resp.status(), StatusCode::CREATED);

    let status_req = Request::builder()
        .uri("/api/auth/legal-status")
        .method("GET")
        .header("Authorization", format!("Bearer {token}"))
        .body(Body::empty())
        .unwrap();
    let status_resp = app.oneshot(status_req).await.unwrap();
    assert_eq!(status_resp.status(), StatusCode::OK);
    let status_body = to_bytes(status_resp.into_body(), usize::MAX).await.unwrap();
    let status_payload: serde_json::Value = serde_json::from_slice(&status_body).unwrap();
    assert_eq!(status_payload["data"]["needs_re_acceptance"], json!(false));
}

#[tokio::test]
async fn auth_legal_acceptance_rejects_stale_privacy_version_when_database_available() {
    let Some(state) = pg_test_app_state().await else {
        return;
    };
    let app = build_router(state);
    let email = format!("legal-stale-privacy-{}@example.test", uuid::Uuid::new_v4());

    let register_req = Request::builder()
        .uri("/api/auth/register")
        .method("POST")
        .header("Content-Type", "application/json")
        .body(Body::from(register_body(&email, "Stale Privacy User")))
        .unwrap();
    let register_resp = app.clone().oneshot(register_req).await.unwrap();
    assert_eq!(register_resp.status(), StatusCode::CREATED);
    let register_body_bytes = to_bytes(register_resp.into_body(), usize::MAX)
        .await
        .unwrap();
    let register_payload: serde_json::Value = serde_json::from_slice(&register_body_bytes).unwrap();
    let token = register_payload["data"]["token"]
        .as_str()
        .unwrap()
        .to_string();

    let legal_req = Request::builder()
        .uri("/api/auth/legal-acceptance")
        .method("POST")
        .header("Content-Type", "application/json")
        .header("Authorization", format!("Bearer {token}"))
        .body(Body::from(format!(
            r#"{{"terms_version":"{}","privacy_version":"2025-01-01","context":"payment"}}"#,
            app_core::PUBLISHED_TERMS_VERSION,
        )))
        .unwrap();
    let legal_resp = app.oneshot(legal_req).await.unwrap();
    assert_eq!(legal_resp.status(), StatusCode::BAD_REQUEST);
    let legal_body = to_bytes(legal_resp.into_body(), usize::MAX).await.unwrap();
    let legal_payload: serde_json::Value = serde_json::from_slice(&legal_body).unwrap();
    assert_eq!(
        legal_payload["error"].as_str(),
        Some("invalid_privacy_version")
    );
}

#[tokio::test]
async fn auth_legal_status_reflects_current_acceptance_when_database_available() {
    let Some(state) = pg_test_app_state().await else {
        return;
    };
    let app = build_router(state);
    let email = format!("legal-status-{}@example.test", uuid::Uuid::new_v4());

    let register_req = Request::builder()
        .uri("/api/auth/register")
        .method("POST")
        .header("Content-Type", "application/json")
        .body(Body::from(register_body(&email, "Status User")))
        .unwrap();
    let register_resp = app.clone().oneshot(register_req).await.unwrap();
    assert_eq!(register_resp.status(), StatusCode::CREATED);
    let register_body = to_bytes(register_resp.into_body(), usize::MAX)
        .await
        .unwrap();
    let register_payload: serde_json::Value = serde_json::from_slice(&register_body).unwrap();
    let token = register_payload["data"]["token"]
        .as_str()
        .unwrap()
        .to_string();

    let status_req = Request::builder()
        .uri("/api/auth/legal-status")
        .method("GET")
        .header("Authorization", format!("Bearer {token}"))
        .body(Body::empty())
        .unwrap();
    let status_resp = app.oneshot(status_req).await.unwrap();
    assert_eq!(status_resp.status(), StatusCode::OK);
    let status_body = to_bytes(status_resp.into_body(), usize::MAX).await.unwrap();
    let status_payload: serde_json::Value = serde_json::from_slice(&status_body).unwrap();
    assert_eq!(status_payload["data"]["needs_re_acceptance"], json!(false));
    assert_eq!(
        status_payload["data"]["published_terms_version"].as_str(),
        Some(app_core::PUBLISHED_TERMS_VERSION)
    );
}

#[tokio::test]
async fn anonymous_share_chat_on_public_workspace_uses_owner_auth_scope() {
    let Some(state) = pg_test_app_state().await else {
        return;
    };
    let app = build_router(state.clone());
    let email = format!("share-chat-{}@example.test", uuid::Uuid::new_v4());

    let register_req = Request::builder()
        .uri("/api/auth/register")
        .method("POST")
        .header("Content-Type", "application/json")
        .body(Body::from(register_body(&email, "Share Chat User")))
        .unwrap();
    let register_resp = app.clone().oneshot(register_req).await.unwrap();
    assert_eq!(register_resp.status(), StatusCode::CREATED);
    let register_body = to_bytes(register_resp.into_body(), usize::MAX)
        .await
        .unwrap();
    let register_payload: serde_json::Value = serde_json::from_slice(&register_body).unwrap();
    let token = register_payload["data"]["token"]
        .as_str()
        .unwrap()
        .to_string();
    let claims = verify_jwt(&token).expect("jwt should decode");
    let user_id = Uuid::parse_str(&claims.sub).unwrap();
    let owner_user_id = Uuid::parse_str(&claims.owner_user_id).unwrap();

    let notebook_req = Request::builder()
        .uri("/api/v1/workspaces")
        .method("POST")
        .header("Content-Type", "application/json")
        .header("Authorization", format!("Bearer {token}"))
        .body(Body::from(
            r#"{"name":"Shared Chat Workspace","description":""}"#,
        ))
        .unwrap();
    let notebook_resp = app.clone().oneshot(notebook_req).await.unwrap();
    assert_eq!(notebook_resp.status(), StatusCode::CREATED);
    let notebook_body = to_bytes(notebook_resp.into_body(), usize::MAX)
        .await
        .unwrap();
    let notebook: serde_json::Value = serde_json::from_slice(&notebook_body).unwrap();
    let workspace_id = notebook["workspace"]["id"].as_str().unwrap().to_string();

    let owner_auth = contracts::auth_runtime::AuthContext::new(
        contracts::auth_runtime::UserId::from(owner_user_id),
        contracts::auth_runtime::SubjectKind::User,
    )
    .with_actor_id(contracts::auth_runtime::ActorId::new(user_id));

    // Mark workspace public + share_enabled so anonymous chat is allowed (ADR-0010).
    let _ = avrag_share::ShareService::new(state.share_store().expect("pg expected"))
        .update_share_settings(
            &owner_auth,
            &workspace_id,
            Some("public"),
            Some(false),
            None,
            None,
        )
        .await;

    let share_token = avrag_share::ShareService::new(state.share_store().expect("pg expected"))
        .create_share_token(
            &owner_auth,
            &workspace_id,
            avrag_share::AccessLevel::Read,
            None,
        )
        .await
        .expect("share token should create");

    // link mode still requires login
    let _ = avrag_share::ShareService::new(state.share_store().expect("pg expected"))
        .update_share_settings(
            &owner_auth,
            &workspace_id,
            Some("link"),
            Some(false),
            None,
            None,
        )
        .await;
    let chat_req_link = Request::builder()
        .uri("/api/v1/chat")
        .method("POST")
        .header("Content-Type", "application/json")
        .body(Body::from(format!(
            r#"{{"query":"hello shared","workspace_id":"{workspace_id}","agent_type":"chat","source_type":"share","source_token":"{share_token}","doc_scope":[],"messages":[],"stream":false}}"#
        )))
        .unwrap();
    let chat_resp_link = app.clone().oneshot(chat_req_link).await.unwrap();
    assert_eq!(chat_resp_link.status(), StatusCode::UNAUTHORIZED);

    // public allows anonymous (may fail later in pipeline for missing LLM; must not be login_required)
    let _ = avrag_share::ShareService::new(state.share_store().expect("pg expected"))
        .update_share_settings(
            &owner_auth,
            &workspace_id,
            Some("public"),
            Some(false),
            None,
            None,
        )
        .await;
    let chat_req = Request::builder()
        .uri("/api/v1/chat")
        .method("POST")
        .header("Content-Type", "application/json")
        .body(Body::from(format!(
            r#"{{"query":"hello public share","workspace_id":"{workspace_id}","agent_type":"chat","source_type":"share","source_token":"{share_token}","doc_scope":[],"messages":[],"stream":false}}"#
        )))
        .unwrap();
    let chat_resp = app.clone().oneshot(chat_req).await.unwrap();
    let chat_body = to_bytes(chat_resp.into_body(), usize::MAX).await.unwrap();
    let chat_payload: serde_json::Value = serde_json::from_slice(&chat_body).unwrap();
    assert_ne!(
        chat_payload["error"].as_str(),
        Some("login_required"),
        "public share chat must not require visitor login: {chat_payload}"
    );

    let sessions = state.agent().list_sessions(Some(&workspace_id)).await;
    assert!(sessions.is_empty());
}

#[tokio::test]
async fn public_user_shares_requires_opt_in_and_lists_active_shares_when_database_available() {
    let Some(state) = pg_test_app_state().await else {
        return;
    };
    let app = build_router(state.clone());
    let email = format!("public-shares-{}@example.test", Uuid::new_v4());

    let register_req = Request::builder()
        .uri("/api/auth/register")
        .method("POST")
        .header("Content-Type", "application/json")
        .body(Body::from(register_body(&email, "Public Shares User")))
        .unwrap();
    let register_resp = app.clone().oneshot(register_req).await.unwrap();
    assert_eq!(register_resp.status(), StatusCode::CREATED);
    let register_body = to_bytes(register_resp.into_body(), usize::MAX)
        .await
        .unwrap();
    let register_payload: serde_json::Value = serde_json::from_slice(&register_body).unwrap();
    let token = register_payload["data"]["token"]
        .as_str()
        .unwrap()
        .to_string();
    let claims = verify_jwt(&token).expect("jwt should decode");
    let user_id = Uuid::parse_str(&claims.sub).unwrap();
    let owner_user_id = Uuid::parse_str(&claims.owner_user_id).unwrap();

    // Flag defaults to off → 404 envelope, no auth required.
    let shares_req = Request::builder()
        .uri(format!("/api/public/users/{user_id}/shares"))
        .method("GET")
        .body(Body::empty())
        .unwrap();
    let shares_resp = app.clone().oneshot(shares_req).await.unwrap();
    assert_eq!(shares_resp.status(), StatusCode::NOT_FOUND);
    let shares_body = to_bytes(shares_resp.into_body(), usize::MAX).await.unwrap();
    let shares_payload: serde_json::Value = serde_json::from_slice(&shares_body).unwrap();
    assert_eq!(shares_payload["success"].as_bool(), Some(false));
    assert!(shares_payload["error"].is_string());

    // Unknown user → 404 as well.
    let missing_req = Request::builder()
        .uri(format!("/api/public/users/{}/shares", Uuid::new_v4()))
        .method("GET")
        .body(Body::empty())
        .unwrap();
    let missing_resp = app.clone().oneshot(missing_req).await.unwrap();
    assert_eq!(missing_resp.status(), StatusCode::NOT_FOUND);

    // Opt in via profile update; the DTO exposes the flag.
    let update_req = Request::builder()
        .uri("/api/auth/profile")
        .method("PUT")
        .header("Content-Type", "application/json")
        .header("Authorization", format!("Bearer {token}"))
        .body(Body::from(
            r#"{"full_name":"Public Shares User","public_profile_enabled":true}"#,
        ))
        .unwrap();
    let update_resp = app.clone().oneshot(update_req).await.unwrap();
    assert_eq!(update_resp.status(), StatusCode::OK);
    let update_body = to_bytes(update_resp.into_body(), usize::MAX).await.unwrap();
    let update_payload: serde_json::Value = serde_json::from_slice(&update_body).unwrap();
    assert_eq!(
        update_payload["data"]["user"]["public_profile_enabled"].as_bool(),
        Some(true)
    );

    // Flag on → 200 with owner card + (initially empty) share list.
    let shares_req = Request::builder()
        .uri(format!("/api/public/users/{user_id}/shares"))
        .method("GET")
        .body(Body::empty())
        .unwrap();
    let shares_resp = app.clone().oneshot(shares_req).await.unwrap();
    assert_eq!(shares_resp.status(), StatusCode::OK);
    let shares_body = to_bytes(shares_resp.into_body(), usize::MAX).await.unwrap();
    let shares_payload: serde_json::Value = serde_json::from_slice(&shares_body).unwrap();
    assert_eq!(shares_payload["success"].as_bool(), Some(true));
    assert_eq!(
        shares_payload["data"]["owner"]["display_name"].as_str(),
        Some("Public Shares User")
    );
    assert_eq!(
        shares_payload["data"]["owner"]["profile_enabled"].as_bool(),
        Some(true)
    );
    assert_eq!(
        shares_payload["data"]["shares"].as_array().map(Vec::len),
        Some(0)
    );

    // Seed one active share (plus a revoked one and a second token on the same
    // workspace) directly through the share store.
    let workspace_req = Request::builder()
        .uri("/api/v1/workspaces")
        .method("POST")
        .header("Content-Type", "application/json")
        .header("Authorization", format!("Bearer {token}"))
        .body(Body::from(
            r#"{"name":"Public Shares Workspace","description":""}"#,
        ))
        .unwrap();
    let workspace_resp = app.clone().oneshot(workspace_req).await.unwrap();
    assert_eq!(workspace_resp.status(), StatusCode::CREATED);
    let workspace_body = to_bytes(workspace_resp.into_body(), usize::MAX)
        .await
        .unwrap();
    let workspace: serde_json::Value = serde_json::from_slice(&workspace_body).unwrap();
    let workspace_id = workspace["workspace"]["id"].as_str().unwrap().to_string();

    let owner_auth = contracts::auth_runtime::AuthContext::new(
        contracts::auth_runtime::UserId::from(owner_user_id),
        contracts::auth_runtime::SubjectKind::User,
    )
    .with_actor_id(contracts::auth_runtime::ActorId::new(user_id));
    let service = avrag_share::ShareService::new(state.share_store().expect("pg expected"));
    let share_token = service
        .create_share_token(
            &owner_auth,
            &workspace_id,
            avrag_share::AccessLevel::Read,
            None,
        )
        .await
        .expect("share token should create");
    let second_token = service
        .create_share_token(
            &owner_auth,
            &workspace_id,
            avrag_share::AccessLevel::Read,
            None,
        )
        .await
        .expect("second token should create");
    let revoked_token = service
        .create_share_token(
            &owner_auth,
            &workspace_id,
            avrag_share::AccessLevel::Read,
            None,
        )
        .await
        .expect("third token should create");
    service
        .revoke_token(&owner_auth, &revoked_token)
        .await
        .expect("revoke should succeed");

    // One row per workspace: revoked token excluded, duplicate tokens deduped.
    let shares_req = Request::builder()
        .uri(format!("/api/public/users/{user_id}/shares"))
        .method("GET")
        .body(Body::empty())
        .unwrap();
    let shares_resp = app.clone().oneshot(shares_req).await.unwrap();
    assert_eq!(shares_resp.status(), StatusCode::OK);
    let shares_body = to_bytes(shares_resp.into_body(), usize::MAX).await.unwrap();
    let shares_payload: serde_json::Value = serde_json::from_slice(&shares_body).unwrap();
    let shares = shares_payload["data"]["shares"]
        .as_array()
        .expect("shares array");
    assert_eq!(
        shares.len(),
        1,
        "expected one row per workspace: {shares_payload}"
    );
    let item = &shares[0];
    assert_eq!(item["workspace_id"].as_str(), Some(workspace_id.as_str()));
    assert_eq!(item["title"].as_str(), Some("Public Shares Workspace"));
    assert_eq!(item["access_level"].as_str(), Some("partial"));
    assert_eq!(item["allow_download"].as_bool(), Some(false));
    assert_eq!(item["source_count"].as_i64(), Some(0));
    let listed_token = item["share_token"].as_str().expect("share_token present");
    assert!(
        listed_token == share_token || listed_token == second_token,
        "listed token must be one of the active tokens"
    );
    assert_ne!(
        listed_token, revoked_token,
        "revoked token must not be listed"
    );
}

#[test]
fn jwt_roundtrip() {
    let user_id = Uuid::new_v4();
    let owner_user_id = Uuid::new_v4();
    let token = issue_jwt(&user_id, &owner_user_id);
    let claims = verify_jwt(&token).expect("token should be valid");
    assert_eq!(claims.sub, user_id.to_string());
    assert_eq!(claims.owner_user_id, owner_user_id.to_string());
    assert!(!claims.permissions.iter().any(|perm| perm == "admin"));
}

#[test]
fn jwt_org_admin_includes_admin_permission() {
    let user_id = Uuid::new_v4();
    let owner_user_id = Uuid::new_v4();
    let token =
        issue_jwt_for_auth_version(&user_id, &owner_user_id, 1, contracts::USER_ROLE_ORG_ADMIN);
    let claims = verify_jwt(&token).expect("token should be valid");
    assert!(claims.permissions.iter().any(|perm| perm == "admin"));
}

#[test]
fn jwt_agent_mint_preserves_identity_and_sets_kind() {
    use crate::lib_impl::router_core::{TOKEN_KIND_AGENT, reissue_agent_jwt_with_ttl};

    let user_id = Uuid::new_v4();
    let owner_user_id = Uuid::new_v4();
    let token = issue_jwt_for_auth_version(&user_id, &owner_user_id, 3, "user");
    let claims = verify_jwt(&token).expect("base token valid");
    let (short, _ttl) =
        reissue_agent_jwt_with_ttl(&claims, chrono::Duration::minutes(30)).expect("mint ok");
    let short_claims = verify_jwt(&short).expect("reissued token valid");
    assert_eq!(short_claims.sub, user_id.to_string());
    assert_eq!(short_claims.owner_user_id, owner_user_id.to_string());
    assert_eq!(short_claims.auth_version, 3);
    assert_eq!(short_claims.token_kind.as_deref(), Some(TOKEN_KIND_AGENT));
    assert!(short_claims.exp <= claims.exp);
    assert_ne!(short, token, "reissue must produce a new token string");
}

#[test]
fn jwt_agent_cannot_remint_from_agent_token() {
    use crate::lib_impl::router_core::{AgentMintError, reissue_agent_jwt_with_ttl};

    let user_id = Uuid::new_v4();
    let owner_user_id = Uuid::new_v4();
    let session = issue_jwt_for_auth_version(&user_id, &owner_user_id, 1, "user");
    let session_claims = verify_jwt(&session).unwrap();
    let (agent, _) =
        reissue_agent_jwt_with_ttl(&session_claims, chrono::Duration::minutes(10)).unwrap();
    let agent_claims = verify_jwt(&agent).unwrap();
    let err = reissue_agent_jwt_with_ttl(&agent_claims, chrono::Duration::hours(24))
        .expect_err("agent must not remint");
    assert_eq!(err, AgentMintError::AgentCannotRemint);
}

#[test]
fn jwt_agent_mint_capped_by_parent_exp() {
    use crate::lib_impl::router_core::reissue_agent_jwt_with_ttl;

    let user_id = Uuid::new_v4();
    let owner_user_id = Uuid::new_v4();
    // 24h session, request 24h agent — child exp must not exceed parent.
    let session = issue_jwt_for_auth_version(&user_id, &owner_user_id, 1, "user");
    let claims = verify_jwt(&session).unwrap();
    let (agent, ttl) =
        reissue_agent_jwt_with_ttl(&claims, chrono::Duration::hours(48)).expect("mint");
    let agent_claims = verify_jwt(&agent).unwrap();
    assert!(agent_claims.exp <= claims.exp);
    assert!(ttl <= chrono::Duration::hours(24) + chrono::Duration::minutes(1));
}
