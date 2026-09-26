use crate::{PgvectorDataPlane, owner_uuid};
use avrag_retrieval_data_plane::{
    Bm25SearchOutput, Bm25SearchRequest, Bm25SearchTrace, ScoredChunk,
};
use contracts::auth_runtime::AuthContext;
use serde_json::Value;
use uuid::Uuid;

const LIST_QUERY_LIMIT: i64 = 16_384;

impl PgvectorDataPlane {
    pub(crate) async fn search_bm25_impl(
        &self,
        request: Bm25SearchRequest,
    ) -> anyhow::Result<Bm25SearchOutput> {
        if request.query.trim().is_empty() {
            return Ok(Bm25SearchOutput {
                chunks: Vec::new(),
                trace: Bm25SearchTrace {
                    backend: "pgvector_fts".to_string(),
                    raw_hit_count: 0,
                    hydrated_hit_count: 0,
                    fallback_reason: None,
                },
            });
        }
        let Some(doc_ids) = request.doc_ids.as_ref().filter(|ids| !ids.is_empty()) else {
            return Ok(Bm25SearchOutput {
                chunks: Vec::new(),
                trace: Bm25SearchTrace {
                    backend: "pgvector_fts".to_string(),
                    raw_hit_count: 0,
                    hydrated_hit_count: 0,
                    fallback_reason: None,
                },
            });
        };

        let owner = owner_uuid(&request.auth);
        let limit = request.limit as i64;
        let q = request.query.trim();

        // E1 (2026-07-28): the 'simple' tsvector config cannot tokenize CJK —
        // Chinese queries always scored 0. Route CJK queries to the pg_bigm
        // path (LIKE per term + similarity() score); ASCII stays on
        // tsvector/ts_rank. Same return shape and backend labels either way.
        // CJK AND→OR fallback: multi-term AND kills queries whose terms never
        // co-occur in one chunk (E2E-149 q23 class) — empty AND retries as OR
        // ranked by matched-term count then similarity sum.
        let (rows, fallback_reason) = if has_cjk(q) {
            self.search_bm25_cjk(q, owner, doc_ids, limit).await?
        } else {
            let rows = sqlx::query_as::<_, TextChunkRow>(
                r#"
                SELECT chunk_id, doc_id, text, page, chunk_type, parser_backend,
                       source_locator, parse_run_id,
                       ts_rank(search_vector, plainto_tsquery('simple', $1))::float4 AS score
                FROM rag_text_chunks
                JOIN documents d ON d.id = rag_text_chunks.doc_id AND d.status = 'completed'
                WHERE rag_text_chunks.owner_user_id = $2
                  AND rag_text_chunks.doc_id = ANY($3)
                  AND search_vector @@ plainto_tsquery('simple', $1)
                ORDER BY score DESC
                LIMIT $4
                "#,
            )
            .bind(q)
            .bind(owner)
            .bind(doc_ids)
            .bind(limit)
            .fetch_all(&mut *self.tenant_tx(owner).await?)
            .await?;
            (rows, None)
        };

        let raw_hit_count = rows.len();
        let chunks: Vec<ScoredChunk> = rows
            .into_iter()
            .map(|r| r.into_scored("pgvector_fts"))
            .collect();
        let hydrated_hit_count = chunks.len();

        Ok(Bm25SearchOutput {
            chunks,
            trace: Bm25SearchTrace {
                backend: "pgvector_fts".to_string(),
                raw_hit_count,
                hydrated_hit_count,
                fallback_reason,
            },
        })
    }

