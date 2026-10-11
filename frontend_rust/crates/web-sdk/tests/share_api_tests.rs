use web_sdk::{
    BrowserRestClient, TransportError, parse_share_token, parse_shared_workspace,
    public_user_shares_url, share_access_logs_url, share_analytics_url, share_settings_url,
    share_url, shared_kb_url,
};

#[test]
fn share_urls_are_canonical() {
    assert_eq!(
        share_url("http://x/", "ws-1"),
        "http://x/api/v1/workspaces/ws-1/share"
    );
    assert_eq!(
        share_settings_url("", "ws-1"),
        "/api/v1/workspaces/ws-1/share/settings"
    );
    assert_eq!(
        share_analytics_url("http://x", "ws-1"),
        "http://x/api/v1/workspaces/ws-1/share/analytics"
    );
    assert_eq!(
        share_access_logs_url("http://x", "ws-1"),
        "http://x/api/v1/workspaces/ws-1/share/access-logs"
    );
    assert_eq!(
        shared_kb_url("http://x", "tok-123"),
        "http://x/api/shared/kb/tok-123"
    );
    assert_eq!(
        public_user_shares_url("http://x", "u-123"),
        "http://x/api/public/users/u-123/shares"
    );
}

#[test]
fn parse_share_payloads() {
    let tok_raw = br#"{"share_token":"token-abc"}"#;
    let tok_resp = parse_share_token(tok_raw).expect("token");
    assert_eq!(tok_resp.share_token, "token-abc");

    let kb_raw = r#"{"success":true,"data":{
        "knowledge_base": {
            "id": "ws-1",
            "title": "公开知识库",
            "description": "公开资料"
        },
        "share": {
            "permission": "read_only",
            "allow_download": true,
            "scope": "full"
        },
        "sources": [
            {
                "id": "s-1",
                "file_name": "manual.pdf",
                "status": "completed"
            }
        ],
        "owner": {
            "display_name": "张工",
            "profile_enabled": true
        }
    }}"#;
    let kb_resp = parse_shared_workspace(kb_raw.as_bytes()).expect("kb");
    assert_eq!(kb_resp.knowledge_base.title, "公开知识库");
    assert_eq!(kb_resp.sources.len(), 1);
    assert!(kb_resp.owner.unwrap().profile_enabled);
}

#[test]
fn share_settings_parse_multi_token_wire() {
    // avrag-rs GET /share/settings 返回多 token 结构（裸 JSON，无 envelope）。
    let body = br#"{
        "access_level": "link",
        "allow_download": true,
        "anon_question_limit": 10,
        "member_question_limit": null,
        "share_tokens": [
            {"token":"tok-revoked","access_level":"read","expires_at":null,"revoked_at":"2026-09-01T00:00:00Z","access_count":5},
            {"token":"tok-live","access_level":"read","expires_at":"2027-01-01T00:00:00Z","revoked_at":null,"access_count":3}
        ],
        "members": []
    }"#;
    let settings = web_sdk::parse_share_settings(body).expect("settings");
    assert_eq!(settings.share_token, "tok-live");
    assert_eq!(settings.access_level, "link");
    assert_eq!(settings.expires_at.as_deref(), Some("2027-01-01T00:00:00Z"));
    assert!(settings.allow_download);

    let empty = web_sdk::parse_share_settings(
        br#"{"access_level":"private","allow_download":false,"anon_question_limit":10,"member_question_limit":null,"share_tokens":[],"members":[]}"#,
    )
    .expect("empty");
    assert!(empty.share_token.is_empty());
}

