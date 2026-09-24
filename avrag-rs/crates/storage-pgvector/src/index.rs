use crate::PgvectorDataPlane;
use avrag_retrieval_data_plane::{DocumentIndexBatch, IndexWriteReport};
use contracts::auth_runtime::AuthContext;
use uuid::Uuid;

impl PgvectorDataPlane {
    pub(crate) async fn replace_document_index_impl(
        &self,
        batch: DocumentIndexBatch,
    ) -> anyhow::Result<IndexWriteReport> {
        let owner = batch.owner_user_id.into_uuid();
        let doc_id = batch.document_id;
        let workspace_id = batch.workspace_id;
        let parse_run_id = batch.parse_run_id;
        let doc_version = batch.doc_version as i32;

        let text_count = batch.text_chunks.len();

        // Phase 0 purges and Phase 1 inserts owner-scoped rows; the forced-RLS
        // policies (0083) accept both only with app.current_user set to the owner.
        let mut tx = self.tenant_tx(owner).await?;
        for table in [
            "rag_text_chunks",
            "rag_multimodal_chunks",
            "rag_kg_entities",
            "rag_kg_relations",
            "rag_graph_passages",
        ] {
            let sql = format!("DELETE FROM {table} WHERE owner_user_id = $1 AND doc_id = $2");
            sqlx::query(&sql)
                .bind(owner)
                .bind(doc_id)
                .execute(&mut *tx)
                .await?;
        }

        // Phase 1: insert. Lexical only — `text_dense` stays NULL (column is
        // vestigial and dropped in the vector-retirement migration wave).
        for chunk in &batch.text_chunks {
            sqlx::query(
                r#"
                INSERT INTO rag_text_chunks (
                    id, owner_user_id, workspace_id, doc_id, chunk_id, parse_run_id,
                    doc_version, page, text, chunk_type, parser_backend, source_locator,
                    body_offset, body_len
                ) VALUES (
                    $1, $2, $3, $4, $5, $6,
                    $7, $8, $9, $10, $11, $12, $13, $14
                )
                "#,
            )
            .bind(chunk.chunk_id.to_string())
            .bind(owner)
            .bind(workspace_id)
            .bind(doc_id)
            .bind(chunk.chunk_id)
            .bind(parse_run_id)
            .bind(doc_version)
            .bind(chunk.page)
            .bind(&chunk.content)
            .bind(&chunk.chunk_type)
            .bind(&chunk.parser_backend)
            .bind(&chunk.source_locator)
            .bind(chunk.body_offset)
            .bind(chunk.body_len)
            .execute(&mut *tx)
            .await?;
        }

        tx.commit().await?;

        Ok(IndexWriteReport {
            text_chunk_count: text_count,
        })
    }

    pub(crate) async fn delete_document_index_impl(
        &self,
        auth: &AuthContext,
        document_id: Uuid,
    ) -> anyhow::Result<()> {
        let owner = *auth.user_id().uuid();
        let mut tx = self.tenant_tx(owner).await?;
        for table in [
            "rag_text_chunks",
            "rag_multimodal_chunks",
            "rag_kg_entities",
            "rag_kg_relations",
            "rag_graph_passages",
            // chunk_facet also cascades via the rag_text_chunks FK; doc_facet
            // has no FK and needs the explicit purge.
            "chunk_facet",
            "doc_facet",
        ] {
            let sql = format!("DELETE FROM {table} WHERE owner_user_id = $1 AND doc_id = $2");
            sqlx::query(&sql)
                .bind(owner)
                .bind(document_id)
                .execute(&mut *tx)
                .await?;
        }
        tx.commit().await?;
        Ok(())
    }
}
