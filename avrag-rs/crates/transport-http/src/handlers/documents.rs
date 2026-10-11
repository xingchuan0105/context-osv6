use axum::{
    Json,
    extract::{Extension, Path, Query},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use common::{AddUrlSourceRequest, AppError, CreateDocumentRequest, UpdateDocumentRequest};

use super::chat::ChatSessionsQuery;
use super::{app_error_response, error_response};
use crate::auth_guard::{
    authorize_document_access, authorize_document_access_index_or_query,
    authorize_workspace_notebook_str, authorize_workspace_query_optional_notebook,
    index_permission,
};
use crate::middleware::RequestState;

pub(crate) async fn list_documents_handler(
    Extension(RequestState(state)): Extension<RequestState>,
    Query(params): Query<ChatSessionsQuery>,
) -> Response {
    if let Err(error) =
        authorize_workspace_query_optional_notebook(state.auth(), params.workspace_id())
    {
        return app_error_response(error);
    }
    let documents = state
        .workspace()
        .list_documents(params.workspace_id(), None)
        .await;
    (
        StatusCode::OK,
        Json(common::DocumentsResponse { documents }),
    )
        .into_response()
}

pub(crate) async fn create_document_upload_handler(
    Extension(RequestState(state)): Extension<RequestState>,
    Path(workspace_id): Path<String>,
    Json(req): Json<CreateDocumentRequest>,
) -> Response {
    if let Err(error) =
        authorize_workspace_notebook_str(state.auth(), index_permission(), &workspace_id)
    {
        return app_error_response(error);
    }
    match state
        .workspace()
        .create_document_upload(&workspace_id, req)
        .await
    {
        Ok(resp) => (StatusCode::CREATED, Json(resp)).into_response(),
        Err(error) => app_error_response(error),
    }
}

pub(crate) async fn add_url_source_handler(
    Extension(RequestState(state)): Extension<RequestState>,
    Path(workspace_id): Path<String>,
    Json(req): Json<AddUrlSourceRequest>,
) -> Response {
    if let Err(error) =
        authorize_workspace_notebook_str(state.auth(), index_permission(), &workspace_id)
    {
        return app_error_response(error);
    }
    match state.workspace().add_url_source(&workspace_id, req).await {
        Ok(resp) => (StatusCode::CREATED, Json(resp)).into_response(),
        Err(error) => app_error_response(error),
    }
}

pub(crate) async fn list_sources_handler(
    Extension(RequestState(state)): Extension<RequestState>,
    Query(params): Query<ChatSessionsQuery>,
) -> Response {
    if let Err(error) =
        authorize_workspace_query_optional_notebook(state.auth(), params.workspace_id())
    {
        return app_error_response(error);
    }
    let sources = state.workspace().list_sources(params.workspace_id()).await;
    (StatusCode::OK, Json(common::SourcesResponse { sources })).into_response()
}

pub(crate) async fn update_document_handler(
    Extension(RequestState(state)): Extension<RequestState>,
    Path(document_id): Path<String>,
    Json(req): Json<UpdateDocumentRequest>,
) -> Response {
    if let Err(error) = authorize_document_access(&state, &document_id, index_permission()).await {
        return app_error_response(error);
    }
    match state.workspace().update_document(&document_id, req).await {
        Ok(_) => {
            let document = state
                .workspace()
                .list_documents(None, Some(&document_id))
                .await
                .into_iter()
                .next();
            match document {
                Some(document) => (StatusCode::OK, Json(document)).into_response(),
                None => error_response(
                    StatusCode::NOT_FOUND,
                    "document_not_found",
                    "document not found",
                ),
            }
        }
        Err(error) => app_error_response(error),
    }
}

pub(crate) async fn delete_document_handler(
    Extension(RequestState(state)): Extension<RequestState>,
    Path(document_id): Path<String>,
) -> Response {
    if let Err(error) = authorize_document_access(&state, &document_id, index_permission()).await {
        return app_error_response(error);
    }
    match state.workspace().delete_document(&document_id).await {
        Ok(_) => (StatusCode::OK, Json(contracts::auth::EmptyResponse {})).into_response(),
        Err(error) => app_error_response(error),
    }
}

pub(crate) async fn get_document_status_handler(
    Extension(RequestState(state)): Extension<RequestState>,
    Path(document_id): Path<String>,
) -> Response {
    if let Err(error) = authorize_document_access_index_or_query(&state, &document_id).await {
        return app_error_response(error);
    }
    let document = state
        .workspace()
        .list_documents(None, Some(&document_id))
        .await
        .into_iter()
        .next();
    match document {
        Some(document) => (
            StatusCode::OK,
            Json(contracts::documents::DocumentStatusResponse {
                status: document.status.as_str().to_string(),
            }),
        )
            .into_response(),
        None => error_response(
            StatusCode::NOT_FOUND,
            "document_not_found",
            "document not found",
        ),
    }
}

pub(crate) async fn get_document_content_handler(
    Extension(RequestState(state)): Extension<RequestState>,
    Path(document_id): Path<String>,
) -> Response {
    if let Err(error) = authorize_document_access_index_or_query(&state, &document_id).await {
        return app_error_response(error);
    }
    match state.workspace().get_document_content(&document_id).await {
        Ok(resp) => (StatusCode::OK, Json(resp)).into_response(),
        Err(error) => app_error_response(error),
    }
}

#[derive(Debug, serde::Deserialize)]
pub(crate) struct ParsedPreviewQuery {
    pub cursor: Option<usize>,
    pub limit: Option<usize>,
}

pub(crate) async fn get_parsed_preview_handler(
    Extension(RequestState(state)): Extension<RequestState>,
    Path(document_id): Path<String>,
    Query(params): Query<ParsedPreviewQuery>,
) -> Response {
    if let Err(error) = authorize_document_access_index_or_query(&state, &document_id).await {
        return app_error_response(error);
    }
    match state
        .workspace()
        .get_parsed_preview(
            &document_id,
            params.cursor.unwrap_or(0),
            params.limit.unwrap_or(50),
        )
        .await
    {
        Ok(resp) => (StatusCode::OK, Json(resp)).into_response(),
        Err(error) => app_error_response(error),
    }
}

pub(crate) async fn reindex_document_handler(
    Extension(RequestState(state)): Extension<RequestState>,
    Path(document_id): Path<String>,
) -> Response {
    if let Err(error) = authorize_document_access(&state, &document_id, index_permission()).await {
        return app_error_response(error);
    }
    match state.workspace().reindex_document(&document_id).await {
        Ok(_) => (
            StatusCode::ACCEPTED,
            Json(contracts::auth::EmptyResponse {}),
        )
            .into_response(),
        Err(error) => app_error_response(error),
    }
}

/// D2: per-document status push stream (PG `doc_status` NOTIFY → SSE).
/// Emits an immediate `snapshot` event so a subscriber that connects after
/// the last transition still lands on current state, then forwards live
/// `status` events for this document until a terminal status closes the
/// stream. The panel replaces its 5s poll with this; polling stays as the
/// degraded path when the stream errors or PG is not configured.
pub(crate) async fn document_status_stream_handler(
    Extension(RequestState(state)): Extension<RequestState>,
    Path(document_id): Path<String>,
) -> Response {
    if let Err(error) = authorize_document_access(&state, &document_id, index_permission()).await {
        return app_error_response(error);
    }
    let Some(pool) = state.postgres_pool().cloned() else {
        return app_error_response(AppError::internal("postgres not configured"));
    };

    let stream = async_stream::stream! {
        // LISTEN first: transitions between the snapshot read and the
        // subscription would otherwise be missed — PG buffers notifications
        // on the listener socket until `recv`.
        let mut listener = match sqlx::postgres::PgListener::connect_with(&pool).await {
            Ok(l) => l,
            Err(_) => return,
        };
        if listener.listen("doc_status").await.is_err() {
            return;
        }

        let snapshot = state
            .workspace()
            .list_documents(None, Some(&document_id))
            .await
            .into_iter()
            .next();
        let Some(snapshot) = snapshot else { return };
        let terminal = is_terminal_status(snapshot.status.as_str());
        yield Ok::<_, std::convert::Infallible>(axum::response::sse::Event::default()
            .event("snapshot")
            .data(serde_json::to_string(&doc_status_event(&snapshot)).unwrap_or_default()));
        if terminal {
            return;
        }

        loop {
            match listener.recv().await {
                Ok(notification) => {
                    let Ok(payload) = serde_json::from_str::<serde_json::Value>(
                        notification.payload(),
                    ) else {
                        continue;
                    };
                    if payload.get("document_id").and_then(|v| v.as_str())
                        != Some(document_id.as_str())
                    {
                        continue;
                    }
                    let terminal = payload
                        .get("status")
                        .and_then(|v| v.as_str())
                        .is_some_and(is_terminal_status);
                    yield Ok::<_, std::convert::Infallible>(axum::response::sse::Event::default()
                        .event("status")
                        .data(payload.to_string()));
                    if terminal {
                        return;
                    }
                }
                Err(_) => return,
            }
        }
    };

    let mut response = axum::response::Sse::new(stream)
        .keep_alive(
            axum::response::sse::KeepAlive::new()
                .interval(std::time::Duration::from_secs(15))
                .text("keep-alive"),
        )
        .into_response();
    super::chat::add_sse_headers(&mut response);
    response
}

fn doc_status_event(doc: &common::documents::Document) -> serde_json::Value {
    serde_json::to_value(contracts::documents::DocumentStatusEvent {
        document_id: doc.id.clone(),
        status: doc.status.as_str().to_string(),
        pipeline_stage: doc.pipeline_stage.clone(),
        pipeline_done: doc.pipeline_done,
        pipeline_total: doc.pipeline_total,
    })
    .unwrap_or_default()
}

fn is_terminal_status(status: &str) -> bool {
    matches!(status, "completed" | "failed" | "upload_invalid" | "deleted")
}

pub(crate) async fn complete_document_upload_handler(
    Extension(RequestState(state)): Extension<RequestState>,
    Path(document_id): Path<String>,
) -> Response {
    if let Err(error) = authorize_document_access(&state, &document_id, index_permission()).await {
        return app_error_response(error);
    }
    match state
        .workspace()
        .complete_document_upload(&document_id)
        .await
    {
        Ok(_) => (StatusCode::OK, Json(contracts::auth::EmptyResponse {})).into_response(),
        Err(error) => app_error_response(error),
    }
}

#[cfg(test)]
mod tests {
    use super::{doc_status_event, is_terminal_status};

    fn doc() -> common::documents::Document {
        common::documents::Document {
            id: "doc-1".into(),
            owner_user_id: "user-1".into(),
            workspace_id: Some("ws-1".into()),
            owner_id: "user-1".into(),
            file_name: "a.pdf".into(),
            mime_type: "application/pdf".into(),
            file_size: 1,
            origin: "upload".into(),
            status: contracts::documents::DocumentStatus::Processing,
            pipeline_stage: Some("index".into()),
            pipeline_done: Some(3),
            pipeline_total: Some(8),
            chunk_count: 0,
            created_at: String::new(),
            updated_at: String::new(),
        }
    }

    #[test]
    fn status_event_carries_pipeline_fields() {
        let event = doc_status_event(&doc());
        assert_eq!(event["document_id"], "doc-1");
        assert_eq!(event["status"], "processing");
        assert_eq!(event["pipeline_stage"], "index");
        assert_eq!(event["pipeline_done"], 3);
        assert_eq!(event["pipeline_total"], 8);
        // NOTIFY 透传载荷与快照同构 → 可反序列化为同一契约
        let parsed: contracts::documents::DocumentStatusEvent =
            serde_json::from_value(event).unwrap();
        assert_eq!(parsed.document_id, "doc-1");
    }

    #[test]
    fn terminal_status_set_closes_stream() {
        for status in ["completed", "failed", "upload_invalid", "deleted"] {
            assert!(is_terminal_status(status), "{status} must close the stream");
        }
        for status in ["pending", "enqueueing", "queued", "processing", "deleting"] {
            assert!(!is_terminal_status(status));
        }
    }
}