    /// E1: CJK lexical path over pg_bigm — one `text LIKE '%term%'` per
    /// whitespace-split term (AND chain), scored by the sum of pg_trgm
    /// `similarity(text, term)` (float4, 0..1 per term). Mirrors the tsvector
    /// path's filters (owner / required doc scope / limit) and row shape.
    /// NOTE: LIKE (not ILIKE) — the gin_bigm_ops opclass only accelerates the
    /// case-sensitive operator; CJK has no case, and embedded ASCII terms are
    /// matched as written (verified 2026-07-28: ILIKE seq-scans).
    async fn search_bm25_cjk(
        &self,
        q: &str,
        owner: Uuid,
        doc_ids: &[Uuid],
        limit: i64,
    ) -> anyhow::Result<(Vec<TextChunkRow>, Option<String>)> {
        let terms = split_terms(q);
        let (sql, patterns) = build_cjk_bm25_query(&terms);
        let mut query = sqlx::query_as::<_, TextChunkRow>(&sql);
        for pattern in &patterns {
            query = query.bind(pattern);
        }
        query = query.bind(owner);
        query = query.bind(doc_ids);
        query = query.bind(limit);
        let rows = query.fetch_all(&mut *self.tenant_tx(owner).await?).await?;
        if !rows.is_empty() || terms.len() < 2 {
            return Ok((rows, None));
        }
        // AND found nothing but ≥2 terms exist: retry as OR ranked by
        // matched-term count then similarity sum. Single-term queries and
        // non-empty AND results never reach here.
        let (or_sql, or_patterns) = build_cjk_bm25_or_query(&terms);
        let mut query = sqlx::query_as::<_, TextChunkRow>(&or_sql);
        for pattern in &or_patterns {
            query = query.bind(pattern);
        }
        query = query.bind(owner);
        query = query.bind(doc_ids);
        query = query.bind(limit);
        let rows = query.fetch_all(&mut *self.tenant_tx(owner).await?).await?;
        let reason = format!(
            "cjk_and_empty_or_fallback: AND({} terms)=0, OR={} hits",
            terms.len().min(MAX_CJK_TERMS),
            rows.len()
        );
        Ok((rows, Some(reason)))
    }

    pub(crate) async fn count_text_chunks_impl(
        &self,
        auth: &AuthContext,
        doc_ids: &[Uuid],
    ) -> anyhow::Result<usize> {
        if doc_ids.is_empty() {
            return Ok(0);
        }
        let owner = owner_uuid(auth);
        let (count,): (i64,) = sqlx::query_as(
            r#"
            SELECT COUNT(*)::bigint FROM rag_text_chunks
            JOIN documents d ON d.id = rag_text_chunks.doc_id AND d.status = 'completed'
            WHERE rag_text_chunks.owner_user_id = $1 AND rag_text_chunks.doc_id = ANY($2)
            "#,
        )
        .bind(owner)
        .bind(doc_ids)
        .fetch_one(&mut *self.tenant_tx(owner).await?)
        .await?;
        Ok(count as usize)
    }

    pub(crate) async fn list_text_chunks_impl(
        &self,
        auth: &AuthContext,
        doc_ids: &[Uuid],
    ) -> anyhow::Result<Vec<ScoredChunk>> {
        if doc_ids.is_empty() {
            return Ok(Vec::new());
        }
        let owner = owner_uuid(auth);
        let rows = sqlx::query_as::<_, TextChunkRow>(
            r#"
            SELECT chunk_id, doc_id, text, page, chunk_type, parser_backend,
                   source_locator, parse_run_id,
                   0.0::float4 AS score
            FROM rag_text_chunks
            JOIN documents d ON d.id = rag_text_chunks.doc_id AND d.status = 'completed'
            WHERE rag_text_chunks.owner_user_id = $1 AND rag_text_chunks.doc_id = ANY($2)
            LIMIT $3
            "#,
        )
        .bind(owner)
        .bind(doc_ids)
        .bind(LIST_QUERY_LIMIT)
        .fetch_all(&mut *self.tenant_tx(owner).await?)
        .await?;
        Ok(rows
            .into_iter()
            .map(|r| r.into_scored("pgvector_doc_scan"))
            .collect())
    }
}

#[derive(sqlx::FromRow)]
struct TextChunkRow {
    chunk_id: Uuid,
    doc_id: Uuid,
    text: String,
    page: Option<i64>,
    chunk_type: String,
    parser_backend: Option<String>,
    source_locator: Option<Value>,
    parse_run_id: Uuid,
    score: f32,
}

