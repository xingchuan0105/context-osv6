use crate::PgvectorDataPlane;
use avrag_retrieval_data_plane::{DocumentFacetBatch, FacetReuseRow};
use contracts::auth_runtime::UserId;

impl PgvectorDataPlane {
    /// Replace a document's facet rows in one tenant-scoped transaction:
    /// purge prior `chunk_facet` rows, insert the new judgment rows, then
    /// rebuild `doc_facet` as MAX(p) per (axis, label) over the chunk rows.
    pub(crate) async fn replace_document_facets_impl(
        &self,
        batch: DocumentFacetBatch,
    ) -> anyhow::Result<()> {
        let owner = batch.owner_user_id.into_uuid();
        let mut tx = self.tenant_tx(owner).await?;

        sqlx::query("DELETE FROM chunk_facet WHERE owner_user_id = $1 AND doc_id = $2")
            .bind(owner)
            .bind(batch.document_id)
            .execute(&mut *tx)
            .await?;

        for chunk in &batch.chunks {
            for judgment in &chunk.judgments {
                sqlx::query(
                    r#"
                    INSERT INTO chunk_facet (
                        chunk_id, owner_user_id, workspace_id, doc_id, parse_run_id,
                        axis, label, p, body_offset, body_len, text_sha256
                    ) VALUES (
                        $1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11
                    )
                    "#,
                )
                .bind(chunk.chunk_id)
                .bind(owner)
                .bind(batch.workspace_id)
                .bind(batch.document_id)
                .bind(batch.parse_run_id)
                .bind(&judgment.axis)
                .bind(&judgment.label)
                .bind(judgment.p)
                .bind(chunk.body_offset)
                .bind(chunk.body_len)
                .bind(&chunk.text_sha256)
                .execute(&mut *tx)
                .await?;
            }
        }

        sqlx::query("DELETE FROM doc_facet WHERE owner_user_id = $1 AND doc_id = $2")
            .bind(owner)
            .bind(batch.document_id)
            .execute(&mut *tx)
            .await?;

        sqlx::query(
            r#"
            INSERT INTO doc_facet (doc_id, owner_user_id, workspace_id, axis, label, p)
            SELECT doc_id, owner_user_id, $3, axis, label, MAX(p)
            FROM chunk_facet
            WHERE owner_user_id = $1 AND doc_id = $2
            GROUP BY doc_id, owner_user_id, axis, label
            "#,
        )
        .bind(owner)
        .bind(batch.document_id)
        .bind(batch.workspace_id)
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;
        Ok(())
    }

    /// Facet rows from prior ingest runs, keyed by (body_offset, body_len,
    /// text_sha256) — a re-ingested chunk whose text did not move reuses its
    /// judgments instead of paying another Jev call.
    pub(crate) async fn facet_reuse_candidates_impl(
        &self,
        owner_user_id: UserId,
        document_id: uuid::Uuid,
    ) -> anyhow::Result<Vec<FacetReuseRow>> {
        let owner = owner_user_id.into_uuid();
        let mut tx = self.tenant_tx(owner).await?;
        let rows = sqlx::query_as::<_, (i64, i64, String, String, String, f32)>(
            r#"
            SELECT DISTINCT body_offset, body_len, text_sha256, axis, label, p
            FROM chunk_facet
            WHERE owner_user_id = $1 AND doc_id = $2
              AND body_offset IS NOT NULL
              AND body_len IS NOT NULL
              AND text_sha256 IS NOT NULL
            "#,
        )
        .bind(owner)
        .bind(document_id)
        .fetch_all(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(rows
            .into_iter()
            .map(
                |(body_offset, body_len, text_sha256, axis, label, p)| FacetReuseRow {
                    body_offset,
                    body_len,
                    text_sha256,
                    axis,
                    label,
                    p,
                },
            )
            .collect())
    }
}
