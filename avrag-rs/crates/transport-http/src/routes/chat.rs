use app_bootstrap::AppState;
use axum::{
    Router,
    routing::{delete, get, patch, post},
};

use crate::handlers;

pub(crate) fn router() -> Router<AppState> {
    Router::new()
        .route("/chat", post(handlers::chat_post_handler))
        .route(
            "/asr",
            post(handlers::asr_handler)
                // base64 inflates the audio payload ~4/3 plus JSON envelope.
                .layer(axum::extract::DefaultBodyLimit::max(contracts::chat::MAX_ASR_AUDIO_BYTES * 2)),
        )
        .route(
            "/chat/attachments/parse",
            post(handlers::parse_chat_attachment_handler)
                .layer(axum::extract::DefaultBodyLimit::max(contracts::chat::MAX_TURN_ATTACHMENT_BYTES)),
        )
        .route(
            "/chat/sessions",
            get(handlers::list_chat_sessions_handler).post(handlers::create_chat_session_handler),
        )
        .route(
            "/chat/sessions/{session_id}",
            get(handlers::get_chat_session_handler)
                .patch(handlers::update_chat_session_handler)
                .delete(handlers::delete_chat_session_handler),
        )
        .route(
            "/chat/sessions/{session_id}/files",
            get(handlers::list_chat_session_files_handler)
                .post(handlers::create_chat_session_file_handler),
        )
        .route(
            "/chat/sessions/{session_id}/files/{binding_id}",
            delete(handlers::delete_chat_session_file_handler),
        )
        .route(
            "/chat/sessions/{session_id}/messages",
            get(handlers::get_chat_messages_handler),
        )
        .route(
            "/chat/sessions/{session_id}/messages/truncate",
            post(handlers::truncate_chat_messages_handler),
        )
        .route(
            "/chat/sessions/{session_id}/messages/{message_id}/feedback",
            post(handlers::message_feedback_handler),
        )
        .route(
            "/chat/citations/lookup",
            post(handlers::citation_lookup_handler),
        )
        .route(
            "/chat/citations/assets/{asset_id}",
            get(handlers::citation_asset_handler),
        )
        .route("/search", get(handlers::search_handler))
        .route(
            "/agent/capabilities",
            get(handlers::agent_capabilities_handler),
        )
        .route(
            "/agent/operation-guides/{mode}",
            get(handlers::agent_operation_guide_handler),
        )
        .route(
            "/mcp",
            get(crate::mcp::unified_mcp_sse_handler).post(crate::mcp::unified_mcp_jsonrpc_handler),
        )
        .route("/mcp/manifest", get(crate::mcp::mcp_manifest_handler))
}

pub(crate) fn compat_router() -> Router<AppState> {
    Router::new()
        .route(
            "/v1/workspaces/{workspace_id}/chat/completions",
            post(crate::lib_impl::openai_chat_completions_handler),
        )
        .route(
            "/mcp/workspaces/{workspace_id}",
            get(crate::mcp::compat_mcp_sse_handler).post(crate::mcp::compat_mcp_jsonrpc_handler),
        )
        .route(
            "/mcp/workspaces/{workspace_id}/tools/call",
            post(crate::mcp::compat_mcp_tool_call_handler),
        )
}
