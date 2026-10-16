use app_bootstrap::AppState;
use axum::{
    Json,
    extract::{Extension, Path, Query},
    http::{HeaderMap, HeaderName, HeaderValue, StatusCode, header},
    response::{
        IntoResponse, Response, Sse,
        sse::{Event, KeepAlive},
    },
};
use common::AppError;
use contracts::RuntimeExecuteRequest;
use contracts::auth_runtime::SubjectKind;
use contracts::chat::ChatEvent;
use contracts::chat::ChatRequest;
use contracts::documents::{CitationLookupRequest, CreateDocumentRequest, SessionFilesResponse};
use contracts::workspaces::{CreateChatSessionRequest, UpdateChatSessionRequest};
use std::{convert::Infallible, time::Duration};
use tokio::sync::mpsc::Receiver;
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

use super::{
    app_error_response, app_error_response_for_agent, error_response, operation_guide_agent_type,
};
use crate::auth_guard::{
    authorize_api_key_query_scoped, authorize_session_access,
    authorize_workspace_query_optional_notebook, forbid_api_key, forbid_workspace_api_key,
};
use crate::middleware::RequestState;

pub(crate) async fn runtime_execute_handler(
    Extension(RequestState(state)): Extension<RequestState>,
    payload: Result<Json<RuntimeExecuteRequest>, axum::extract::rejection::JsonRejection>,
) -> Response {
    let Json(req) = match payload {
        Ok(payload) => payload,
        Err(error) => {
            return app_error_response(AppError::validation(
                "invalid_runtime_execute",
                format!("invalid runtime execute JSON: {error}"),
            ));
        }
    };
    if let Err(error) = authorize_api_key_query_scoped(state.auth()) {
        return app_error_response(error);
    }
    if let Some(workspace_uuid) = state.auth().workspace_id() {
        // ADR-0015 §4: scoped-RAG tool calls read the workspace corpus too —
        // reconcile before workspace_doc_scope collects completed docs.
        state
            .workspace()
            .reconcile_local_sources(&workspace_uuid.to_string())
            .await;
    }
    match state.agent().execute_runtime_tools(req).await {
        Ok(response) => (StatusCode::OK, Json(response)).into_response(),
        Err(error) => app_error_response(error),
    }
}

/// POST /api/v1/asr — platform-metered voice input for the chat composer.
/// Short synchronous clips only; audio is forwarded to the ASR provider and
/// never persisted.
pub(crate) async fn asr_handler(
    Extension(RequestState(state)): Extension<RequestState>,
    payload: Result<Json<contracts::chat::AsrRequest>, axum::extract::rejection::JsonRejection>,
) -> Response {
    let Json(req) = match payload {
        Ok(payload) => payload,
        Err(error) => {
            return app_error_response(AppError::validation(
                "invalid_asr_request",
                format!("invalid asr JSON: {error}"),
            ));
        }
    };
    match state.conversation().transcribe_audio(req).await {
        Ok(response) => (StatusCode::OK, Json(response)).into_response(),
        Err(error) => app_error_response(error),
    }
}

#[derive(serde::Deserialize)]
pub(crate) struct AttachmentParseQuery {
    filename: String,
    #[serde(default)]
    mime_type: String,
}

pub(crate) async fn parse_chat_attachment_handler(
    Extension(RequestState(state)): Extension<RequestState>,
    Query(query): Query<AttachmentParseQuery>,
    bytes: axum::body::Bytes,
) -> Response {
    if !matches!(state.auth().subject_kind(), SubjectKind::User) || state.auth().actor_id().is_none() {
        return error_response(StatusCode::UNAUTHORIZED, "unauthorized", "A signed-in user session is required.");
    }
    static PARSERS: std::sync::OnceLock<tokio::sync::Semaphore> = std::sync::OnceLock::new();
    let Ok(_permit) = PARSERS.get_or_init(|| tokio::sync::Semaphore::new(2)).try_acquire() else {
        return error_response(StatusCode::TOO_MANY_REQUESTS, "attachment_parser_busy", "Attachment parsing is busy. Try again shortly.");
    };
    match state.workspace().parse_turn_attachment(&query.filename, &query.mime_type, &bytes).await {
        Ok(attachment) => Json(attachment).into_response(),
        Err(error) => app_error_response(error),
    }
}

