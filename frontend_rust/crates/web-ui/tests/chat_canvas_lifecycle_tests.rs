use contracts::chat::{ChatEvent, ChatMessage};
use contracts::workspaces::{ChatSession, ConversationScopeKind};
use web_ui::{ChatCanvasModel, ConversationMessage, MessageRole, TurnStatus, messages_from_wire};

fn done_payload(answer: &str) -> serde_json::Value {
    done_payload_with(answer, serde_json::json!([]), serde_json::json!([]))
}

fn done_payload_with(
    answer: &str,
    answer_blocks: serde_json::Value,
    citations: serde_json::Value,
) -> serde_json::Value {
    serde_json::json!({
        "answer": answer,
        "answer_blocks": answer_blocks,
        "session_id": "fixture-session",
        "agent_type": "chat",
        "sources": [],
        "citations": citations,
        "trace": { "mode": "chat" },
        "degrade_trace": []
    })
}

fn done_payload_with_tools() -> serde_json::Value {
    serde_json::json!({
        "answer": "检索观察已写入工具卡。",
        "answer_blocks": [],
        "session_id": "fixture-session",
        "agent_type": "search",
        "sources": [],
        "citations": [{
            "citation_id": 1,
            "doc_id": "https://example.com/alloy",
            "doc_name": "Alloy handbook",
            "preview": "titanium",
            "score": 0.8,
            "source_locator": { "url": "https://example.com/alloy" }
        }],
        "trace": { "mode": "search" },
        "degrade_trace": [{
            "stage": "retrieve",
            "reason": "no_retrieval_evidence",
            "impact": "quality"
        }],
        "guard_report": {
            "blocked": true,
            "input_results": [],
            "output_results": [],
            "degrade_trace": []
        },
        "tool_results": [{
            "tool": "web_search",
            "version": "v1",
            "status": "ok",
            "data": { "hits": 2 }
        }]
    })
}

#[test]
fn test_chat_canvas_personal_conversation_lifecycle() {
    let mut canvas = ChatCanvasModel::new();
    canvas.new_personal_chat(Some("quick_chat"));
    assert_eq!(canvas.manager().active.workspace_id, None);
    assert_eq!(canvas.manager().active.model_role, "quick_chat");

    let turn = canvas.prepare_user_turn("什么是 Context-OS？");
    let scope = turn.stream_scope;
    assert_eq!(turn.request.query, "什么是 Context-OS？");
    assert_eq!(turn.request.workspace_id, None);
    assert!(canvas.is_streaming());
    assert_eq!(canvas.manager().active.messages.len(), 1);
    assert_eq!(canvas.manager().active.messages[0].role, MessageRole::User);

    assert!(canvas.on_event(
        scope,
        ChatEvent::Start {
            request_id: "srv-req-101".to_string(),
            session_id: "sess-101".to_string(),
        },
    ));
    assert_eq!(
        canvas.live_turn().request_id.as_deref(),
        Some("srv-req-101")
    );

    canvas.on_event(
        scope,
        ChatEvent::AnswerStart {
            request_id: "srv-req-101".to_string(),
            session_id: "sess-101".to_string(),
            message_id: 1,
            agent_type: "chat".to_string(),
        },
    );
    assert!(canvas.live_turn().answer_started);
    canvas.on_event(
        scope,
        ChatEvent::Token {
            request_id: "srv-req-101".to_string(),
            message_id: 1,
            content: "Context-OS 是以知识库为核心的操作系统。".to_string(),
        },
    );
    canvas.on_event(
        scope,
        ChatEvent::Done {
            request_id: "srv-req-101".to_string(),
            session_id: "sess-101".to_string(),
            message_id: 1,
            payload: done_payload("Context-OS 是以知识库为核心的操作系统。"),
        },
    );

    assert!(!canvas.is_streaming());
    assert_eq!(canvas.manager().active.messages.len(), 2);
    let assistant_msg = &canvas.manager().active.messages[1];
    assert_eq!(assistant_msg.role, MessageRole::Assistant);
    assert_eq!(
        assistant_msg.content,
        "Context-OS 是以知识库为核心的操作系统。"
    );
    assert_eq!(
        canvas.manager().active.session_id.as_deref(),
        Some("sess-101")
    );
}

#[test]
fn test_done_payload_commits_tool_degrade_and_guard() {
    let mut canvas = ChatCanvasModel::new();
    let turn = canvas.prepare_user_turn("查合金");
    let scope = turn.stream_scope;
    canvas.on_event(
        scope,
        ChatEvent::Start {
            request_id: "req-tools".to_string(),
            session_id: "sess-tools".to_string(),
        },
    );
    canvas.on_event(
        scope,
        ChatEvent::Done {
            request_id: "req-tools".to_string(),
            session_id: "sess-tools".to_string(),
            message_id: 9,
            payload: done_payload_with_tools(),
        },
    );

    assert_eq!(canvas.live_turn().status, TurnStatus::Done);
    assert_eq!(canvas.live_turn().tool_results.len(), 1);
    assert_eq!(canvas.live_turn().tool_results[0]["tool"], "web_search");
    assert_eq!(canvas.live_turn().degrade_reasons, vec!["no_retrieval_evidence"]);
    assert!(canvas.live_turn().guarded);

    let assistant = canvas
        .manager()
        .active
        .messages
        .iter()
        .find(|message| message.role == MessageRole::Assistant)
        .expect("assistant message");
    assert_eq!(assistant.degrade_reasons, vec!["no_retrieval_evidence"]);
    assert!(assistant.guarded);
}

