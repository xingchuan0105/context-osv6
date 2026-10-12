pub mod adaptive_k;
pub mod bridge;
pub mod evidence;
pub mod visibility;
mod config;
pub mod markers;
mod planner;
mod retrieval;
pub mod scoped_rag_dispatch;
pub mod tools;

use std::sync::Arc;

pub use self::config::RagConfig;
pub use avrag_retrieval_data_plane::{RetrievalDataPlane, RetrievalReadPort, WeightedChunkList};

/// RAG runtime — retrieval, synthesis, and response-building helpers.
///
/// `avrag-app` owns the chat orchestration pipeline. This crate stays focused on
/// stage-level retrieval operations and tool dispatch for RAG.
#[derive(Clone)]
pub struct RagRuntime {
    /// Crate-visible for tools without widening product surface.
    pub(crate) config: RagConfig,
    pub(crate) data_plane: Arc<dyn RetrievalReadPort>,
}

impl RagRuntime {
    pub fn with_data_plane(config: RagConfig, data_plane: Arc<dyn RetrievalReadPort>) -> Self {
        Self { config, data_plane }
    }

    /// WIP stub — reserved for per-request metering identity (type-erased to avoid
    /// coupling rag-core to concrete auth/llm tenant types).
    pub fn with_tenant<T>(self, _tenant: T) -> Self {
        self
    }

    /// Access the content store if configured.
    pub fn content_store(&self) -> Option<Arc<dyn crate::ports::ContentStore>> {
        self.config.content_store.clone()
    }

    /// Access chat persistence if configured on the runtime.
    pub fn chat_persistence(&self) -> Option<Arc<dyn avrag_rag_core_ports::ChatPersistencePort>> {
        self.config.chat_persistence.clone()
    }

    /// Jev System One port for route/judge ops (ADR-0012); `None` when the
    /// runtime was built without a Jev client.
    pub fn jev(&self) -> Option<Arc<dyn avrag_rag_core_ports::JevPort>> {
        self.config.jev.clone()
    }

    /// Write-side port for `stage_document` (ADR-0012 §4); `None` when the
    /// runtime runs without workspace persistence.
    pub fn stage_document(&self) -> Option<Arc<dyn avrag_rag_core_ports::StageDocumentPort>> {
        self.config.stage_document.clone()
    }

    /// Count indexed text (body) chunks for a doc scope, for dynamic rough-recall sizing.
    pub async fn count_text_chunks(
        &self,
        auth: &contracts::auth_runtime::AuthContext,
        doc_ids: &[uuid::Uuid],
    ) -> anyhow::Result<usize> {
        self.data_plane.count_text_chunks(auth, doc_ids).await
    }

    /// List all text (body) chunks for a doc scope with full content, for the
    /// Host tool for sandbox `client.doc_scan` (code-side scan/count/filter).
    pub async fn list_text_chunks(
        &self,
        auth: &contracts::auth_runtime::AuthContext,
        doc_ids: &[uuid::Uuid],
    ) -> anyhow::Result<Vec<avrag_retrieval_data_plane::ScoredChunk>> {
        self.data_plane.list_text_chunks(auth, doc_ids).await
    }

    /// Safety-axis `chunk_facet` rows at p ≥ theta for an explicit chunk-id
    /// set — evidence intake suppresses payload-verdict chunks. Returns an
    /// empty vec when the data plane does not implement the probe.
    pub async fn chunk_safety_probs(
        &self,
        auth: &contracts::auth_runtime::AuthContext,
        chunk_ids: &[uuid::Uuid],
        theta: f64,
    ) -> anyhow::Result<Vec<avrag_retrieval_data_plane::FacetChunkRow>> {
        self.data_plane
            .chunk_safety_probs(auth, chunk_ids, theta)
            .await
    }
}

const TOTAL_CANDIDATE_BUDGET: usize = 100;
const FINAL_RERANK_BUDGET: usize = TOTAL_CANDIDATE_BUDGET;