#[tracing::instrument(skip(state, headers, req), fields(agent_type = %req.agent_type, request_id = tracing::field::Empty))]
pub(crate) async fn chat_post_handler(
    Extension(RequestState(state)): Extension<RequestState>,
    headers: HeaderMap,
    Json(mut req): Json<ChatRequest>,
) -> Response {
    // Server-authoritative client IP for user_context geo (overwrite any client value).
    let edge_ip = crate::middleware::extract_client_ip(&headers);
    if edge_ip != "unknown" {
        req.client_ip = Some(edge_ip);
    } else {
        req.client_ip = None;
    }
    let source_type = req.source_type.clone();
    if source_type.as_deref() != Some("share") {
        if let Some(session_id) = req.session_id.as_deref() {
            if matches!(state.auth().subject_kind(), SubjectKind::ApiKey) {
                match authorize_session_access(&state, session_id).await {
                    Ok(session) => req.workspace_id = session.workspace_id,
                    Err(error) => {
                        return app_error_response_for_agent(
                            error,
                            operation_guide_agent_type(&req.agent_type),
                        );
                    }
                }
            } else if let Some(session) = state.agent().get_session(session_id).await {
                req.workspace_id = session.workspace_id;
            }
        }
    }
    if let Err(error) =
        authorize_workspace_query_optional_notebook(state.auth(), req.workspace_id.as_deref())
    {
        return app_error_response_for_agent(error, operation_guide_agent_type(&req.agent_type));
    }

    let should_stream = req.stream || accepts_sse(&headers);
    let workspace_id = req
        .workspace_id
        .as_deref()
        .and_then(|value| Uuid::parse_str(value).ok());
    if source_type.as_deref() != Some("share") {
        if let Some(workspace_uuid) = workspace_id {
            // ADR-0015 §4: query-entry reconcile — evict drifted local sources
            // before retrieval. Share/public queries keep snapshot semantics.
            // Best-effort; never fails the chat request.
            state
                .workspace()
                .reconcile_local_sources(&workspace_uuid.to_string())
                .await;
        }
    }
    let agent_type = req.agent_type.clone();
    let query_len = req.query.len();
    let surface = if source_type.as_deref() == Some("share") {
        analytics::Surface::SharedKb
    } else if workspace_id.is_some() {
        analytics::Surface::Workspace
    } else {
        analytics::Surface::Chat
    };
    let request_id = state
        .auth()
        .request_id()
        .map(str::to_string)
        .or_else(|| {
            headers
                .get("x-request-id")
                .and_then(|value| value.to_str().ok())
                .map(str::to_string)
        })
        .unwrap_or_else(|| Uuid::new_v4().to_string());
    tracing::Span::current().record("request_id", &request_id);

    let started_event = if source_type.as_deref() == Some("share") {
        analytics::ProductEventName::SharedKbChatStarted
    } else if agent_type == "search" {
        analytics::ProductEventName::SearchStarted
    } else {
        analytics::ProductEventName::ChatStarted
    };
    state
        .record_product_event_if_available(
            started_event,
            surface,
            analytics::ResultTag::Success,
            None,
            workspace_id,
            serde_json::json!({
                "agent_type": agent_type,
                "query_length": query_len,
                "stream": should_stream,
            }),
        )
        .await;

    if should_stream {
        return chat_live_stream_response(
            state,
            req,
            request_id,
            surface,
            workspace_id,
            agent_type,
            query_len,
        );
    }

    match state.conversation().execute(req).await {
        Ok(response) => (StatusCode::OK, Json(response)).into_response(),
        Err(e) => {
            let event_name = chat_failure_event_name(&agent_type);
            state
                .record_product_event_if_available(
                    event_name,
                    surface,
                    analytics::ResultTag::Failure,
                    None,
                    workspace_id,
                    serde_json::json!({
                        "agent_type": agent_type,
                        "error_code": e.code(),
                        "query_length": query_len,
                    }),
                )
                .await;
            app_error_response_for_agent(e, operation_guide_agent_type(&agent_type))
        }
    }
}

