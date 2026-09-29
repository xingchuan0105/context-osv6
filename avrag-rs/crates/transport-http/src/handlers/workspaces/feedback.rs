//! User feedback inbox HTTP handler (D-FB, design 2026-09-28).

use axum::{
    Json,
    extract::Extension,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use common::SubmitFeedbackRequest;

use super::super::app_error_response;
use crate::auth_guard::require_user_session;
use crate::middleware::RequestState;

pub(crate) async fn submit_feedback_handler(
    Extension(RequestState(state)): Extension<RequestState>,
    Json(body): Json<SubmitFeedbackRequest>,
) -> Response {
    if let Err(error) = require_user_session(
        state.auth(),
        "this endpoint requires a signed-in user session",
    ) {
        return app_error_response(error);
    }
    match state
        .admin_api()
        .submit_feedback(
            &body.kind,
            &body.message,
            body.page_url.as_deref().unwrap_or_default(),
            body.locale.as_deref().unwrap_or_default(),
            body.app_version.as_deref().unwrap_or_default(),
        )
        .await
    {
        Ok(feedback) => (StatusCode::CREATED, Json(feedback)).into_response(),
        Err(error) => app_error_response(error),
    }
}