#[test]
fn test_mismatched_server_request_events_are_ignored() {
    let mut canvas = ChatCanvasModel::new();
    let turn = canvas.prepare_user_turn("当前新问题");
    let scope = turn.stream_scope;

    canvas.on_event(
        scope,
        ChatEvent::Start {
            request_id: "srv-req-new".to_string(),
            session_id: "sess-new".to_string(),
        },
    );
    assert!(!canvas.on_event(
        scope,
        ChatEvent::Token {
            request_id: "srv-req-old".to_string(),
            message_id: 99,
            content: "这是旧请求的迟到残片".to_string(),
        },
    ));

    assert!(canvas.live_turn().answer_text.is_empty());
    assert_eq!(
        canvas.manager().active.session_id.as_deref(),
        Some("sess-new")
    );
    assert!(canvas.on_event(
        scope,
        ChatEvent::Token {
            request_id: "srv-req-new".to_string(),
            message_id: 1,
            content: "合法内容".to_string(),
        },
    ));
    assert_eq!(canvas.live_turn().answer_text, "合法内容");
}

#[test]
fn test_late_start_cannot_capture_replacement_turn() {
    let mut canvas = ChatCanvasModel::new();
    let old_turn = canvas.prepare_user_turn("旧问题");
    let old_cancel = old_turn.cancellation.clone();
    let new_turn = canvas.prepare_user_turn("新问题");

    assert!(old_cancel.is_cancelled());
    assert!(!canvas.on_event(
        old_turn.stream_scope,
        ChatEvent::Start {
            request_id: "srv-old".to_string(),
            session_id: "sess-old".to_string(),
        },
    ));
    assert!(canvas.live_turn().request_id.is_none());

    assert!(canvas.on_event(
        new_turn.stream_scope,
        ChatEvent::Start {
            request_id: "srv-new".to_string(),
            session_id: "sess-new".to_string(),
        },
    ));
    assert_eq!(canvas.live_turn().request_id.as_deref(), Some("srv-new"));
}

#[test]
fn test_done_payload_serves_as_final_authority() {
    let mut canvas = ChatCanvasModel::new();
    let scope = canvas.prepare_user_turn("测试 Done 收束").stream_scope;
    canvas.on_event(
        scope,
        ChatEvent::Start {
            request_id: "srv-req-done".to_string(),
            session_id: "sess-done".to_string(),
        },
    );
    canvas.on_event(
        scope,
        ChatEvent::Token {
            request_id: "srv-req-done".to_string(),
            message_id: 1,
            content: "流式草稿文案...".to_string(),
        },
    );
    canvas.on_event(
        scope,
        ChatEvent::Done {
            request_id: "srv-req-done".to_string(),
            session_id: "sess-done".to_string(),
            message_id: 1,
            payload: done_payload("最终经审核修正后的权威文案。"),
        },
    );

    assert_eq!(canvas.manager().active.messages.len(), 2);
    assert_eq!(
        canvas.manager().active.messages[1].content,
        "最终经审核修正后的权威文案。"
    );
}

#[test]
fn test_done_empty_answer_uses_blocks_and_preserves_stream_citation_content() {
    let mut canvas = ChatCanvasModel::new();
    let scope = canvas.prepare_user_turn("结构化终答").stream_scope;
    canvas.on_event(
        scope,
        ChatEvent::Start {
            request_id: "srv-blocks".to_string(),
            session_id: "sess-blocks".to_string(),
        },
    );
    canvas.on_event(
        scope,
        ChatEvent::Token {
            request_id: "srv-blocks".to_string(),
            message_id: 4,
            content: "必须被清除的流式草稿".to_string(),
        },
    );
    canvas.on_event(
        scope,
        ChatEvent::Citations {
            request_id: "srv-blocks".to_string(),
            message_id: 4,
            citations: vec![serde_json::json!({
                "citation_id": 7,
                "doc_id": "doc-7",
                "doc_name": "文档",
                "score": 0.9,
                "content": "完整引用正文",
                "preview": "完整预览"
            })],
        },
    );
    canvas.on_event(
        scope,
        ChatEvent::Done {
            request_id: "srv-blocks".to_string(),
            session_id: "sess-blocks".to_string(),
            message_id: 4,
            payload: done_payload_with(
                "",
                serde_json::json!([
                    { "type": "text", "text": "来自答案块的终答", "citations": [] }
                ]),
                serde_json::json!([{
                    "citation_id": 7,
                    "doc_id": "doc-7",
                    "doc_name": "文档",
                    "score": 0.9,
                    "content": null,
                    "preview": null
                }]),
            ),
        },
    );

    let message = &canvas.manager().active.messages[1];
    assert_eq!(message.content, "来自答案块的终答");
    assert_eq!(message.answer_blocks.len(), 1);
    assert_eq!(message.citations[0]["content"], "完整引用正文");
    assert_eq!(message.citations[0]["preview"], "完整预览");
}