#[test]
fn share_analytics_and_logs_parse_wire_arrays() {
    // 后端返回裸数组：analytics 按 token 聚合；access-logs 的 accessed_at 为 epoch 秒。
    let analytics = web_sdk::parse_share_analytics(
        br#"[{"token":"t1","access_level":"read","total_views":7,"last_accessed_at":1756965600,"created_at":"2026-09-04T00:00:00Z"},
             {"token":"t2","access_level":"read","total_views":3,"last_accessed_at":null,"created_at":"2026-09-05T00:00:00Z"}]"#,
    )
    .expect("analytics");
    assert_eq!(analytics.total_views, 10);
    assert_eq!(analytics.total_unique_visitors, 2);
    assert_eq!(analytics.views_by_day.get("2026-09-04"), Some(&7));

    let logs = web_sdk::parse_access_logs(
        br#"[{"id":"l1","workspace_id":"ws-1","share_token":"t1","action":"view","accessed_at":1756965600}]"#,
    )
    .expect("logs");
    assert_eq!(logs.logs.len(), 1);
    assert_eq!(logs.logs[0].accessed_at, "1756965600");
    assert_eq!(logs.logs[0].action, "view");
}

#[test]
fn share_settings_wire_robustness() {
    // 后端新增字段不破坏前端（serde 忽略未知键）。
    let extra = web_sdk::parse_share_settings(
        br#"{"access_level":"link","allow_download":true,"share_tokens":[],"members":[],"future_field":{"nested":[1]},"another":"x"}"#,
    )
    .expect("extra fields");
    assert_eq!(extra.access_level, "link");

    // 全部撤销 → 回落首个 token，过期/撤销态仍可展示。
    let all_revoked = web_sdk::parse_share_settings(
        br#"{"access_level":"link","allow_download":true,"share_tokens":[{"token":"tok-old","expires_at":null,"revoked_at":"2026-01-01T00:00:00Z"}],"members":[]}"#,
    )
    .expect("all revoked");
    assert_eq!(all_revoked.share_token, "tok-old");

    // share_tokens 键缺省 → 空 token，不报错。
    let missing = web_sdk::parse_share_settings(
        br#"{"access_level":"private","allow_download":false}"#,
    )
    .expect("missing tokens key");
    assert!(missing.share_token.is_empty());

    // 键序无关。
    let shuffled = web_sdk::parse_share_settings(
        br#"{"members":[],"share_tokens":[{"revoked_at":null,"expires_at":"2030-01-01T00:00:00Z","token":"tok-z","access_count":0,"access_level":"read"}],"allow_download":false,"access_level":"link"}"#,
    )
    .expect("shuffled");
    assert_eq!(shuffled.share_token, "tok-z");
    assert_eq!(shuffled.expires_at.as_deref(), Some("2030-01-01T00:00:00Z"));
}

#[test]
fn share_wire_arrays_edge_cases() {
    let analytics = web_sdk::parse_share_analytics(br#"[]"#).expect("empty analytics");
    assert_eq!(analytics.total_views, 0);
    assert!(analytics.views_by_day.is_empty());

    let logs = web_sdk::parse_access_logs(br#"[]"#).expect("empty logs");
    assert!(logs.logs.is_empty());

    // created_at 缺失 → unknown 桶，不丢数据。
    let no_date =
        web_sdk::parse_share_analytics(br#"[{"total_views":2}]"#).expect("no created_at");
    assert_eq!(no_date.views_by_day.get("unknown"), Some(&2));

    // 形状不符/非法 JSON → Err，不 panic。
    assert!(web_sdk::parse_share_settings(br#"{"access_level":1}"#).is_err());
    assert!(web_sdk::parse_share_analytics(br#"{"total_views":1}"#).is_err());
    assert!(web_sdk::parse_access_logs(b"not json").is_err());
}

#[test]
fn shared_workspace_requires_a_successful_envelope() {
    assert!(matches!(parse_shared_workspace(br#"{"success":false,"error":"Invalid or expired share token"}"#), Err(TransportError::Unavailable(_))));
    assert!(matches!(parse_shared_workspace(br#"{"success":true,"data":null}"#), Err(TransportError::EmptyBody)));
}

#[tokio::test]
async fn native_share_methods_are_unavailable() {
    let client = BrowserRestClient::new("http://x", Some("tok".to_string()));
    assert!(matches!(
        client.create_share("ws-1", None).await.unwrap_err(),
        TransportError::Unavailable(_)
    ));
    assert!(matches!(
        client.get_shared_workspace("tok").await.unwrap_err(),
        TransportError::Unavailable(_)
    ));
}
