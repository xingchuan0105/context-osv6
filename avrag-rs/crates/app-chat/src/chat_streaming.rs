use common::AppError;
use tokio::sync::mpsc::Sender;
use tokio_util::sync::CancellationToken;

use crate::context::ChatContext;
use agent_loop::events::{AgentEvent, AgentEventSink};
use contracts::chat::ChatEvent;
pub const STREAM_PLACEHOLDER_MESSAGE_ID: i64 = 0;
const STREAM_TOKEN_CHUNK_CHARS: usize = 64;

pub fn stream_event_message_id(message_id: Option<i64>) -> i64 {
    message_id.unwrap_or(STREAM_PLACEHOLDER_MESSAGE_ID)
}

pub fn chunk_text_for_stream(text: &str) -> Vec<String> {
    let chars = text.chars().collect::<Vec<_>>();

    if chars.is_empty() {
        return Vec::new();
    }

    chars
        .chunks(STREAM_TOKEN_CHUNK_CHARS)
        .map(|chunk| chunk.iter().collect::<String>())
        .collect()
}

pub async fn emit_buffered_agent_answer_if_needed(
    sink: &agent_loop::sse_sink::SseSink,
    answer: &str,
) {
    if sink.has_message_delta() || answer.is_empty() {
        return;
    }

    for chunk in chunk_text_for_stream(answer) {
        let _ = sink.emit(AgentEvent::MessageDelta { text: chunk }).await;
    }
}

pub fn chat_done_payload(response: &contracts::chat::ChatResponse) -> serde_json::Value {
    // The terminal `done` event carries the full ChatResponse so clients can finalize.
    // Three fields carry large payloads that are redundant at done time:
    //   - `citations[].content` (full chunk text) — already in the `citations` SSE event
    //   - `tool_results[].data` (raw retrieval output, all chunks) — internal/debug only
    //   - `sources[].snippet` (search result excerpts)
    // Together these can be ~1.5 MB, landing in a single HTTP chunked frame that exceeds
    // the client's stream-read window — so the done event is dropped intermittently
    // (verified via tcpdump: server emits done, client reqwest never delivers it).
    // Strip them here; clients that need citation content already have it from the
    // `citations` event. Structural fields (tool name/status, citation ids, scores) stay.
    let mut trimmed = response.clone();
    for citation in &mut trimmed.citations {
        citation.content = None;
    }
    for tool_result in &mut trimmed.tool_results {
        tool_result.data = None;
    }
    for source in &mut trimmed.sources {
        source.snippet = None;
    }
    serde_json::to_value(&trimmed).unwrap_or_else(|_| serde_json::json!({}))
}

impl ChatContext {
    pub async fn execute_chat_stream(
        &self,
        mut req: contracts::chat::ChatRequest,
        request_id: String,
        sender: Sender<ChatEvent>,
        token: CancellationToken,
    ) -> Result<(), AppError> {
        if req.query.trim().is_empty() {
            return Err(AppError::validation("query_required", "query is required"));
        }

        let workspace_id = self.resolve_request_workspace(&mut req).await?;
        let state = self.with_owner_pays_auth(workspace_id).await;
        // Review P0-2: the SSE path is the frontend's main chat surface — the
        // same binding-derived scope enforcement and session-file injection
        // must apply here as in the non-streaming pipeline.
        // Single freeze (review P1-5): identical to the non-streaming entry.
        let mut turn_scope_facts = state
            .turn_scope_facts(
                req.session_id.as_deref().and_then(|v| uuid::Uuid::parse_str(v).ok()),
                workspace_id,
            )
            .await?;
        turn_scope_facts.history_boundary = match (
            req.session_id.as_deref().and_then(|v| uuid::Uuid::parse_str(v).ok()),
            state.chat_persistence(),
        ) {
            (Some(session_uuid), Some(persistence)) => persistence
                .list_messages(&state.auth, session_uuid)
                .await
                .map(|messages| messages.len())?,
            _ => 0,
        };
        // Same share-surface defaults as the non-streaming entry (SSE is
        // the share page's live path): the shared corpus is the scope.
        state.apply_share_defaults(&mut req).await?;
        crate::chat::enforce_agent_scope(&state, &mut req, &turn_scope_facts, workspace_id).await?;
        crate::chat::execute_pipeline_stream(
            state,
            req,
            request_id,
            sender,
            token,
            crate::chat::PipelineLane::Agent,
            turn_scope_facts,
        )
        .await
    }

    /// Write-lane streaming entry (SSE).
    pub async fn execute_write_stream(
        &self,
        req: contracts::chat::ChatRequest,
        request_id: String,
        sender: Sender<ChatEvent>,
        token: CancellationToken,
    ) -> Result<(), AppError> {
        if req.query.trim().is_empty() {
            return Err(AppError::validation("query_required", "query is required"));
        }

        let workspace_id = req
            .workspace_id
            .as_deref()
            .map(|id| {
                app_core::parse_uuid_or_app_error(
                    id,
                    "invalid_workspace_id",
                    "workspace_id must be a valid UUID",
                )
            })
            .transpose()?
            .or_else(|| self.auth.workspace_id());
        let state = self.with_owner_pays_auth(workspace_id).await;
        crate::chat::execute_pipeline_stream(
            state,
            req,
            request_id,
            sender,
            token,
            crate::chat::PipelineLane::Write,
            Default::default(),
        )
        .await
    }
}