#[test]
fn test_done_empty_answer_and_blocks_clears_stream_draft() {
    let mut canvas = ChatCanvasModel::new();
    let scope = canvas.prepare_user_turn("空终答").stream_scope;
    canvas.on_event(
        scope,
        ChatEvent::Start {
            request_id: "srv-empty".to_string(),
            session_id: "sess-empty".to_string(),
        },
    );
    canvas.on_event(
        scope,
        ChatEvent::Token {
            request_id: "srv-empty".to_string(),
            message_id: 5,
            content: "不得保留".to_string(),
        },
    );
    canvas.on_event(
        scope,
        ChatEvent::Done {
            request_id: "srv-empty".to_string(),
            session_id: "sess-empty".to_string(),
            message_id: 5,
            payload: done_payload(""),
        },
    );

    assert!(canvas.manager().active.messages[1].content.is_empty());
}

#[test]
fn test_invalid_done_payload_is_an_explicit_error() {
    let mut canvas = ChatCanvasModel::new();
    let scope = canvas.prepare_user_turn("坏协议").stream_scope;
    canvas.on_event(
        scope,
        ChatEvent::Start {
            request_id: "srv-invalid".to_string(),
            session_id: "sess-invalid".to_string(),
        },
    );
    canvas.on_event(
        scope,
        ChatEvent::Done {
            request_id: "srv-invalid".to_string(),
            session_id: "sess-invalid".to_string(),
            message_id: 6,
            payload: serde_json::json!({ "answer": "缺少必需契约字段" }),
        },
    );

    assert!(matches!(
        canvas.live_turn().status,
        TurnStatus::Error { ref code, .. } if code == "invalid_done_payload"
    ));
    assert_eq!(canvas.manager().active.messages.len(), 1);
}

#[test]
fn test_switching_conversation_invalidates_stream_before_reducer() {
    let mut canvas = ChatCanvasModel::new();
    canvas.new_personal_chat(None);
    let turn = canvas.prepare_user_turn("正在个人会话提问");
    let cancel = turn.cancellation.clone();
    canvas.on_event(
        turn.stream_scope,
        ChatEvent::Start {
            request_id: "srv-req-mid".to_string(),
            session_id: "sess-personal-1".to_string(),
        },
    );

    canvas.switch_to_workspace("ws-finance", Some("sess-finance-1"));
    assert!(cancel.is_cancelled());
    assert!(!canvas.on_event(
        turn.stream_scope,
        ChatEvent::Token {
            request_id: "srv-req-mid".to_string(),
            message_id: 1,
            content: "旧回答内容".to_string(),
        },
    ));

    assert_eq!(
        canvas.manager().active.workspace_id.as_deref(),
        Some("ws-finance")
    );
    assert_eq!(
        canvas.manager().active.session_id.as_deref(),
        Some("sess-finance-1")
    );
    assert!(canvas.manager().active.messages.is_empty());
    assert_eq!(canvas.live_turn().status, TurnStatus::Idle);
    assert!(canvas.live_turn().answer_text.is_empty());
}

#[test]
fn test_switching_to_personal_session_invalidates_stream() {
    let mut canvas = ChatCanvasModel::new();
    let turn = canvas.prepare_user_turn("旧会话问题");

    canvas.switch_to_personal_session("sess-resumed");
    assert!(turn.cancellation.is_cancelled());
    assert_eq!(
        canvas.manager().active.session_id.as_deref(),
        Some("sess-resumed")
    );
    assert!(canvas.manager().active.workspace_id.is_none());
    assert!(canvas.manager().active.messages.is_empty());
    assert_eq!(canvas.live_turn().status, TurnStatus::Idle);
}

#[test]
fn test_error_only_stream_is_terminal() {
    let mut canvas = ChatCanvasModel::new();
    let scope = canvas.prepare_user_turn("预检失败").stream_scope;

    assert!(canvas.on_event(
        scope,
        ChatEvent::Error {
            request_id: "srv-preflight-error".to_string(),
            code: "session_not_found".to_string(),
            message: "Session not found".to_string(),
        },
    ));
    assert_eq!(
        canvas.live_turn().request_id.as_deref(),
        Some("srv-preflight-error")
    );
    assert!(matches!(
        canvas.live_turn().status,
        TurnStatus::Error { ref code, .. } if code == "session_not_found"
    ));
    assert!(!canvas.cancel());
    assert!(matches!(
        canvas.live_turn().status,
        TurnStatus::Error { .. }
    ));
}

#[test]
fn test_terminal_error_ignores_subsequent_events_and_cancel() {
    let mut canvas = ChatCanvasModel::new();
    let scope = canvas.prepare_user_turn("测试失败终态").stream_scope;
    canvas.on_event(
        scope,
        ChatEvent::Start {
            request_id: "srv-req-err".to_string(),
            session_id: "sess-err".to_string(),
        },
    );
    canvas.on_event(
        scope,
        ChatEvent::Token {
            request_id: "srv-req-err".to_string(),
            message_id: 1,
            content: "初步部分内容".to_string(),
        },
    );
    canvas.on_event(
        scope,
        ChatEvent::Error {
            request_id: "srv-req-err".to_string(),
            code: "rate_limited".to_string(),
            message: "Too many requests".to_string(),
        },
    );

    assert!(!canvas.on_event(
        scope,
        ChatEvent::Token {
            request_id: "srv-req-err".to_string(),
            message_id: 1,
            content: "终态后的非法数据".to_string(),
        },
    ));
    assert!(!canvas.cancel());
    assert_eq!(canvas.live_turn().answer_text, "初步部分内容");
    assert!(matches!(
        canvas.live_turn().status,
        TurnStatus::Error { .. }
    ));
}