impl TextChunkRow {
    fn into_scored(self, channel: &str) -> ScoredChunk {
        // Figure dual-write (2026-08-04) stores asset_id/image_path/caption on source_locator.
        let (asset_id, image_path, caption) = figure_meta_from_locator(self.source_locator.as_ref());
        let cursor = avrag_retrieval_data_plane::cursor_from_value(self.source_locator.as_ref());
        ScoredChunk {
            chunk_id: self.chunk_id,
            doc_id: self.doc_id,
            content: self.text,
            score: self.score,
            source: channel.to_string(),
            page: self.page,
            chunk_type: self.chunk_type,
            asset_id,
            caption,
            image_path,
            parser_backend: self.parser_backend,
            source_locator: self.source_locator,
            parse_run_id: Some(self.parse_run_id),
            cursor,
            member_chunk_ids: vec![],
        }
    }
}

fn figure_meta_from_locator(
    locator: Option<&Value>,
) -> (Option<Uuid>, Option<String>, Option<String>) {
    let Some(obj) = locator.and_then(|v| v.as_object()) else {
        return (None, None, None);
    };
    let asset_id = obj
        .get("asset_id")
        .and_then(|v| v.as_str())
        .and_then(|s| Uuid::parse_str(s).ok());
    let image_path = obj
        .get("image_path")
        .and_then(|v| v.as_str())
        .map(str::to_string)
        .filter(|s| !s.trim().is_empty());
    let caption = obj
        .get("caption")
        .and_then(|v| v.as_str())
        .map(str::to_string)
        .filter(|s| !s.trim().is_empty());
    (asset_id, image_path, caption)
}

// ---------------------------------------------------------------------------
// E1: CJK lexical path helpers (pg_bigm LIKE + similarity)
// ---------------------------------------------------------------------------

/// Cap on LIKE terms per CJK query (keeps the dynamic SQL small; extra
/// whitespace-separated terms are dropped, most-specific first).
const MAX_CJK_TERMS: usize = 8;

/// True when the query contains any CJK ideograph (unified + ext-B +
/// compatibility). The tsvector 'simple' config cannot tokenize these, so
/// such queries must route to the pg_bigm LIKE path.
fn has_cjk(s: &str) -> bool {
    s.chars().any(|c| {
        matches!(c as u32, 0x2E80..=0x9FFF | 0xF900..=0xFAFF | 0x20000..=0x2A6DF)
    })
}