pub(crate) async fn agent_operation_guide_handler(Path(mode): Path<String>) -> Response {
    match app_chat::load_invoke_operation_guide(&mode) {
        Some(guide) => (StatusCode::OK, Json(guide)).into_response(),
        None => error_response(
            StatusCode::NOT_FOUND,
            "unsupported_mode",
            "supported modes: rag, search, index, workspace.create",
        ),
    }
}

fn accepts_sse(headers: &HeaderMap) -> bool {
    headers
        .get(header::ACCEPT)
        .and_then(|value| value.to_str().ok())
        .map(|value| {
            value
                .split(',')
                .any(|item| item.trim() == "text/event-stream")
        })
        .unwrap_or(false)
}

fn chat_live_stream_response(
    state: AppState,
    req: ChatRequest,
    request_id: String,
    surface: analytics::Surface,
    workspace_id: Option<Uuid>,
    agent_type: String,
    query_len: usize,
) -> Response {
    // Bounded SSE channel: a slow/stuck client applies backpressure to the
    // agent loop (emit awaits capacity) instead of growing memory unboundedly.
    let (sender, receiver) = tokio::sync::mpsc::channel(512);
    let request_id_for_task = request_id.clone();
    let agent_type_for_task = agent_type.clone();

    // Shared cancellation token: SseStreamGuard cancels it on stream drop
    // (which happens when the client disconnects), and execute_chat_stream
    // observes it via AgentRequest.cancellation_token to stop work early.
    let cancel = CancellationToken::new();
    let cancel_for_task = cancel.clone();

    tokio::spawn(async move {
        let error_sender = sender.clone();
        if let Err(error) = state
            .conversation()
            .execute_stream(
                req,
                request_id_for_task.clone(),
                sender.clone(),
                cancel_for_task,
            )
            .await
        {
            state
                .record_product_event_if_available(
                    chat_failure_event_name(&agent_type_for_task),
                    surface,
                    analytics::ResultTag::Failure,
                    None,
                    workspace_id,
                    serde_json::json!({
                        "agent_type": agent_type_for_task,
                        "error_code": error.code(),
                        "query_length": query_len,
                    }),
                )
                .await;
            let _ = error_sender
                .send(ChatEvent::Error {
                    request_id: request_id_for_task,
                    code: error.code().to_string(),
                    message: error.message().to_string(),
                })
                .await;
        }
    });

    sse_response_from_receiver(receiver, surface_label(surface), cancel)
}

/// Shared chat SSE framing: every event is gated by [`SseEventOrderTracker`] before flush.
/// Offline contract: [`validate_chat_sse_event_order`]. Production path must not bypass this helper.
fn sse_response_from_receiver(
    mut receiver: Receiver<ChatEvent>,
    surface: &'static str,
    cancel: CancellationToken,
) -> Response {
    let stream = async_stream::stream! {
        let _guard = SseStreamGuard(surface, cancel);
        telemetry::prometheus::inc_sse_streams(surface);
        let mut order = crate::SseEventOrderTracker::new();

        while let Some(event) = receiver.recv().await {
            let event_name = sse_event_name(&event);
            // Contract gate before flush — patho/unit tests exercise the same tracker.
            if let Err(violation) = order.observe(event_name) {
                // Do not emit post-terminal / out-of-order frames (CAP-STREAM).
                tracing::error!(
                    stage = "sse_order",
                    surface,
                    event = event_name,
                    error = %violation,
                    "SSE event order violation; dropping event"
                );
                continue;
            }
            telemetry::prometheus::observe_sse_event(surface, event_name);
            yield Ok::<_, Infallible>(sse_event(event_name, &event));
        }
        // Full-sequence validate (start … done|error) when the receiver ends.
        if let Err(violation) = order.finish() {
            tracing::warn!(
                stage = "sse_order",
                surface,
                error = %violation,
                events = ?order.event_names(),
                "SSE stream ended with incomplete event order"
            );
        }
    };

    let mut response = Sse::new(stream)
        .keep_alive(
            KeepAlive::new()
                .interval(Duration::from_secs(15))
                .text("keep-alive"),
        )
        .into_response();
    add_sse_headers(&mut response);
    response
}