#[test]
fn test_duplicate_done_events_do_not_duplicate_messages() {
    let mut canvas = ChatCanvasModel::new();
    let scope = canvas.prepare_user_turn("测试去重 Done").stream_scope;
    canvas.on_event(
        scope,
        ChatEvent::Start {
            request_id: "srv-req-dup".to_string(),
            session_id: "sess-dup".to_string(),
        },
    );
    assert!(canvas.on_event(
        scope,
        ChatEvent::Done {
            request_id: "srv-req-dup".to_string(),
            session_id: "sess-dup".to_string(),
            message_id: 1,
            payload: done_payload("唯一回答"),
        },
    ));
    assert!(!canvas.on_event(
        scope,
        ChatEvent::Done {
            request_id: "srv-req-dup".to_string(),
            session_id: "sess-dup".to_string(),
            message_id: 1,
            payload: done_payload("重复回答"),
        },
    ));
    assert_eq!(canvas.manager().active.messages.len(), 2);
}

#[test]
fn test_server_session_id_persists_across_turns() {
    let mut canvas = ChatCanvasModel::new();
    let turn1 = canvas.prepare_user_turn("轮次 1");
    assert_eq!(turn1.request.session_id, None);
    canvas.on_event(
        turn1.stream_scope,
        ChatEvent::Start {
            request_id: "srv-req-t1".to_string(),
            session_id: "sess-created-by-server".to_string(),
        },
    );
    canvas.on_event(
        turn1.stream_scope,
        ChatEvent::Done {
            request_id: "srv-req-t1".to_string(),
            session_id: "sess-created-by-server".to_string(),
            message_id: 1,
            payload: done_payload("第一轮"),
        },
    );

    let turn2 = canvas.prepare_user_turn("轮次 2 继续追问");
    assert_eq!(
        turn2.request.session_id.as_deref(),
        Some("sess-created-by-server")
    );
}

#[test]
fn test_cancel_and_retry_replace_the_stream_scope() {
    let mut canvas = ChatCanvasModel::new();
    let first = canvas.prepare_user_turn("需要重试的问题");
    assert!(canvas.cancel());
    assert!(first.cancellation.is_cancelled());

    let retry = canvas
        .retry_last()
        .expect("user message should be retryable");
    assert_ne!(first.stream_scope, retry.stream_scope);
    assert_eq!(retry.request.query, "需要重试的问题");
    assert_eq!(canvas.manager().active.messages.len(), 1);
    assert!(canvas.is_streaming());
}

#[test]
fn test_workspace_switch_preserves_model_role() {
    let mut canvas = ChatCanvasModel::new();
    canvas.new_personal_chat(Some("agent"));
    canvas.switch_to_workspace("ws-team", Some("sess-ws"));
    assert_eq!(canvas.manager().active.model_role, "agent");
}

#[test]
fn test_transport_error_enters_recoverable_error_state() {
    let mut canvas = ChatCanvasModel::new();
    let turn = canvas.prepare_user_turn("一次会失败的提问");
    assert!(canvas.on_transport_error(
        turn.stream_scope,
        web_sdk::TransportError::Unauthorized
    ));
    match &canvas.live_turn().status {
        TurnStatus::Error { code, message } => {
            assert_eq!(code, "unauthorized");
            assert!(message.contains("401"));
        }
        other => panic!("expected Error, got {other:?}"),
    }
    // transport 失败后流句柄已清理，可以立即重试
    let retry = canvas.retry_last().expect("user message retryable");
    assert!(canvas.is_streaming());
    assert_ne!(turn.stream_scope, retry.stream_scope);
}

#[test]
fn test_late_transport_error_from_old_scope_is_ignored() {
    let mut canvas = ChatCanvasModel::new();
    let stale = canvas.prepare_user_turn("第一轮");
    let current = canvas.prepare_user_turn("第二轮");
    assert!(!canvas.on_transport_error(
        stale.stream_scope,
        web_sdk::TransportError::Network("old connection reset".to_string())
    ));
    assert!(canvas.is_streaming());
    assert!(!matches!(
        canvas.live_turn().status,
        TurnStatus::Error { .. }
    ));
    assert!(canvas.on_transport_error(
        current.stream_scope,
        web_sdk::TransportError::RateLimited
    ));
    assert!(matches!(
        canvas.live_turn().status,
        TurnStatus::Error { .. }
    ));
}

