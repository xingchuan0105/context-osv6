use crate::{PgvectorDataPlane, owner_uuid};
use avrag_retrieval_data_plane::{
    BodyWindow, BodyWindowChunk, ChunkNeighbor, DocumentFacetBatch, FacetChunkRow,
    FacetLabelCount, FacetPosting, FacetReuseRow,
};
use contracts::auth_runtime::{AuthContext, UserId};
use serde_json::Value;
use uuid::Uuid;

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

    // ── Read side (route/facet ops, spec §3) ──────────────────────────────

    /// Posting list: chunks with (axis, label) p ≥ theta in scope, p-desc.
    /// `head` is the chunk-text prefix for candidate display.
    pub(crate) async fn facet_postings_impl(
        &self,
        auth: &AuthContext,
        axis: &str,
        label: &str,
        theta: f64,
        doc_ids: &[Uuid],
        limit: usize,
    ) -> anyhow::Result<Vec<FacetPosting>> {
        if doc_ids.is_empty() {
            return Ok(Vec::new());
        }
        let owner = owner_uuid(auth);
        let rows = sqlx::query_as::<
            _,
            (Uuid, Uuid, f32, Option<i64>, Option<i64>, Option<String>),
        >(
            r#"
            SELECT f.chunk_id, f.doc_id, f.p, f.body_offset, f.body_len,
                   LEFT(c.text, 160) AS head
            FROM chunk_facet f
            JOIN rag_text_chunks c ON c.chunk_id = f.chunk_id
            JOIN documents d ON d.id = f.doc_id AND d.status = 'completed'
            WHERE f.owner_user_id = $1
              AND f.doc_id = ANY($2)
              AND f.axis = $3
              AND f.label = $4
              AND f.p >= $5
            ORDER BY f.p DESC
            LIMIT $6
            "#,
        )
        .bind(owner)
        .bind(doc_ids)
        .bind(axis)
        .bind(label)
        .bind(theta as f32)
        .bind(limit as i64)
        .fetch_all(&mut *self.tenant_tx(owner).await?)
        .await?;
        Ok(rows
            .into_iter()
            .map(
                |(chunk_id, doc_id, p, body_offset, body_len, head)| FacetPosting {
                    chunk_id,
                    doc_id,
                    p,
                    body_offset,
                    body_len,
                    head,
                },
            )
            .collect())
    }

    /// Route substrate: chunk_facet rows for the fired (axis, label) set —
    /// `labels` as parallel (axis, label) arrays unnested as join pairs.
    pub(crate) async fn facet_chunk_rows_impl(
        &self,
        auth: &AuthContext,
        labels: &[(String, String)],
        theta: f64,
        doc_ids: &[Uuid],
    ) -> anyhow::Result<Vec<FacetChunkRow>> {
        if doc_ids.is_empty() || labels.is_empty() {
            return Ok(Vec::new());
        }
        let owner = owner_uuid(auth);
        let axes: Vec<&str> = labels.iter().map(|(a, _)| a.as_str()).collect();
        let labs: Vec<&str> = labels.iter().map(|(_, l)| l.as_str()).collect();
        let rows = sqlx::query_as::<
            _,
            (
                Uuid,
                Uuid,
                String,
                String,
                f32,
                Option<i64>,
                Option<i64>,
                Option<String>,
            ),
        >(
            r#"
            SELECT f.chunk_id, f.doc_id, f.axis, f.label, f.p,
                   f.body_offset, f.body_len, LEFT(c.text, 160) AS head
            FROM chunk_facet f
            JOIN rag_text_chunks c ON c.chunk_id = f.chunk_id
            JOIN documents d ON d.id = f.doc_id AND d.status = 'completed'
            JOIN UNNEST($4::text[], $5::text[]) AS u(ax, lab)
              ON f.axis = u.ax AND f.label = u.lab
            WHERE f.owner_user_id = $1
              AND f.doc_id = ANY($2)
              AND f.p >= $3
            "#,
        )
        .bind(owner)
        .bind(doc_ids)
        .bind(theta as f32)
        .bind(&axes)
        .bind(&labs)
        .fetch_all(&mut *self.tenant_tx(owner).await?)
        .await?;
        Ok(rows
            .into_iter()
            .map(
                |(chunk_id, doc_id, axis, label, p, body_offset, body_len, head)| {
                    FacetChunkRow {
                        chunk_id,
                        doc_id,
                        axis,
                        label,
                        p,
                        body_offset,
                        body_len,
                        head,
                    }
                },
            )
            .collect())
    }

    /// Safety probe: safety-axis rows at p ≥ theta for an explicit chunk-id
    /// set — evidence intake holds the ids; no document scope needed.
    pub(crate) async fn chunk_safety_probs_impl(
        &self,
        auth: &AuthContext,
        chunk_ids: &[Uuid],
        theta: f64,
    ) -> anyhow::Result<Vec<FacetChunkRow>> {
        if chunk_ids.is_empty() {
            return Ok(Vec::new());
        }
        let owner = owner_uuid(auth);
        let rows = sqlx::query_as::<
            _,
            (
                Uuid,
                Uuid,
                String,
                String,
                f32,
                Option<i64>,
                Option<i64>,
            ),
        >(
            r#"
            SELECT f.chunk_id, f.doc_id, f.axis, f.label, f.p,
                   f.body_offset, f.body_len
            FROM chunk_facet f
            WHERE f.owner_user_id = $1
              AND f.chunk_id = ANY($2)
              AND f.axis = 'safety'
              AND f.p >= $3
            "#,
        )
        .bind(owner)
        .bind(chunk_ids)
        .bind(theta as f32)
        .fetch_all(&mut *self.tenant_tx(owner).await?)
        .await?;
        Ok(rows
            .into_iter()
            .map(
                |(chunk_id, doc_id, axis, label, p, body_offset, body_len)| FacetChunkRow {
                    chunk_id,
                    doc_id,
                    axis,
                    label,
                    p,
                    body_offset,
                    body_len,
                    head: None,
                },
            )
            .collect())
    }

    /// Per-label document frequency at theta — idf denominators for route
    /// scoring. Numerator comes from `count_text_chunks` over the same scope.
    pub(crate) async fn facet_label_counts_impl(
        &self,
        auth: &AuthContext,
        theta: f64,
        doc_ids: &[Uuid],
    ) -> anyhow::Result<Vec<FacetLabelCount>> {
        if doc_ids.is_empty() {
            return Ok(Vec::new());
        }
        let owner = owner_uuid(auth);
        let rows = sqlx::query_as::<_, (String, String, i64)>(
            r#"
            SELECT f.axis, f.label, COUNT(*)::bigint AS n
            FROM chunk_facet f
            JOIN documents d ON d.id = f.doc_id AND d.status = 'completed'
            WHERE f.owner_user_id = $1
              AND f.doc_id = ANY($2)
              AND f.p >= $3
            GROUP BY f.axis, f.label
            "#,
        )
        .bind(owner)
        .bind(doc_ids)
        .bind(theta as f32)
        .fetch_all(&mut *self.tenant_tx(owner).await?)
        .await?;
        Ok(rows
            .into_iter()
            .map(|(axis, label, n)| FacetLabelCount { axis, label, n })
            .collect())
    }

    /// The chunk immediately following `chunk_id` in body order (E2E-149
    /// q003): a section heading ends one chunk and its list starts in the
    /// next, so grep/route hits carry the continuation coordinates.
    pub(crate) async fn next_chunk_impl(
        &self,
        auth: &AuthContext,
        chunk_id: Uuid,
    ) -> anyhow::Result<Option<ChunkNeighbor>> {
        let owner = owner_uuid(auth);
        let mut tx = self.tenant_tx(owner).await?;
        let row: Option<(i64,)> = sqlx::query_as(
            r#"
            SELECT body_offset
            FROM rag_text_chunks
            WHERE owner_user_id = $1 AND chunk_id = $2
              AND body_offset IS NOT NULL
            "#,
        )
        .bind(owner)
        .bind(chunk_id)
        .fetch_optional(&mut *tx)
        .await?;
        let Some((offset,)) = row else {
            return Ok(None);
        };
        let next: Option<(Uuid, Uuid, i64, i64, String)> = sqlx::query_as(
            r#"
            SELECT c.chunk_id, c.doc_id, c.body_offset, c.body_len, LEFT(c.text, 160)
            FROM rag_text_chunks c
            JOIN documents d ON d.id = c.doc_id AND d.status = 'completed'
            WHERE c.owner_user_id = $1 AND c.doc_id = (
                    SELECT doc_id FROM rag_text_chunks
                    WHERE owner_user_id = $1 AND chunk_id = $2
                )
              AND c.body_offset > $3
            ORDER BY c.body_offset
            LIMIT 1
            "#,
        )
        .bind(owner)
        .bind(chunk_id)
        .bind(offset)
        .fetch_optional(&mut *tx)
        .await?;
        Ok(next.map(|(cid, doc_id, body_offset, body_len, head)| ChunkNeighbor {
            chunk_id: cid,
            doc_id,
            body_offset,
            body_len,
            head,
        }))
    }

    /// Canonical-body window for `doc_read`: chunks covering
    /// `[offset, offset+len)` ordered by `body_offset`, plus total body length
    /// (max `body_offset + body_len`, i.e. the joined body's char count).
    pub(crate) async fn body_window_impl(
        &self,
        auth: &AuthContext,
        doc_id: Uuid,
        offset: i64,
        len: i64,
    ) -> anyhow::Result<BodyWindow> {
        let owner = owner_uuid(auth);
        let mut tx = self.tenant_tx(owner).await?;
        let (total,): (i64,) = sqlx::query_as(
            r#"
            SELECT COALESCE(MAX(c.body_offset + c.body_len), 0)::bigint
            FROM rag_text_chunks c
            JOIN documents d ON d.id = c.doc_id AND d.status = 'completed'
            WHERE c.owner_user_id = $1 AND c.doc_id = $2 AND c.body_offset IS NOT NULL
            "#,
        )
        .bind(owner)
        .bind(doc_id)
        .fetch_one(&mut *tx)
        .await?;
        let rows = sqlx::query_as::<_, (Uuid, i64, i64, String, Option<Value>)>(
            r#"
            SELECT c.chunk_id, c.body_offset, c.body_len, c.text, c.source_locator
            FROM rag_text_chunks c
            JOIN documents d ON d.id = c.doc_id AND d.status = 'completed'
            WHERE c.owner_user_id = $1
              AND c.doc_id = $2
              AND c.body_offset IS NOT NULL
              AND c.body_len IS NOT NULL
              AND c.body_offset < $4
              AND c.body_offset + c.body_len > $3
            ORDER BY c.body_offset
            "#,
        )
        .bind(owner)
        .bind(doc_id)
        .bind(offset)
        .bind(offset + len)
        .fetch_all(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(BodyWindow {
            total_chars: total,
            chunks: rows
                .into_iter()
                .map(
                    |(chunk_id, body_offset, body_len, text, source_locator)| {
                        BodyWindowChunk {
                            chunk_id,
                            body_offset,
                            body_len,
                            text,
                            source_locator,
                        }
                    },
                )
                .collect(),
        })
    }
}