fn sse_event(event_name: &str, payload: &ChatEvent) -> Event {
    Event::default()
        .event(event_name)
        .data(serde_json::to_string(payload).unwrap_or_default())
}

fn sse_event_name(event: &ChatEvent) -> &'static str {
    match event {
        ChatEvent::Start { .. } => "start",
        ChatEvent::OperationGuide { .. } => "operation_guide",
        ChatEvent::Activity { .. } => "activity",
        ChatEvent::AnswerStart { .. } => "answer_start",
        ChatEvent::Trace { .. } => "trace",
        ChatEvent::Token { .. } => "token",
        ChatEvent::ReasoningSummaryDelta { .. } => "reasoning_summary_delta",
        ChatEvent::Citations { .. } => "citations",
        ChatEvent::Done { .. } => "done",
        ChatEvent::Error { .. } => "error",
    }
}

fn chat_failure_event_name(agent_type: &str) -> analytics::ProductEventName {
    if agent_type == "search" {
        analytics::ProductEventName::SearchFailed
    } else {
        analytics::ProductEventName::ChatFailed
    }
}

pub(crate) fn add_sse_headers(response: &mut Response) {
    let headers = response.headers_mut();
    // no-transform: prevent proxies from re-encoding/buffering the event stream
    // (gzip-transforming proxies batch small activity frames — 2026-07-23 UX diag).
    headers.insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("no-cache, no-transform"),
    );
    headers.insert(
        HeaderName::from_static("x-accel-buffering"),
        HeaderValue::from_static("no"),
    );
}

fn surface_label(surface: analytics::Surface) -> &'static str {
    match surface {
        analytics::Surface::SharedKb => "shared_kb",
        analytics::Surface::Chat => "chat",
        _ => "workspace",
    }
}