#[test]
fn test_transport_error_does_not_override_terminal_state() {
    let mut canvas = ChatCanvasModel::new();
    let turn = canvas.prepare_user_turn("先完成的提问");
    canvas.on_event(
        turn.stream_scope,
        ChatEvent::Start {
            request_id: "srv-req-x".to_string(),
            session_id: "sess-x".to_string(),
        },
    );
    canvas.on_event(
        turn.stream_scope,
        ChatEvent::Done {
            request_id: "srv-req-x".to_string(),
            session_id: "sess-x".to_string(),
            message_id: 1,
            payload: done_payload("已定稿"),
        },
    );
    assert!(!canvas.on_transport_error(
        turn.stream_scope,
        web_sdk::TransportError::Interrupted("late abort".to_string())
    ));
    assert!(matches!(canvas.live_turn().status, TurnStatus::Done));
}

#[test]
fn test_stream_eof_without_done_enters_error_state() {
    let mut canvas = ChatCanvasModel::new();
    let turn = canvas.prepare_user_turn("中途断流的提问");
    let scope = turn.stream_scope;
    canvas.on_event(
        scope,
        ChatEvent::Start {
            request_id: "srv-req-cut".to_string(),
            session_id: "sess-cut".to_string(),
        },
    );
    canvas.on_event(
        scope,
        ChatEvent::AnswerStart {
            request_id: "srv-req-cut".to_string(),
            session_id: "sess-cut".to_string(),
            message_id: 1,
            agent_type: "chat".to_string(),
        },
    );
    canvas.on_event(
        scope,
        ChatEvent::Token {
            request_id: "srv-req-cut".to_string(),
            message_id: 1,
            content: "半截答案".to_string(),
        },
    );

    assert!(canvas.on_stream_ended(scope));
    match &canvas.live_turn().status {
        TurnStatus::Error { code, .. } => assert_eq!(code, "interrupted"),
        other => panic!("expected Error, got {other:?}"),
    }
    // 部分答案保留在 live turn 内可读；流句柄清理后可立即重试
    assert_eq!(canvas.live_turn().answer_text, "半截答案");
    assert!(canvas.retry_last().is_some());
}

#[test]
fn test_stream_ended_is_noop_after_done() {
    let mut canvas = ChatCanvasModel::new();
    let turn = canvas.prepare_user_turn("正常完成的提问");
    let scope = turn.stream_scope;
    canvas.on_event(
        scope,
        ChatEvent::Start {
            request_id: "srv-req-ok".to_string(),
            session_id: "sess-ok".to_string(),
        },
    );
    canvas.on_event(
        scope,
        ChatEvent::Done {
            request_id: "srv-req-ok".to_string(),
            session_id: "sess-ok".to_string(),
            message_id: 1,
            payload: done_payload("完整答案"),
        },
    );
    assert!(!canvas.on_stream_ended(scope));
    assert!(matches!(canvas.live_turn().status, TurnStatus::Done));
}

#[test]
fn test_stream_ended_from_stale_scope_is_ignored() {
    let mut canvas = ChatCanvasModel::new();
    let stale = canvas.prepare_user_turn("第一轮");
    let current = canvas.prepare_user_turn("第二轮");
    assert!(!canvas.on_stream_ended(stale.stream_scope));
    assert!(canvas.is_streaming());
    assert!(canvas.on_stream_ended(current.stream_scope));
    assert!(matches!(
        canvas.live_turn().status,
        TurnStatus::Error { .. }
    ));
}

#[test]
fn test_quick_chat_request_contract_shape() {
    let mut canvas = ChatCanvasModel::new();
    let turn = canvas.prepare_user_turn("契约形态检查");
    assert_eq!(turn.request.workspace_id, None);
    assert_eq!(turn.request.session_id, None);
    assert_eq!(turn.request.agent_type, "chat");
    assert_eq!(turn.request.capabilities, Some(vec![]));
    assert!(turn.request.stream);
    let json = serde_json::to_value(&turn.request).unwrap();
    assert!(json.get("model_role").is_none());
    assert!(json.get("request_id").is_none());
}

#[test]
fn test_prepare_user_turn_with_search_capability() {
    let mut canvas = ChatCanvasModel::new();
    let turn = canvas.prepare_user_turn_with(
        "检索网页",
        &["search".to_string(), "unknown".to_string()],
    );
    assert_eq!(turn.request.agent_type, "search");
    assert_eq!(turn.request.capabilities, Some(vec!["search".to_string()]));
}

#[test]
fn test_retry_last_uses_current_capabilities() {
    let mut canvas = ChatCanvasModel::new();
    let first = canvas.prepare_user_turn("需要重试的问题");
    assert_eq!(first.request.capabilities, Some(vec![]));
    assert!(canvas.cancel());
    let retry = canvas
        .retry_last_with(&["search".to_string()])
        .expect("retry");
    assert_eq!(retry.request.agent_type, "search");
    assert_eq!(retry.request.capabilities, Some(vec!["search".to_string()]));
    assert_eq!(retry.request.query, "需要重试的问题");
}

fn sample_session(id: &str) -> ChatSession {
    ChatSession {
        id: id.to_string(),
        owner_user_id: "user-1".to_string(),
        workspace_id: Some("ws-1".to_string()),
        scope_kind: ConversationScopeKind::Workspace,
        workspace_name: Some("材料".to_string()),
        title: Some("上周讨论".to_string()),
        agent_type: "chat".to_string(),
        model_role: "quick_chat".to_string(),
        pinned: false,
        created_at: "2026-09-01T00:00:00Z".to_string(),
        updated_at: "2026-09-04T00:00:00Z".to_string(),
    }
}

