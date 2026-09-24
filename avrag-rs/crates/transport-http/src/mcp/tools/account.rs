use app_bootstrap::AppState;
use common::{AppError, CreateWorkspaceRequest};
use serde_json::{Value, json};

use crate::auth_guard::{
    account_create_permission, account_list_permission, authorize_account_tool,
};
use crate::mcp::catalog;

pub(crate) async fn create_workspace(
    state: &AppState,
    arguments: &Value,
) -> Result<Value, AppError> {
    authorize_account_tool(state.auth(), account_create_permission())?;
    let name = arguments
        .get("name")
        .and_then(|value| value.as_str())
        .unwrap_or_default()
        .trim()
        .to_string();
    if name.is_empty() {
        return Err(AppError::validation("name_required", "name is required"));
    }
    let description = arguments
        .get("description")
        .and_then(|value| value.as_str())
        .unwrap_or_default()
        .trim()
        .to_string();
    let notebook = state
        .workspace()
        .create_workspace(CreateWorkspaceRequest { name, description })
        .await?;
    Ok(catalog::success_result(
        "account.create_workspace",
        None,
        json!({ "workspace": notebook }),
        vec![
            "Create a workspace API key via POST /api/v1/workspaces/{id}/api-keys (index+query permissions)",
            "workspace.create_upload or workspace.add_url_source",
            "workspace.rag_query after documents are completed",
        ],
    ))
}

pub(crate) async fn list_workspaces(
    state: &AppState,
    _arguments: &Value,
) -> Result<Value, AppError> {
    authorize_account_tool(state.auth(), account_list_permission())?;
    let workspaces = state.workspace().list_workspaces().await;
    Ok(catalog::success_result(
        "account.list_workspaces",
        None,
        json!({ "workspaces": workspaces }),
        vec!["account.create_workspace to add another workspace"],
    ))
}