struct SseStreamGuard(&'static str, CancellationToken);

impl Drop for SseStreamGuard {
    fn drop(&mut self) {
        telemetry::prometheus::dec_sse_streams(self.0);
        self.1.cancel();
    }
}
#[derive(Debug, serde::Deserialize)]
pub(crate) struct SearchQueryParams {
    pub q: String,
    #[allow(dead_code)]
    pub scope: Option<String>,
}

pub(crate) async fn search_handler(
    Extension(RequestState(state)): Extension<RequestState>,
    Query(params): Query<SearchQueryParams>,
) -> Response {
    if let Err(error) = forbid_workspace_api_key(
        state.auth(),
        "workspace API keys cannot use org-wide search; use workspace.search_query via MCP",
    ) {
        return app_error_response(error);
    }
    let (notebooks, sessions, sources) = state.agent().search(&params.q).await;
    (
        StatusCode::OK,
        Json(serde_json::json!({
            "workspaces": notebooks,
            "sessions": sessions,
            "sources": sources,
        })),
    )
        .into_response()
}

#[derive(Debug, serde::Deserialize)]
pub(crate) struct ChatSessionsQuery {
    pub workspace_id: Option<String>,
}

impl ChatSessionsQuery {
    pub(crate) fn workspace_id(&self) -> Option<&str> {
        self.workspace_id.as_deref()
    }
}

pub(crate) async fn list_chat_sessions_handler(
    Extension(RequestState(state)): Extension<RequestState>,
    Query(params): Query<ChatSessionsQuery>,
) -> Response {
    if params
        .workspace_id()
        .is_some_and(|value| Uuid::parse_str(value).is_err())
    {
        return app_error_response(AppError::validation(
            "invalid_workspace_id",
            "workspace_id must be a valid UUID",
        ));
    }
    if let Err(error) =
        authorize_workspace_query_optional_notebook(state.auth(), params.workspace_id())
    {
        return app_error_response(error);
    }
    let sessions = state.agent().list_sessions(params.workspace_id()).await;
    (
        StatusCode::OK,
        Json(contracts::workspaces::ChatSessionListResponse { sessions }),
    )
        .into_response()
}
pub(crate) async fn create_chat_session_handler(
    Extension(RequestState(state)): Extension<RequestState>,
    Json(req): Json<CreateChatSessionRequest>,
) -> Response {
    if let Err(error) =
        authorize_workspace_query_optional_notebook(state.auth(), req.workspace_id.as_deref())
    {
        return app_error_response(error);
    }
    match state.agent().create_session(req).await {
        Ok(session) => (StatusCode::CREATED, Json(session)).into_response(),
        Err(error) => app_error_response(error),
    }
}

pub(crate) async fn get_chat_session_handler(
    Extension(RequestState(state)): Extension<RequestState>,
    Path(session_id): Path<String>,
) -> Response {
    match authorize_session_access(&state, &session_id).await {
        Ok(session) => (StatusCode::OK, Json(session)).into_response(),
        Err(error) => app_error_response(error),
    }
}

pub(crate) async fn update_chat_session_handler(
    Extension(RequestState(state)): Extension<RequestState>,
    Path(session_id): Path<String>,
    Json(req): Json<UpdateChatSessionRequest>,
) -> Response {
    if let Err(error) = authorize_session_access(&state, &session_id).await {
        return app_error_response(error);
    }
    match state.agent().update_session(&session_id, req).await {
        Ok(session) => (StatusCode::OK, Json(session)).into_response(),
        Err(error) => app_error_response(error),
    }
}

pub(crate) async fn create_chat_session_file_handler(
    Extension(RequestState(state)): Extension<RequestState>,
    Path(session_id): Path<String>,
    Json(req): Json<CreateDocumentRequest>,
) -> Response {
    if let Err(error) = authorize_session_access(&state, &session_id).await {
        return app_error_response(error);
    }
    match state
        .agent()
        .create_session_file_upload(&session_id, req)
        .await
    {
        Ok(response) => (StatusCode::CREATED, Json(response)).into_response(),
        Err(error) => app_error_response(error),
    }
}

pub(crate) async fn list_chat_session_files_handler(
    Extension(RequestState(state)): Extension<RequestState>,
    Path(session_id): Path<String>,
) -> Response {
    if let Err(error) = authorize_session_access(&state, &session_id).await {
        return app_error_response(error);
    }
    match state.agent().list_session_files(&session_id).await {
        Ok(response) => (StatusCode::OK, Json(response)).into_response(),
        Err(error) => app_error_response(error),
    }
}

pub(crate) async fn delete_chat_session_file_handler(
    Extension(RequestState(state)): Extension<RequestState>,
    Path((session_id, binding_id)): Path<(String, String)>,
) -> Response {
    if let Err(error) = authorize_session_access(&state, &session_id).await {
        return app_error_response(error);
    }
    match state
        .agent()
        .delete_session_file(&session_id, &binding_id)
        .await
    {
        Ok(response) => (StatusCode::OK, Json(response)).into_response(),
        Err(error) => app_error_response(error),
    }
}

pub(crate) async fn delete_chat_session_handler(
    Extension(RequestState(state)): Extension<RequestState>,
    Path(session_id): Path<String>,
) -> Response {
    if let Err(error) = authorize_session_access(&state, &session_id).await {
        return app_error_response(error);
    }
    match state.agent().delete_session(&session_id).await {
        Ok(status) => (StatusCode::OK, Json(status)).into_response(),
        Err(error) => app_error_response(error),
    }
}

pub(crate) async fn get_chat_messages_handler(
    Extension(RequestState(state)): Extension<RequestState>,
    Path(session_id): Path<String>,
) -> Response {
    if let Err(error) = authorize_session_access(&state, &session_id).await {
        return app_error_response(error);
    }
    match state.agent().list_messages(&session_id).await {
        Ok(messages) => (
            StatusCode::OK,
            Json(contracts::chat::ChatMessageListResponse { messages }),
        )
            .into_response(),
        Err(error) => app_error_response(error),
    }
}

/// Edit-and-resend seam: delete the user message `from_message_id` and every
/// later message in the session; the client then streams a fresh turn.
pub(crate) async fn truncate_chat_messages_handler(
    Extension(RequestState(state)): Extension<RequestState>,
    Path(session_id): Path<String>,
    Json(req): Json<contracts::chat::TruncateMessagesRequest>,
) -> Response {
    if let Err(error) = authorize_session_access(&state, &session_id).await {
        return app_error_response(error);
    }
    match state
        .agent()
        .truncate_messages(&session_id, req.from_message_id)
        .await
    {
        Ok(deleted) => (
            StatusCode::OK,
            Json(contracts::chat::TruncateMessagesResponse { deleted }),
        )
            .into_response(),
        Err(error) => app_error_response(error),
    }
}

pub(crate) async fn citation_lookup_handler(
    Extension(RequestState(state)): Extension<RequestState>,
    Json(req): Json<CitationLookupRequest>,
) -> Response {
    if let Err(error) = forbid_workspace_api_key(
        state.auth(),
        "workspace API keys cannot use citation lookup; use MCP query tools instead",
    ) {
        return app_error_response(error);
    }
    match state
        .agent()
        .lookup_citation(&req.session_id, req.message_id, req.citation_id)
        .await
    {
        Ok(detail) => {
            let metadata = serde_json::json!({
                "message_id": req.message_id,
                "citation_id": req.citation_id,
                "doc_id": detail.doc_id.clone(),
                "chunk_id": detail.chunk_id.clone(),
                "page": detail.page,
            });
            state
                .record_product_event_if_available(
                    analytics::ProductEventName::CitationOpened,
                    analytics::Surface::Workspace,
                    analytics::ResultTag::Success,
                    uuid::Uuid::parse_str(&req.session_id).ok(),
                    None,
                    metadata.clone(),
                )
                .await;
            state
                .record_product_event_if_available(
                    analytics::ProductEventName::SourceFocused,
                    analytics::Surface::Workspace,
                    analytics::ResultTag::Success,
                    uuid::Uuid::parse_str(&req.session_id).ok(),
                    None,
                    metadata,
                )
                .await;
            (StatusCode::OK, Json(detail)).into_response()
        }
        Err(error) => app_error_response(error),
    }
}

pub(crate) async fn citation_asset_handler(
    Extension(RequestState(state)): Extension<RequestState>,
    Path(asset_id): Path<String>,
) -> Response {
    if let Err(error) = forbid_workspace_api_key(
        state.auth(),
        "workspace API keys cannot fetch citation assets directly",
    ) {
        return app_error_response(error);
    }
    match state.agent().get_citation_asset(&asset_id).await {
        Ok((bytes, mime_type)) => {
            (StatusCode::OK, [(header::CONTENT_TYPE, mime_type)], bytes).into_response()
        }
        Err(error) => app_error_response(error),
    }
}
pub(crate) async fn message_feedback_handler(
    Extension(RequestState(state)): Extension<RequestState>,
    Json(req): Json<contracts::chat::MessageFeedbackRequest>,
) -> Response {
    if let Err(error) = forbid_api_key(state.auth(), "message feedback requires a user session") {
        return app_error_response(error);
    }
    let rating = match req.rating {
        contracts::chat::MessageFeedbackRating::Up => "up",
        contracts::chat::MessageFeedbackRating::Down => "down",
    };
    let metadata = serde_json::json!({
        "message_id": req.message_id,
        "rating": rating,
    });
    state
        .record_product_event_if_available(
            analytics::ProductEventName::MessageFeedback,
            analytics::Surface::Workspace,
            analytics::ResultTag::Success,
            uuid::Uuid::parse_str(&req.session_id).ok(),
            None,
            metadata,
        )
        .await;
    (StatusCode::OK, Json(contracts::auth::EmptyResponse {})).into_response()
}
// ---------------------------------------------------------------------------
// Agent capabilities
// ---------------------------------------------------------------------------

pub(crate) async fn agent_capabilities_handler() -> Response {
    let response = agent_tools::capability::build_capabilities_response();
    (StatusCode::OK, Json(response)).into_response()
}