fn history_messages() -> Vec<ConversationMessage> {
    vec![
        ConversationMessage {
            attachment_names: Vec::new(),
            id: "11".to_string(),
            session_id: Some("sess-1".to_string()),
            message_id: Some(11),
            role: MessageRole::User,
            content: "你好".to_string(),
            answer_blocks: Vec::new(),
            reasoning: None,
            thinking_secs: None,
            resume_state: None,
            activities: Vec::new(),
            citations: Vec::new(),
            degrade_reasons: Vec::new(),
            guarded: false,
            created_at: "2026-09-04T00:00:00Z".to_string(),
        },
        ConversationMessage {
            attachment_names: Vec::new(),
            id: "12".to_string(),
            session_id: Some("sess-1".to_string()),
            message_id: Some(12),
            role: MessageRole::Assistant,
            content: "你好，我是助手。".to_string(),
            answer_blocks: Vec::new(),
            reasoning: None,
            thinking_secs: None,
            resume_state: None,
            activities: Vec::new(),
            citations: vec![serde_json::json!({"doc_name": "手册"})],
            degrade_reasons: Vec::new(),
            guarded: false,
            created_at: "2026-09-04T00:00:01Z".to_string(),
        },
    ]
}

#[test]
fn test_switch_to_session_keeps_workspace_metadata() {
    let mut canvas = ChatCanvasModel::new();
    canvas.switch_to_session(&sample_session("sess-ws"));
    assert_eq!(
        canvas.manager().active.session_id.as_deref(),
        Some("sess-ws")
    );
    assert_eq!(canvas.manager().active.workspace_id.as_deref(), Some("ws-1"));
    assert_eq!(
        canvas.manager().active.scope_kind,
        ConversationScopeKind::Workspace
    );
    assert!(canvas.manager().active.messages.is_empty());
}

#[test]
fn test_replace_session_list_does_not_bump_epoch() {
    let mut canvas = ChatCanvasModel::new();
    canvas.switch_to_personal_session("sess-a");
    let epoch = canvas.manager().conversation_epoch;
    canvas.replace_session_list(vec![sample_session("sess-a")]);
    assert_eq!(canvas.manager().conversation_epoch, epoch);
    assert_eq!(canvas.manager().session_list.len(), 1);
}

#[test]
fn test_replace_session_list_orders_by_recent() {
    let mut older = sample_session("sess-old");
    older.updated_at = "2026-09-01T00:00:00Z".to_string();
    let mut newer = sample_session("sess-new");
    newer.updated_at = "2026-09-04T00:00:00Z".to_string();
    let mut canvas = ChatCanvasModel::new();
    canvas.replace_session_list(vec![older, newer]);
    assert_eq!(canvas.manager().session_list[0].id, "sess-new");
    assert_eq!(canvas.manager().session_list[1].id, "sess-old");
}

#[test]
fn test_apply_history_restores_messages_and_session_meta() {
    let mut canvas = ChatCanvasModel::new();
    canvas.switch_to_personal_session("sess-1");
    let epoch = canvas.manager().conversation_epoch;
    assert!(canvas.apply_history(
        "sess-1",
        epoch,
        Some(sample_session("sess-1")),
        history_messages()
    ));
    assert_eq!(canvas.manager().active.messages.len(), 2);
    assert_eq!(canvas.manager().active.messages[0].content, "你好");
    assert_eq!(
        canvas.manager().active.messages[1].content,
        "你好，我是助手。"
    );
    assert_eq!(canvas.manager().active.workspace_id.as_deref(), Some("ws-1"));
    assert_eq!(
        canvas.manager().active.scope_kind,
        ConversationScopeKind::Workspace
    );
}

#[test]
fn test_apply_history_rejects_stale_epoch() {
    let mut canvas = ChatCanvasModel::new();
    canvas.switch_to_personal_session("sess-1");
    let epoch = canvas.manager().conversation_epoch;
    canvas.new_personal_chat(None);
    assert!(!canvas.apply_history("sess-1", epoch, None, history_messages()));
    assert!(canvas.manager().active.messages.is_empty());
}

#[test]
fn test_apply_history_rejects_session_mismatch() {
    let mut canvas = ChatCanvasModel::new();
    canvas.switch_to_personal_session("sess-a");
    let epoch = canvas.manager().conversation_epoch;
    assert!(!canvas.apply_history("sess-b", epoch, None, history_messages()));
    assert!(canvas.manager().active.messages.is_empty());
}

#[test]
fn test_apply_history_rejects_session_meta_id_mismatch() {
    let mut canvas = ChatCanvasModel::new();
    canvas.switch_to_personal_session("sess-1");
    let epoch = canvas.manager().conversation_epoch;
    assert!(!canvas.apply_history(
        "sess-1",
        epoch,
        Some(sample_session("sess-other")),
        history_messages()
    ));
    assert!(canvas.manager().active.messages.is_empty());
}

#[test]
fn test_apply_history_rejects_while_streaming() {
    let mut canvas = ChatCanvasModel::new();
    canvas.switch_to_personal_session("sess-1");
    let epoch = canvas.manager().conversation_epoch;
    canvas.prepare_user_turn("抢先发送");
    assert!(canvas.is_streaming());
    assert!(!canvas.apply_history("sess-1", epoch, None, history_messages()));
    assert_eq!(canvas.manager().active.messages.len(), 1);
    assert_eq!(canvas.manager().active.messages[0].role, MessageRole::User);
}