/// Escape LIKE metacharacters for `ESCAPE '\'` patterns.
fn escape_like(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        if matches!(c, '\\' | '%' | '_') {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

/// Term shaping for the CJK/LIKE path: delegates to the shared
/// `split_lexical_terms` (jieba segmentation of ≥6-char CJK clauses,
/// particle-edge stripping, dedupe) — whole-clause patterns were a
/// guaranteed 0-hit (E2E-149 q133/q134 class).
fn split_terms(query: &str) -> Vec<String> {
    common::text_segment::split_lexical_terms(query)
}

/// Build the CJK bm25 query: `$1..$n` are the `%term%` LIKE patterns
/// (escaped), then owner, doc_ids, then limit — matching the bind order in
/// `search_bm25_cjk`. Scope is always `doc_id = ANY` (no owner-wide branch).
fn build_cjk_bm25_query(terms: &[String]) -> (String, Vec<String>) {
    let n = terms.len().min(MAX_CJK_TERMS);
    let score = (1..=n)
        .map(|i| format!("similarity(text, ${i})"))
        .collect::<Vec<_>>()
        .join(" + ");
    let conds = (1..=n)
        .map(|i| format!("text LIKE ${i} ESCAPE '\\'"))
        .collect::<Vec<_>>()
        .join(" AND ");
    let owner_idx = n + 1;
    let doc_idx = n + 2;
    let limit_idx = n + 3;
    let sql = format!(
        "SELECT chunk_id, doc_id, text, page, chunk_type, parser_backend,\n\
         \x20      source_locator, parse_run_id,\n\
         \x20      ({score})::float4 AS score\n\
         FROM rag_text_chunks\n\
         JOIN documents d ON d.id = rag_text_chunks.doc_id AND d.status = 'completed'\n\
         WHERE rag_text_chunks.owner_user_id = ${owner_idx}\n\
         \x20 AND rag_text_chunks.doc_id = ANY(${doc_idx})\n\
         \x20 AND {conds}\nORDER BY score DESC\nLIMIT ${limit_idx}"
    );
    let patterns = terms
        .iter()
        .take(n)
        .map(|t| format!("%{}%", escape_like(t)))
        .collect();
    (sql, patterns)
}

/// OR fallback for the CJK path: same binds as the AND builder, but terms
/// OR-chained and ranked by matched-term count first, similarity sum second.
/// Only used when the AND query returns zero rows.
fn build_cjk_bm25_or_query(terms: &[String]) -> (String, Vec<String>) {
    let n = terms.len().min(MAX_CJK_TERMS);
    let sim_sum = (1..=n)
        .map(|i| format!("similarity(text, ${i})"))
        .collect::<Vec<_>>()
        .join(" + ");
    let matched = (1..=n)
        .map(|i| format!("CASE WHEN text LIKE ${i} ESCAPE '\\' THEN 1 ELSE 0 END"))
        .collect::<Vec<_>>()
        .join(" + ");
    let conds = (1..=n)
        .map(|i| format!("text LIKE ${i} ESCAPE '\\'"))
        .collect::<Vec<_>>()
        .join(" OR ");
    let owner_idx = n + 1;
    let doc_idx = n + 2;
    let limit_idx = n + 3;
    let sql = format!(
        "SELECT chunk_id, doc_id, text, page, chunk_type, parser_backend,\n\
         \x20      source_locator, parse_run_id,\n\
         \x20      (({matched}) * 10 + ({sim_sum}))::float4 AS score\n\
         FROM rag_text_chunks\n\
         JOIN documents d ON d.id = rag_text_chunks.doc_id AND d.status = 'completed'\n\
         WHERE rag_text_chunks.owner_user_id = ${owner_idx}\n\
         \x20 AND rag_text_chunks.doc_id = ANY(${doc_idx})\n\
         \x20 AND ({conds})\nORDER BY score DESC\nLIMIT ${limit_idx}"
    );
    let patterns = terms
        .iter()
        .take(n)
        .map(|t| format!("%{}%", escape_like(t)))
        .collect();
    (sql, patterns)
}

#[cfg(test)]
mod tests {
    use super::*;
    use contracts::auth_runtime::{ActorId, AuthContext, SubjectKind, UserId};

    #[test]
    fn cjk_detection() {
        assert!(has_cjk("速冻机"));
        assert!(has_cjk("4R营销策略"));
        assert!(has_cjk("营销 strategy"));
        assert!(!has_cjk("salesforce FY25"));
        assert!(!has_cjk("4R"));
        assert!(!has_cjk(""));
    }

    #[test]
    fn like_escaping() {
        assert_eq!(escape_like("100%"), "100\\%");
        assert_eq!(escape_like("a_b"), "a\\_b");
        assert_eq!(escape_like("c\\d"), "c\\\\d");
        assert_eq!(escape_like("速冻机"), "速冻机");
    }

    #[test]
    fn term_splitting() {
        assert_eq!(split_terms("速冻机  年产 "), vec!["速冻机", "年产"]);
        assert_eq!(split_terms("营销"), vec!["营销"]);
        assert!(split_terms("   ").is_empty());
    }

    #[test]
    fn long_cjk_clauses_segment_into_like_anchors() {
        // q133 class: a whole clause as one pattern is a guaranteed 0-hit.
        let terms = split_terms("检索Y冷冻设备公司2020年营业收入 并核对2019年收入减少金额");
        assert!(
            terms.contains(&"冷冻".to_string()) || terms.contains(&"冷冻设备".to_string()),
            "{terms:?}"
        );
        assert!(terms.iter().all(|t| t.chars().count() <= 8), "{terms:?}");
    }

    #[test]
    fn cjk_query_sql_and_binds() {
        let (sql, patterns) = build_cjk_bm25_query(
            &["速冻机".to_string(), "年产".to_string()],
        );
        assert_eq!(patterns, vec!["%速冻机%", "%年产%"]);
        // score sums both similarities; conditions AND-chained with ESCAPE.
        assert!(sql.contains("(similarity(text, $1) + similarity(text, $2))::float4 AS score"), "{sql}");
        assert!(sql.contains("text LIKE $1 ESCAPE '\\' AND text LIKE $2 ESCAPE '\\'"), "{sql}");
        // bind order: terms, owner($3), doc_ids($4), limit($5).
        assert!(sql.contains("rag_text_chunks.owner_user_id = $3"), "{sql}");
        assert!(sql.contains("rag_text_chunks.doc_id = ANY($4)"), "{sql}");
        assert!(sql.contains("LIMIT $5"), "{sql}");
        assert!(!sql.contains("LIMIT $3\n") && !sql.contains("LIMIT $3\r"));
    }

    #[test]
    fn cjk_or_fallback_ranks_by_matched_count_then_similarity() {
        let (sql, patterns) =
            build_cjk_bm25_or_query(&["速冻机".to_string(), "年产".to_string()]);
        assert_eq!(patterns, vec!["%速冻机%", "%年产%"]);
        assert!(sql.contains("text LIKE $1 ESCAPE '\\' OR text LIKE $2 ESCAPE '\\'"), "{sql}");
        assert!(sql.contains("CASE WHEN text LIKE $1"), "{sql}");
        assert!(sql.contains("rag_text_chunks.owner_user_id = $3"), "{sql}");
        assert!(sql.contains("rag_text_chunks.doc_id = ANY($4)"), "{sql}");
        assert!(sql.contains("LIMIT $5"), "{sql}");
    }

    #[test]
    fn cjk_query_escapes_patterns_and_caps_terms() {
        let (sql, patterns) = build_cjk_bm25_query(&["100%_\\".to_string()]);
        assert_eq!(patterns, vec!["%100\\%\\_\\\\%"]);
        assert!(sql.contains("text LIKE $1 ESCAPE '\\'"), "{sql}");
        assert!(sql.contains("doc_id = ANY($3)"), "{sql}");

        let many: Vec<String> = (0..12).map(|i| format!("词{i}")).collect();
        let (sql, patterns) = build_cjk_bm25_query(&many);
        assert_eq!(patterns.len(), MAX_CJK_TERMS);
        assert!(sql.contains("rag_text_chunks.owner_user_id = $9"), "{sql}");
        assert!(sql.contains("rag_text_chunks.doc_id = ANY($10)"), "{sql}");
        assert!(sql.contains("LIMIT $11"), "{sql}");
    }

    #[test]
    fn missing_or_empty_doc_ids_are_a_closed_scope() {
        fn closed(doc_ids: Option<Vec<Uuid>>) -> bool {
            doc_ids.as_ref().filter(|ids| !ids.is_empty()).is_none()
        }
        assert!(closed(None));
        assert!(closed(Some(vec![])));
        assert!(!closed(Some(vec![Uuid::nil()])));
    }

    #[test]
    fn share_remapped_owner_still_needs_doc_ids() {
        // Share visitors are remapped to the owner's user_id before search.
        // Fail-closed is the missing doc_ids, not a different owner column.
        let owner = Uuid::new_v4();
        let share_auth = AuthContext::new(UserId::from(owner), SubjectKind::User)
            .with_actor_id(ActorId::new(Uuid::new_v4()));
        assert_eq!(crate::owner_uuid(&share_auth), owner);
        let (sql, _) = build_cjk_bm25_query(&["词".to_string()]);
        assert!(sql.contains("doc_id = ANY("), "{sql}");
    }
}
