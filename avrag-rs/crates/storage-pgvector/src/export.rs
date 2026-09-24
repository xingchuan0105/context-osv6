//! Export index records for publish (text chunks only — ADR-0012 paradigm:
//! cloud re-indexes through the ingestion pipeline; no vectors are shipped).

use crate::{owner_uuid, PgvectorDataPlane};
use avrag_retrieval_data_plane::{
    DocumentExportManifest, DocumentIndexBatch, DocumentIndexExport, ExportDocumentRequest,
    TextChunkIndexRecord, EXPORT_SCHEMA_VERSION,
};
use contracts::auth_runtime::{AuthContext, UserId};
use serde_json::Value;
use uuid::Uuid;

impl PgvectorDataPlane {
    pub(crate) async fn export_document_index_impl(
        &self,
        request: ExportDocumentRequest,
    ) -> anyhow::Result<DocumentIndexExport> {
        let owner = owner_uuid(&request.auth);
        let doc_id = request.document_id;
        let workspace_id = request.workspace_id;

        let text_chunks = self.load_text_chunk_records(owner, doc_id, workspace_id).await?;

        let (parse_run_id, doc_version, resolved_workspace) =
            resolve_batch_identity(&text_chunks, workspace_id);

        let batch = DocumentIndexBatch {
            owner_user_id: UserId::from(owner),
            workspace_id: resolved_workspace,
            document_id: doc_id,
            parse_run_id,
            doc_version,
            text_chunks: text_chunks.into_iter().map(|r| r.record).collect(),
        };

        let manifest = DocumentExportManifest {
            schema_version: EXPORT_SCHEMA_VERSION.to_string(),
            owner_user_id: batch.owner_user_id,
            workspace_id: batch.workspace_id,
            document_id: batch.document_id,
            parse_run_id: batch.parse_run_id,
            doc_version: batch.doc_version,
            text_chunk_count: batch.text_chunks.len(),
        };

        Ok(DocumentIndexExport { manifest, batch })
    }

    pub(crate) async fn list_indexed_document_ids_impl(
        &self,
        auth: &AuthContext,
        workspace_id: Option<Uuid>,
    ) -> anyhow::Result<Vec<Uuid>> {
        let owner = owner_uuid(auth);
        // Union doc_ids across all rag_* tables so legacy graph/multimodal-only
        // docs still appear until the vector tables are retired.
        let rows = if let Some(ws) = workspace_id {
            sqlx::query_as::<_, (Uuid,)>(
                r#"
                SELECT DISTINCT doc_id FROM (
                    SELECT doc_id FROM rag_text_chunks
                      WHERE owner_user_id = $1 AND workspace_id = $2
                    UNION
                    SELECT doc_id FROM rag_multimodal_chunks
                      WHERE owner_user_id = $1 AND workspace_id = $2
                    UNION
                    SELECT doc_id FROM rag_kg_entities
                      WHERE owner_user_id = $1 AND workspace_id = $2
                    UNION
                    SELECT doc_id FROM rag_kg_relations
                      WHERE owner_user_id = $1 AND workspace_id = $2
                    UNION
                    SELECT doc_id FROM rag_graph_passages
                      WHERE owner_user_id = $1 AND workspace_id = $2
                ) AS docs
                ORDER BY doc_id
                "#,
            )
            .bind(owner)
            .bind(ws)
            .fetch_all(&mut *self.tenant_tx(owner).await?)
            .await?
        } else {
            sqlx::query_as::<_, (Uuid,)>(
                r#"
                SELECT DISTINCT doc_id FROM (
                    SELECT doc_id FROM rag_text_chunks WHERE owner_user_id = $1
                    UNION
                    SELECT doc_id FROM rag_multimodal_chunks WHERE owner_user_id = $1
                    UNION
                    SELECT doc_id FROM rag_kg_entities WHERE owner_user_id = $1
                    UNION
                    SELECT doc_id FROM rag_kg_relations WHERE owner_user_id = $1
                    UNION
                    SELECT doc_id FROM rag_graph_passages WHERE owner_user_id = $1
                ) AS docs
                ORDER BY doc_id
                "#,
            )
            .bind(owner)
            .fetch_all(&mut *self.tenant_tx(owner).await?)
            .await?
        };
        Ok(rows.into_iter().map(|(id,)| id).collect())
    }

    async fn load_text_chunk_records(
        &self,
        owner: Uuid,
        doc_id: Uuid,
        workspace_id: Option<Uuid>,
    ) -> anyhow::Result<Vec<RowWithMeta<TextChunkIndexRecord>>> {
        let rows = if let Some(ws) = workspace_id {
            sqlx::query_as::<_, TextExportRow>(
                r#"
                SELECT chunk_id, text, page, chunk_type, parser_backend,
                       source_locator, parse_run_id, doc_version, workspace_id,
                       body_offset, body_len
                FROM rag_text_chunks
                WHERE owner_user_id = $1 AND doc_id = $2 AND workspace_id = $3
                ORDER BY chunk_id
                "#,
            )
            .bind(owner)
            .bind(doc_id)
            .bind(ws)
            .fetch_all(&mut *self.tenant_tx(owner).await?)
            .await?
        } else {
            sqlx::query_as::<_, TextExportRow>(
                r#"
                SELECT chunk_id, text, page, chunk_type, parser_backend,
                       source_locator, parse_run_id, doc_version, workspace_id,
                       body_offset, body_len
                FROM rag_text_chunks
                WHERE owner_user_id = $1 AND doc_id = $2
                ORDER BY chunk_id
                "#,
            )
            .bind(owner)
            .bind(doc_id)
            .fetch_all(&mut *self.tenant_tx(owner).await?)
            .await?
        };
        Ok(rows
            .into_iter()
            .map(|r| RowWithMeta {
                parse_run_id: r.parse_run_id,
                doc_version: r.doc_version,
                workspace_id: r.workspace_id,
                record: TextChunkIndexRecord {
                    chunk_id: r.chunk_id,
                    content: r.text,
                    page: r.page,
                    chunk_type: r.chunk_type,
                    parser_backend: r.parser_backend,
                    source_locator: r.source_locator,
                    body_offset: r.body_offset,
                    body_len: r.body_len,
                },
            })
            .collect())
    }
}

struct RowWithMeta<T> {
    parse_run_id: Uuid,
    doc_version: i32,
    workspace_id: Option<Uuid>,
    record: T,
}

fn resolve_batch_identity<A>(
    text: &[RowWithMeta<A>],
    request_workspace: Option<Uuid>,
) -> (Uuid, u32, Option<Uuid>) {
    let meta = text
        .first()
        .map(|r| (r.parse_run_id, r.doc_version, r.workspace_id));

    match meta {
        Some((parse_run_id, doc_version, workspace_id)) => (
            parse_run_id,
            doc_version.max(0) as u32,
            workspace_id.or(request_workspace),
        ),
        None => (Uuid::nil(), 0, request_workspace),
    }
}

#[derive(sqlx::FromRow)]
struct TextExportRow {
    chunk_id: Uuid,
    text: String,
    page: Option<i64>,
    chunk_type: String,
    parser_backend: Option<String>,
    source_locator: Option<Value>,
    parse_run_id: Uuid,
    doc_version: i32,
    workspace_id: Option<Uuid>,
    body_offset: Option<i64>,
    body_len: Option<i64>,
}
