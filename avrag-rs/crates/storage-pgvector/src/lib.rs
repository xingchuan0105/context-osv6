//! Postgres retrieval data plane over `rag_*` tables (migrations/0060+).
//!
//! Write path is lexical-only (text chunks; ADR-0012) — dense/graph/multimodal
//! read paths remain until the W3 runtime replacement. Public contracts match
//! `avrag-retrieval-data-plane` so worker / RagRuntime stay backend-agnostic.

mod config;
mod export;
mod facet;
mod graph;
mod index;
mod search;

use async_trait::async_trait;
use avrag_retrieval_data_plane::{
    Bm25SearchOutput, Bm25SearchRequest, DocumentExportMeta, DocumentFacetBatch,
    DocumentIndexBatch, DocumentIndexExport, ExportDocumentRequest, FacetReuseRow,
    GraphSearchOutput, GraphSearchRequest, IndexWriteReport, MultimodalSearchRequest,
    RetrievalDataPlane, RetrievalExportPort, RetrievalReadPort, ScoredChunk,
    TextDenseSearchRequest,
};
use contracts::auth_runtime::AuthContext;
use sqlx::PgPool;
use uuid::Uuid;

pub use config::PgvectorConfig;

/// Storage **channel_proxy** for graph-derived rows (same as storage-milvus).
/// Not evidence relevance — lexical graph-augment uses terms + TOP1 score-gap instead.
pub(crate) const GRAPH_CHUNK_SCORE: f32 = 0.85;

#[derive(Clone)]
pub struct PgvectorDataPlane {
    pool: PgPool,
    config: PgvectorConfig,
}

impl PgvectorDataPlane {
    pub fn new(pool: PgPool, config: PgvectorConfig) -> Self {
        Self { pool, config }
    }

    pub fn pool(&self) -> &PgPool {
        &self.pool
    }

    pub fn config(&self) -> &PgvectorConfig {
        &self.config
    }

    /// Forced-RLS tenant context for every rag_* statement. Migrations
    /// 0082/0083 put the rag_* tables behind `tenant_isolation_*` policies
    /// keyed on `app.current_user`: without the GUC a read returns an empty
    /// set and a write violates the policy. The data plane is per-owner by
    /// construction (every statement already filters owner_user_id), so scope
    /// each statement's transaction to the row owner. `set_config(..., true)`
    /// is transaction-local — the pooled connection comes back clean.
    pub(crate) async fn tenant_tx(
        &self,
        owner: Uuid,
    ) -> anyhow::Result<sqlx::Transaction<'static, sqlx::Postgres>> {
        let mut tx = self.pool.begin().await?;
        sqlx::query("SELECT set_config('app.current_user', $1, true)")
            .bind(owner.to_string())
            .execute(&mut *tx)
            .await?;
        Ok(tx)
    }
}

#[async_trait]
impl RetrievalReadPort for PgvectorDataPlane {
    async fn search_text_dense(
        &self,
        request: TextDenseSearchRequest,
    ) -> anyhow::Result<Vec<ScoredChunk>> {
        self.search_text_dense_impl(request).await
    }

    async fn search_bm25(&self, request: Bm25SearchRequest) -> anyhow::Result<Bm25SearchOutput> {
        self.search_bm25_impl(request).await
    }

    async fn search_multimodal(
        &self,
        request: MultimodalSearchRequest,
    ) -> anyhow::Result<Vec<ScoredChunk>> {
        self.search_multimodal_impl(request).await
    }

    async fn search_graph(&self, request: GraphSearchRequest) -> anyhow::Result<GraphSearchOutput> {
        self.search_graph_impl(request).await
    }

    async fn count_text_chunks(
        &self,
        auth: &AuthContext,
        doc_ids: &[Uuid],
    ) -> anyhow::Result<usize> {
        self.count_text_chunks_impl(auth, doc_ids).await
    }

    async fn list_text_chunks(
        &self,
        auth: &AuthContext,
        doc_ids: &[Uuid],
    ) -> anyhow::Result<Vec<ScoredChunk>> {
        self.list_text_chunks_impl(auth, doc_ids).await
    }
}

#[async_trait]
impl RetrievalDataPlane for PgvectorDataPlane {
    async fn ensure_schema(&self) -> anyhow::Result<()> {
        // DDL lives in sqlx migrations (0060_rag_pgvector). Verify extension + tables.
        let ext: Option<(String,)> =
            sqlx::query_as("SELECT extname FROM pg_extension WHERE extname = 'vector'")
                .fetch_optional(&self.pool)
                .await?;
        if ext.is_none() {
            anyhow::bail!(
                "pgvector extension not installed; run migrations (CREATE EXTENSION vector) as a superuser"
            );
        }
        for table in [
            "rag_text_chunks",
            "rag_multimodal_chunks",
            "rag_kg_entities",
            "rag_kg_relations",
            "rag_graph_passages",
            "facet_labels",
            "chunk_facet",
            "doc_facet",
        ] {
            let exists: (bool,) = sqlx::query_as(
                "SELECT EXISTS (
                    SELECT 1 FROM information_schema.tables
                    WHERE table_schema = 'public' AND table_name = $1
                )",
            )
            .bind(table)
            .fetch_one(&self.pool)
            .await?;
            if !exists.0 {
                anyhow::bail!("missing table {table}; run AVRAG_RUN_MIGRATIONS / migrate");
            }
        }
        if let Some(ef) = self.config.hnsw_ef_search {
            // Best-effort session tune for ANN recall.
            let _ = sqlx::query(&format!("SET hnsw.ef_search = {ef}"))
                .execute(&self.pool)
                .await;
        }
        Ok(())
    }

    async fn replace_document_index(
        &self,
        batch: DocumentIndexBatch,
    ) -> anyhow::Result<IndexWriteReport> {
        self.replace_document_index_impl(batch).await
    }

    async fn delete_document_index(
        &self,
        auth: &AuthContext,
        document_id: Uuid,
    ) -> anyhow::Result<()> {
        self.delete_document_index_impl(auth, document_id).await
    }

    async fn replace_document_facets(
        &self,
        batch: DocumentFacetBatch,
    ) -> anyhow::Result<()> {
        self.replace_document_facets_impl(batch).await
    }

    async fn facet_reuse_candidates(
        &self,
        owner_user_id: contracts::auth_runtime::UserId,
        document_id: Uuid,
    ) -> anyhow::Result<Vec<FacetReuseRow>> {
        self.facet_reuse_candidates_impl(owner_user_id, document_id)
            .await
    }
}

#[async_trait]
impl RetrievalExportPort for PgvectorDataPlane {
    async fn export_document_index(
        &self,
        request: ExportDocumentRequest,
    ) -> anyhow::Result<DocumentIndexExport> {
        self.export_document_index_impl(request).await
    }

    async fn export_document_meta(
        &self,
        _auth: &AuthContext,
        _document_id: Uuid,
    ) -> anyhow::Result<DocumentExportMeta> {
        // Summary/TOC live on product document tables (not rag_*). Stub for PR11;
        // packager can fill from workspace/document services later.
        Ok(DocumentExportMeta::default())
    }

    async fn list_indexed_document_ids(
        &self,
        auth: &AuthContext,
        workspace_id: Option<Uuid>,
    ) -> anyhow::Result<Vec<Uuid>> {
        self.list_indexed_document_ids_impl(auth, workspace_id)
            .await
    }
}

pub(crate) fn owner_uuid(auth: &AuthContext) -> Uuid {
    *auth.user_id().uuid()
}