#[test]
fn test_messages_from_wire_skips_unknown_roles() {
    let messages: Vec<ChatMessage> = serde_json::from_value(serde_json::json!([
        {
            "id": 1,
            "session_id": "sess-1",
            "role": "system",
            "content": "ignore",
            "created_at": "2026-09-04T00:00:00Z"
        },
        {
            "id": 2,
            "session_id": "sess-1",
            "role": "user",
            "content": "可见",
            "created_at": "2026-09-04T00:00:01Z"
        }
    ]))
    .unwrap();
    let mapped = messages_from_wire(&messages);
    assert_eq!(mapped.len(), 1);
    assert_eq!(mapped[0].id, "2");
    assert_eq!(mapped[0].content, "可见");
    assert!(mapped[0].reasoning.is_none());
}

#[test]
fn test_from_wire_repairs_doc_read_citation_identities() {
    // 历史持久化消息：doc_read 的读窗 chunk_id 曾被错存为 doc_id/doc_name。
    // 同消息 tool_results.data 仍带顶层 doc_id + chunks 坐标，from_wire 按映射回填。
    let messages: Vec<ChatMessage> = serde_json::from_value(serde_json::json!([
        {
            "id": 3,
            "session_id": "sess-1",
            "role": "assistant",
            "content": "结论见引用。",
            "citations": [{
                "citation_id": 1,
                "doc_id": "ck-poisoned",
                "chunk_id": "ck-poisoned",
                "doc_name": "ck-poisoned",
                "score": 1.0
            }],
            "tool_results": [{
                "tool": "doc_read",
                "version": "v1",
                "status": "ok",
                "data": {
                    "doc_id": "doc-real",
                    "offset": 10,
                    "char_len": 15,
                    "text": "AAAAABBBBBCCCCC",
                    "chunks": [{
                        "chunk_id": "ck-poisoned",
                        "offset": 15,
                        "len": 5,
                        "source_locator": { "page": 24 }
                    }]
                }
            }],
            "created_at": "2026-09-04T00:00:02Z"
        }
    ]))
    .unwrap();
    let mapped = messages_from_wire(&messages);
    assert_eq!(mapped.len(), 1);
    let citation = &mapped[0].citations[0];
    assert_eq!(citation["doc_id"], "doc-real");
    assert_eq!(citation["doc_name"], "doc-real");
    assert_eq!(citation["preview"], "BBBBB");
    assert_eq!(citation["page"], 24);
}

#[test]
fn test_from_wire_leaves_unmatched_citations_untouched() {
    let messages: Vec<ChatMessage> = serde_json::from_value(serde_json::json!([
        {
            "id": 4,
            "session_id": "sess-1",
            "role": "assistant",
            "content": "x",
            "citations": [{
                "citation_id": 2,
                "doc_id": "doc-keep",
                "chunk_id": "ck-other",
                "doc_name": "原名.txt",
                "preview": "已有预览",
                "score": 1.0
            }],
            "created_at": "2026-09-04T00:00:03Z"
        }
    ]))
    .unwrap();
    let mapped = messages_from_wire(&messages);
    let citation = &mapped[0].citations[0];
    assert_eq!(citation["doc_id"], "doc-keep");
    assert_eq!(citation["doc_name"], "原名.txt");
    assert_eq!(citation["preview"], "已有预览");
}

#[test]
fn test_default_model_role_is_quick_chat_and_workspace_is_agent() {
    let mut canvas = ChatCanvasModel::new();
    assert_eq!(canvas.manager().active.model_role, "quick_chat");

    let mut session = sample_session("sess-ws");
    session.model_role = "agent".to_string();
    session.workspace_id = Some("ws-1".to_string());
    canvas.switch_to_session(&session);
    assert_eq!(canvas.manager().active.model_role, "agent");

    canvas.new_personal_chat(None);
    assert_eq!(canvas.manager().active.model_role, "quick_chat");
}

#[test]
fn test_switch_to_workspace_updates_scope_and_invalidates_active_stream() {
    let mut canvas = ChatCanvasModel::new();
    let turn = canvas.prepare_user_turn("个人提问");
    assert!(canvas.is_streaming());
    let old_scope = turn.stream_scope;
    let old_epoch = canvas.manager().conversation_epoch;

    canvas.switch_to_workspace("ws-100", Some("sess-ws-1"));
    assert!(!canvas.is_streaming());
    assert_eq!(canvas.manager().active.workspace_id.as_deref(), Some("ws-100"));
    assert_eq!(canvas.manager().active.session_id.as_deref(), Some("sess-ws-1"));
    assert_eq!(canvas.manager().active.scope_kind, ConversationScopeKind::Workspace);
    assert_eq!(canvas.manager().active.model_role, "agent");
    assert!(canvas.manager().conversation_epoch > old_epoch);

    assert!(!canvas.on_event(
        old_scope,
        contracts::chat::ChatEvent::Token {
            request_id: "req-1".into(),
            message_id: 1,
            content: "旧流迟到".into(),
        }
    ));

    let new_turn = canvas.prepare_user_turn("工作区提问");
    assert_eq!(new_turn.request.workspace_id.as_deref(), Some("ws-100"));
}

