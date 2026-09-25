use async_trait::async_trait;
use contracts::auth_runtime::AuthContext;
use uuid::Uuid;

/// Write-side port for the DAG stage-document node (ADR-0012 §4).
///
/// The runtime bridge calls this when the model emits
/// `client.stage_document(title, markdown)` after synthesis. The product
/// adapter persists the body as an ordinary workspace document marked
/// `origin=dag_stage` and enqueues the standard ingestion pipeline, so the
/// staged document re-enters the Jev Wiki retrieval surface. Document writes
/// deliberately stay off the read-only tool catalog.
#[async_trait]
pub trait StageDocumentPort: Send + Sync {
    /// Returns the created document id on success; the error string is
    /// surfaced to the model as the tool error.
    async fn stage(
        &self,
        auth: &AuthContext,
        workspace_id: Uuid,
        title: &str,
        markdown: &str,
    ) -> Result<String, String>;
}
