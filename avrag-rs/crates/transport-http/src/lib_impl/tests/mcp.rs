use super::support::*;

#[tokio::test]
async fn mcp_jsonrpc_initialize_and_tools_list() {
    let state = test_app_state();
    let notebook = state
        .workspace()
        .create_workspace(CreateWorkspaceRequest {
            name: "MCP Workspace".to_string(),
            description: String::new(),
        })
        .await
        .expect("notebook should create");
    let app = build_router(state);
    let owner_user_id = "00000000-0000-0000-0000-000000000001";
    let user_id = "00000000-0000-0000-0000-000000000002";

    let init_req = Request::builder()
        .uri(format!("/mcp/workspaces/{}", notebook.id))
        .method("POST")
        .header("Content-Type", "application/json")
        .header(middleware::HEADER_OWNER_USER_ID, owner_user_id)
        .header(middleware::HEADER_USER_ID, user_id)
        .body(Body::from(
            r#"{"jsonrpc":"2.0","id":"1","method":"initialize","params":{}}"#,
        ))
        .unwrap();
    let init_resp = app.clone().oneshot(init_req).await.unwrap();
    assert_eq!(init_resp.status(), StatusCode::OK);
    let init_body = to_bytes(init_resp.into_body(), usize::MAX).await.unwrap();
    let init_payload: serde_json::Value = serde_json::from_slice(&init_body).unwrap();
    assert_eq!(init_payload["result"]["serverInfo"]["name"], "context-os");

    let list_req = Request::builder()
        .uri(format!("/mcp/workspaces/{}", notebook.id))
        .method("POST")
        .header("Content-Type", "application/json")
        .header(middleware::HEADER_OWNER_USER_ID, owner_user_id)
        .header(middleware::HEADER_USER_ID, user_id)
        .body(Body::from(
            r#"{"jsonrpc":"2.0","id":"2","method":"tools/list","params":{}}"#,
        ))
        .unwrap();
    let list_resp = app.oneshot(list_req).await.unwrap();
    assert_eq!(list_resp.status(), StatusCode::OK);
    let list_body = to_bytes(list_resp.into_body(), usize::MAX).await.unwrap();
    let list_payload: serde_json::Value = serde_json::from_slice(&list_body).unwrap();
    let tool_names: Vec<&str> = list_payload["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|tool| tool["name"].as_str())
        .collect();
    assert!(tool_names.contains(&"workspace.rag_query"));
    assert!(tool_names.contains(&"workspace.search_query"));
}

#[tokio::test]
async fn unified_mcp_lists_org_and_workspace_tools() {
    let state = test_app_state();
    let app = build_router(state);
    let owner_user_id = "00000000-0000-0000-0000-000000000001";
    let user_id = "00000000-0000-0000-0000-000000000002";

    let list_req = Request::builder()
        .uri("/api/v1/mcp")
        .method("POST")
        .header("Content-Type", "application/json")
        .header(middleware::HEADER_OWNER_USER_ID, owner_user_id)
        .header(middleware::HEADER_USER_ID, user_id)
        .body(Body::from(
            r#"{"jsonrpc":"2.0","id":"1","method":"tools/list","params":{}}"#,
        ))
        .unwrap();
    let list_resp = app.oneshot(list_req).await.unwrap();
    assert_eq!(list_resp.status(), StatusCode::OK);
    let list_body = to_bytes(list_resp.into_body(), usize::MAX).await.unwrap();
    let list_payload: serde_json::Value = serde_json::from_slice(&list_body).unwrap();
    let tool_names: Vec<&str> = list_payload["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|tool| tool["name"].as_str())
        .collect();
    assert!(tool_names.contains(&"account.create_workspace"));
    assert!(tool_names.contains(&"workspace.create_upload"));
    assert!(tool_names.contains(&"workspace.rag_query"));
    assert!(tool_names.contains(&"workspace.share_create_link"));
    assert!(tool_names.contains(&"account.share_quota"));
}

#[tokio::test]
async fn org_mcp_create_workspace_returns_workspace_id() {
    let state = test_app_state();
    let app = build_router(state);
    let owner_user_id = "00000000-0000-0000-0000-000000000001";
    let user_id = "00000000-0000-0000-0000-000000000002";

    let call_req = Request::builder()
        .uri("/api/v1/mcp")
        .method("POST")
        .header("Content-Type", "application/json")
        .header(middleware::HEADER_OWNER_USER_ID, owner_user_id)
        .header(middleware::HEADER_USER_ID, user_id)
        .body(Body::from(
            serde_json::json!({
                "jsonrpc": "2.0",
                "id": "1",
                "method": "tools/call",
                "params": {
                    "name": "account.create_workspace",
                    "arguments": {
                        "name": "Agent Workspace",
                        "description": "created via MCP"
                    }
                }
            })
            .to_string(),
        ))
        .unwrap();
    let call_resp = app.oneshot(call_req).await.unwrap();
    assert_eq!(call_resp.status(), StatusCode::OK);
    let body = to_bytes(call_resp.into_body(), usize::MAX).await.unwrap();
    let payload: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert!(
        payload
            .pointer("/result/structuredContent/data/workspace/id")
            .and_then(|value| value.as_str())
            .is_some()
    );
    assert_eq!(
        payload
            .pointer("/result/structuredContent/agent_operation_guide/mode")
            .and_then(|value| value.as_str()),
        Some("workspace.create")
    );
}

#[tokio::test]
async fn mcp_manifest_is_anonymous_and_matches_catalog() {
    let state = test_app_state();
    let app = build_router(state);

    // Anonymous GET passes the session-middleware pass-through.
    let req = Request::builder()
        .uri("/api/v1/mcp/manifest")
        .method("GET")
        .body(Body::empty())
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
    let manifest: serde_json::Value = serde_json::from_slice(&body).unwrap();

    assert_eq!(
        manifest["schema"].as_str().unwrap(),
        "context-os/mcp-agent-manifest@1"
    );
    assert_eq!(manifest["endpoint"].as_str().unwrap(), "/api/v1/mcp");
    // Public share links double as an agent-callable Q&A surface (D-a2).
    assert_eq!(
        manifest["public_share_qa"]["endpoint"].as_str().unwrap(),
        "/api/v1/chat"
    );
    assert_eq!(
        manifest["public_share_qa"]["payload"]["source_type"]
            .as_str()
            .unwrap(),
        "share"
    );

    // Manifest tools are derived from the same catalog as tools/list —
    // name sets must match exactly (no hardcoded count; catalog grows).
    let tools = manifest["tools"].as_array().unwrap();
    let manifest_names: std::collections::BTreeSet<&str> = tools
        .iter()
        .filter_map(|tool| tool["name"].as_str())
        .collect();
    let catalog_names: std::collections::BTreeSet<String> = crate::mcp::catalog::mcp_all_tools()
        .iter()
        .filter_map(|tool| tool["name"].as_str().map(str::to_string))
        .collect();
    assert_eq!(
        manifest_names,
        catalog_names.iter().map(String::as_str).collect()
    );
    let by_name: std::collections::HashMap<&str, &serde_json::Value> = tools
        .iter()
        .filter_map(|tool| tool["name"].as_str().map(|name| (name, tool)))
        .collect();
    for sentinel in [
        ("workspace.rag_query", "workspace"),
        ("workspace.create_upload", "workspace"),
        ("account.create_workspace", "account"),
        ("workspace.share_create_link", "user_session"),
        ("account.share_quota", "user_session"),
    ] {
        let tool = by_name.get(sentinel.0).expect("tool present in manifest");
        assert_eq!(tool["auth_scope"].as_str().unwrap(), sentinel.1);
    }

    // The anonymous pass-through must not leak into the RPC endpoint itself.
    let rpc_req = Request::builder()
        .uri("/api/v1/mcp")
        .method("POST")
        .header("Content-Type", "application/json")
        .body(Body::from(
            r#"{"jsonrpc":"2.0","id":"1","method":"tools/list","params":{}}"#,
        ))
        .unwrap();
    let rpc_resp = app.oneshot(rpc_req).await.unwrap();
    assert_eq!(rpc_resp.status(), StatusCode::UNAUTHORIZED);
}