#[test]
fn test_invariant_12_snapshot_evidence_immutable_across_turns() {
    let mut canvas = ChatCanvasModel::new();
    canvas.switch_to_personal_session("sess-snapshot-1");
    let epoch = canvas.manager().conversation_epoch;

    let history = history_messages();
    assert!(canvas.apply_history("sess-snapshot-1", epoch, None, history.clone()));
    let first_user_content = canvas.manager().active.messages[0].content.clone();
    let first_assistant_content = canvas.manager().active.messages[1].content.clone();
    let first_citations = canvas.manager().active.messages[1].citations.clone();

    let turn = canvas.prepare_user_turn("第二轮提问");
    canvas.on_event(
        turn.stream_scope,
        contracts::chat::ChatEvent::Start {
            request_id: "srv-turn-2".to_string(),
            session_id: "sess-snapshot-1".to_string(),
        },
    );
    canvas.on_event(
        turn.stream_scope,
        contracts::chat::ChatEvent::Token {
            request_id: "srv-turn-2".to_string(),
            message_id: 202,
            content: "第二轮答案".to_string(),
        },
    );
    canvas.on_event(
        turn.stream_scope,
        contracts::chat::ChatEvent::Done {
            request_id: "srv-turn-2".to_string(),
            session_id: "sess-snapshot-1".to_string(),
            message_id: 202,
            payload: done_payload("第二轮答案"),
        },
    );

    assert_eq!(canvas.manager().active.messages.len(), 4);
    assert_eq!(canvas.manager().active.messages[0].content, first_user_content);
    assert_eq!(canvas.manager().active.messages[1].content, first_assistant_content);
    assert_eq!(canvas.manager().active.messages[1].citations, first_citations);
    assert_eq!(canvas.manager().active.messages[2].content, "第二轮提问");
    assert_eq!(canvas.manager().active.messages[3].content, "第二轮答案");
}

#[test]
fn attachments_are_reused_only_for_retry_and_cleared_for_next_turn() {
    use contracts::chat::TurnAttachment;
    use web_ui::components::chat::ChatCanvasModel;
    let mut model = ChatCanvasModel::new();
    let attachment = TurnAttachment { filename: "summary.xlsx".into(), text: "Metric | Value\nA | 7".into() };
    let first = model.prepare_user_turn_with_attachments("Read this table", &[], vec![attachment.clone()]);
    assert_eq!(first.request.attachments, vec![attachment.clone()]);
    assert_eq!(first.request.capabilities, Some(Vec::new()));
    model.cancel();
    assert_eq!(model.retry_last().unwrap().request.attachments, vec![attachment]);
    model.cancel();
    let next = model.prepare_user_turn("A new question");
    assert!(next.request.attachments.is_empty());
    model.cancel();
    assert!(model.retry_last().unwrap().request.attachments.is_empty());
    model.new_personal_chat(None);
    assert!(!model.has_retry_context());
}


#[test]
fn truncate_history_from_drops_target_and_later_messages() {
    let mut canvas = ChatCanvasModel::new();
    canvas.switch_to_personal_session("sess-1");
    let epoch = canvas.manager().conversation_epoch;
    // 两轮持久化历史 + 一条本地未持久化尾巴：从第二轮 user 起全部丢弃。
    let mut history = history_messages();
    history.push(ConversationMessage {
        attachment_names: Vec::new(),
        id: "13".to_string(),
        session_id: Some("sess-1".to_string()),
        message_id: Some(13),
        role: MessageRole::User,
        content: "第二轮提问".to_string(),
        answer_blocks: Vec::new(),
        reasoning: None,
        thinking_secs: None,
        resume_state: None,
        activities: Vec::new(),
        citations: Vec::new(),
        degrade_reasons: Vec::new(),
        guarded: false,
        created_at: "2026-09-04T00:00:02Z".to_string(),
    });
    history.push(ConversationMessage {
        attachment_names: Vec::new(),
        id: "local-tail".to_string(),
        session_id: Some("sess-1".to_string()),
        message_id: None,
        role: MessageRole::Assistant,
        content: "本地追加的助手消息".to_string(),
        answer_blocks: Vec::new(),
        reasoning: None,
        thinking_secs: None,
        resume_state: None,
        activities: Vec::new(),
        citations: Vec::new(),
        degrade_reasons: Vec::new(),
        guarded: false,
        created_at: "2026-09-04T00:00:03Z".to_string(),
    });
    assert!(canvas.apply_history("sess-1", epoch, None, history));
    assert_eq!(canvas.manager().active.messages.len(), 4);

    // 目标缺失：未持久化消息不能作为截断点。
    assert_eq!(canvas.truncate_history_from(999), None);
    assert_eq!(canvas.manager().active.messages.len(), 4);

    let dropped = canvas.truncate_history_from(13).unwrap();
    assert_eq!(dropped, 2);
    let remaining = &canvas.manager().active.messages;
    assert_eq!(remaining.len(), 2);
    assert_eq!(remaining[0].message_id, Some(11));
    assert_eq!(remaining[1].message_id, Some(12));
}
