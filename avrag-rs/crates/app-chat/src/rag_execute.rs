use common::AppError;

use crate::context::ChatContext;

impl ChatContext {
    /// ToolCall runtime execute (not the retired execute-plan HTTP surface).
    pub async fn execute_runtime_tools(
        &self,
        req: contracts::RuntimeExecuteRequest,
    ) -> Result<contracts::RuntimeExecuteResponse, AppError> {
        if req.calls.is_empty() {
            return Err(AppError::validation(
                "invalid_calls",
                "calls must not be empty",
            ));
        }

        if let Some(rag_runtime) = self.orchestrator.rag_runtime() {
            let scope = self.workspace_doc_scope().await?;
            let results = futures::future::join_all(req.calls.into_iter().map(|call| {
                avrag_rag_core::runtime::scoped_rag_dispatch::dispatch_scoped(
                    rag_runtime,
                    &self.auth,
                    call,
                    &scope,
                )
            }))
            .await;
            return Ok(contracts::RuntimeExecuteResponse { results });
        }

        Err(AppError::validation(
            "rag_runtime_not_configured",
            "RAG runtime execute requires rag_runtime to be configured.",
        ))
    }

    /// Derive the enforcement scope from the authenticated workspace: all
    /// completed document ids in `auth.workspace_id()`.
    ///
    /// Empty only when auth carries no workspace scope (scope is then unenforced
    /// upstream). A missing/errored document store fails closed instead of
    /// degrading to an unenforced empty scope.
    pub(crate) async fn workspace_doc_scope(&self) -> Result<Vec<String>, AppError> {
        let Some(workspace_id) = self.auth.workspace_id() else {
            return Ok(Vec::new());
        };
        self.documents
            .completed_workspace_doc_ids(&self.auth, &self.storage, &workspace_id.to_string())
            .await
    }

    /// Share-surface defaults: a share call is asking against the shared
    /// workspace's corpus. Empty doc_scope resolves to the workspace's
    /// completed documents (the share store exposes the whole set — there
    /// is no partial-source share); absent capabilities default to rag.
    /// Explicit caller scope/capabilities always win. Shared by the
    /// streaming and non-streaming chat entries.
    pub(crate) async fn apply_share_defaults(
        &self,
        req: &mut contracts::chat::ChatRequest,
    ) -> Result<(), AppError> {
        if req.source_type.as_deref() != Some("share") {
            return Ok(());
        }
        if req.doc_scope.is_empty() {
            req.doc_scope = self.workspace_doc_scope().await?;
        }
        if req.capabilities.is_none() {
            req.capabilities = Some(vec!["rag".to_string()]);
        }
        Ok(())
    }
}
