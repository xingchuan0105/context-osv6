use axum::{
    Json,
    extract::{Extension, Path},
    http::StatusCode,
    response::{IntoResponse, Response},
};

use super::super::app_error_response;
use crate::auth_guard::{authorize_workspace_notebook_str, index_permission, query_permission};
use crate::middleware::RequestState;

/// `POST /workspaces/{id}/sources/group` — 重新跑主题分组（LLM 计费调用）。
pub(crate) async fn group_workspace_sources_handler(
    Extension(RequestState(state)): Extension<RequestState>,
    Path(id): Path<String>,
) -> Response {
    if let Err(error) = authorize_workspace_notebook_str(state.auth(), index_permission(), &id) {
        return app_error_response(error);
    }
    match state.workspace().group_workspace_sources(&id).await {
        Ok(resp) => (StatusCode::OK, Json(resp)).into_response(),
        Err(error) => app_error_response(error),
    }
}

/// `GET /workspaces/{id}/sources/group` — 读持久化分组（未分组过为空负载）。
pub(crate) async fn get_workspace_source_groups_handler(
    Extension(RequestState(state)): Extension<RequestState>,
    Path(id): Path<String>,
) -> Response {
    if let Err(error) = authorize_workspace_notebook_str(state.auth(), query_permission(), &id) {
        return app_error_response(error);
    }
    match state.workspace().workspace_source_groups(&id).await {
        Ok(resp) => (StatusCode::OK, Json(resp)).into_response(),
        Err(error) => app_error_response(error),
    }
}

/// `DELETE /workspaces/{id}/sources/group` — 清除分组，回到平铺列表。
pub(crate) async fn clear_workspace_source_groups_handler(
    Extension(RequestState(state)): Extension<RequestState>,
    Path(id): Path<String>,
) -> Response {
    if let Err(error) = authorize_workspace_notebook_str(state.auth(), index_permission(), &id) {
        return app_error_response(error);
    }
    match state.workspace().clear_workspace_source_groups(&id).await {
        Ok(resp) => (StatusCode::OK, Json(resp)).into_response(),
        Err(error) => app_error_response(error),
    }
}
