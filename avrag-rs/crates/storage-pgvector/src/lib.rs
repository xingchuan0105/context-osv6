//! Postgres retrieval data plane over `rag_*` tables (migrations/0060+).
//!
//! Lexical-only (ADR-0012): text chunks + Jev facets. Public contracts match
//! `avrag-retrieval-data-plane` so worker / RagRuntime stay backend-agnostic.

mod export;
mod facet;
mod index;
mod search;

use async_trait::async_trait;
use avrag_retrieval_data_plane::{
    Bm25SearchOutput, Bm25SearchRequest, BodyWindow, ChunkNeighbor, DocumentExportMeta,
    DocumentFacetBatch, DocumentIndexBatch, DocumentIndexExport, ExportDocumentRequest,
    FacetChunkRow, FacetLabelCount, FacetPosting, FacetReuseRow, IndexWriteReport,
    RetrievalDataPlane, RetrievalExportPort, RetrievalReadPort, ScoredChunk,
};
use contracts::auth_runtime::AuthContext;
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Clone)]
pub struct PgvectorDataPlane {
    pool: PgPool,
}

impl PgvectorDataPlane {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub fn pool(&self) -> &PgPool {
        &self.pool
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
    async fn search_bm25(&self, request: Bm25SearchRequest) -> anyhow::Result<Bm25SearchOutput> {
        self.search_bm25_impl(request).await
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

    async fn facet_postings(
        &self,
        auth: &AuthContext,
        axis: &str,
        label: &str,
        theta: f64,
        doc_ids: &[Uuid],
        limit: usize,
    ) -> anyhow::Result<Vec<FacetPosting>> {
        self.facet_postings_impl(auth, axis, label, theta, doc_ids, limit)
            .await
    }

    async fn facet_chunk_rows(
        &self,
        auth: &AuthContext,
        labels: &[(String, String)],
        theta: f64,
        doc_ids: &[Uuid],
    ) -> anyhow::Result<Vec<FacetChunkRow>> {
        self.facet_chunk_rows_impl(auth, labels, theta, doc_ids).await
    }

    async fn chunk_safety_probs(
        &self,
        auth: &AuthContext,
        chunk_ids: &[Uuid],
        theta: f64,
    ) -> anyhow::Result<Vec<FacetChunkRow>> {
        self.chunk_safety_probs_impl(auth, chunk_ids, theta).await
    }

    async fn facet_label_counts(
        &self,
        auth: &AuthContext,
        theta: f64,
        doc_ids: &[Uuid],
    ) -> anyhow::Result<Vec<FacetLabelCount>> {
        self.facet_label_counts_impl(auth, theta, doc_ids).await
    }

    async fn body_window(
        &self,
        auth: &AuthContext,
        doc_id: Uuid,
        offset: i64,
        len: i64,
    ) -> anyhow::Result<BodyWindow> {
        self.body_window_impl(auth, doc_id, offset, len).await
    }

    async fn next_chunk(
        &self,
        auth: &AuthContext,
        chunk_id: Uuid,
    ) -> anyhow::Result<Option<ChunkNeighbor>> {
        self.next_chunk_impl(auth, chunk_id).await
    }
}

#[async_trait]
impl RetrievalDataPlane for PgvectorDataPlane {
    async fn ensure_schema(&self) -> anyhow::Result<()> {
        // DDL lives in sqlx migrations. Verify the live retrieval tables.
        for table in [
            "rag_text_chunks",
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
