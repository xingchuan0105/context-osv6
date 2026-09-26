//! `route` op (ADR-0012 §3.1): query-side six-axis Jev judgement + soft-match
//! scoring against compiled `chunk_facet` probabilities.
//!
//! score(chunk) = Σ_{k∈fired} qprob(k) · chunkp(k) · idf(k), where
//! idf(k) = ln(N_chunks / df(k)) over the same scope. Hard label intersection
//! is rejected by spec — query-side and compile-side classifications need not
//! agree; the product of probabilities absorbs disagreement.
//!
//! Output is chunk coordinates (`doc_id`, `offset`, `len`) that `doc_read`
//! consumes directly — never chunk text.

use std::collections::BTreeMap;

use avrag_rag_core_ports::facet_catalog;
use contracts::auth_runtime::AuthContext;
use contracts::{RouteArgs, ToolResult, ToolStatus, ToolTrace};
use uuid::Uuid;

use crate::RagRuntime;

/// Rerank (2026-09-26 ruling — hybrid elasticity on the six-axis screen):
/// when the soft-match head shows no clear winner, one Jev call re-judges
/// candidate relevance and the head is reordered. Fail-open to the facet
/// ranking — query-time enrichment, not the compile substrate.
const RERANK_CANDIDATES: usize = 8;
const RERANK_EXCERPT_CHARS: i64 = 400;

pub async fn run(runtime: &RagRuntime, auth: &AuthContext, args: &serde_json::Value) -> ToolResult {
    let mut normalized = args.clone();
    contracts::normalize_doc_id_alias(&mut normalized);
    let args: RouteArgs = match serde_json::from_value(normalized) {
        Ok(a) => a,
        Err(e) => return super::error_result("route", format!("invalid args: {e}")),
    };
    if args.query.trim().is_empty() {
        return super::error_result("route", "query must not be empty".to_string());
    }
    let Some(jev) = runtime.jev() else {
        return super::error_result("route", "jev port is not configured".to_string());
    };

    let doc_ids: Vec<Uuid> = args
        .doc_ids
        .iter()
        .filter_map(|id| Uuid::parse_str(id).ok())
        .collect();
    let started = std::time::Instant::now();
    // Empty pool can never produce candidates — return before the billed
    // facet-judgement call.
    if doc_ids.is_empty() {
        return ok(
            serde_json::json!({
                "query": args.query,
                "theta": args.theta,
                "qfacets": {},
                "pool_size": 0,
                "candidates": [],
            }),
            started.elapsed().as_millis() as u64,
        );
    }

    let catalog = facet_catalog();
    let questions = catalog.route_questions();
    let state = catalog.route_state(args.query.trim());
    let response = match jev
        .evaluate(auth, "jev_route", "route", state, &questions)
        .await
    {
        Ok(r) => r,
        Err(e) => return super::error_result("route", e.to_string()),
    };

    // Query facets: full probability map (≥0.3 shown to the model for
    // transparency); `fired` = the θ-thresholded set feeding the posting join.
    let qfacets: BTreeMap<String, f64> = response
        .answers
        .iter()
        .filter(|(_, p)| **p >= 0.3)
        .map(|(k, v)| (k.clone(), *v))
        .collect();
    let fired: Vec<(String, String)> = response
        .answers
        .iter()
        .filter(|(_, p)| **p >= args.theta)
        .filter_map(|(k, _)| {
            k.split_once(':')
                .map(|(a, l)| (a.to_string(), l.to_string()))
        })
        .collect();
    if fired.is_empty() {
        return ok(
            serde_json::json!({
                "query": args.query,
                "theta": args.theta,
                "qfacets": qfacets,
                "pool_size": 0,
                "candidates": [],
            }),
            started.elapsed().as_millis() as u64,
        );
    }

    let result = async {
        let n_chunks = runtime
            .data_plane
            .count_text_chunks(auth, &doc_ids)
            .await? as f64;
        let df: std::collections::HashMap<String, i64> = runtime
            .data_plane
            .facet_label_counts(auth, args.theta, &doc_ids)
            .await?
            .into_iter()
            .map(|c| (format!("{}:{}", c.axis, c.label), c.n))
            .collect();
        let rows = runtime
            .data_plane
            .facet_chunk_rows(auth, &fired, args.theta, &doc_ids)
            .await?;
        anyhow::Ok((n_chunks, df, rows))
    }
    .await;

    match result {
        Err(e) => super::error_result("route", e.to_string()),
        Ok((n_chunks, df, rows)) => {
            let mut candidates = score_candidates(
                &response.answers,
                &df,
                n_chunks,
                rows,
                args.limit as usize,
            );
            attach_next_candidates(runtime, auth, &mut candidates).await;
            // Elasticity: reorder a flat head by Jev relevance. Flat = the
            // adaptive-k shape says no dominant winner among the top scores.
            let mut rerank_meta = serde_json::json!({ "triggered": false });
            if candidates.len() >= 2 && runtime.jev().is_some() {
                let scores: Vec<f32> = candidates
                    .iter()
                    .map(|c| c["score"].as_f64().unwrap_or(0.0) as f32)
                    .collect();
                let flat = super::super::adaptive_k::adaptive_k(&scores).shape
                    != super::super::adaptive_k::ScoreShape::Steep;
                if flat {
                    match jev_rerank_candidates(runtime, auth, &args.query, &candidates).await {
                        Ok(p) => {
                            let n = p.len();
                            let mut order: Vec<usize> = (0..n).collect();
                            order.sort_by(|&a, &b| {
                                p[b]
                                    .partial_cmp(&p[a])
                                    .unwrap_or(std::cmp::Ordering::Equal)
                                    .then_with(|| {
                                        candidates[b]["score"]
                                            .as_f64()
                                            .partial_cmp(&candidates[a]["score"].as_f64())
                                            .unwrap_or(std::cmp::Ordering::Equal)
                                    })
                            });
                            candidates = order.iter().map(|&i| candidates[i].clone()).collect();
                            for (i, c) in candidates.iter_mut().enumerate() {
                                c["rank"] = serde_json::json!(i + 1);
                                if i < n {
                                    c["rerank_p"] = serde_json::json!(p[i]);
                                }
                            }
                            rerank_meta =
                                serde_json::json!({ "triggered": true, "candidates": n });
                        }
                        Err(e) => {
                            rerank_meta = serde_json::json!({ "triggered": false, "error": e })
                        }
                    }
                }
            }
            let mut data = serde_json::json!({
                "query": args.query,
                "theta": args.theta,
                "qfacets": qfacets,
                "pool_size": candidates.len(),
                "candidates": candidates,
                "rerank": rerank_meta,
            });
            ok(
                data,
                started.elapsed().as_millis() as u64,
            )
        }
    }
}

/// One Jev call, N candidate questions over body excerpts resolved from the
/// candidates' own (doc_id, offset) coordinates.
async fn jev_rerank_candidates(
    runtime: &RagRuntime,
    auth: &AuthContext,
    query: &str,
    candidates: &[serde_json::Value],
) -> Result<Vec<f32>, String> {
    let jev = runtime
        .jev()
        .ok_or_else(|| "jev port is not configured".to_string())?;
    let strings = avrag_rag_core_ports::runtime_strings();
    let head = candidates.len().min(RERANK_CANDIDATES);
    let mut state = serde_json::json!({ "question": query, "candidates": [] });
    let mut questions = BTreeMap::new();
    for (i, cand) in candidates.iter().take(head).enumerate() {
        let id = format!("c{i}");
        let text = match cand["doc_id"].as_str().and_then(|s| Uuid::parse_str(s).ok()) {
            Some(doc_id) => {
                let offset = cand["offset"].as_i64().unwrap_or(0);
                let window = runtime
                    .data_plane
                    .body_window(auth, doc_id, offset, RERANK_EXCERPT_CHARS)
                    .await
                    .map_err(|e| e.to_string())?;
                super::doc_read::slice_body(&window, offset, RERANK_EXCERPT_CHARS)
            }
            None => cand["head"].as_str().unwrap_or_default().to_string(),
        };
        state["candidates"]
            .as_array_mut()
            .expect("candidates array")
            .push(serde_json::json!({
                "id": id,
                "text": text,
            }));
        questions.insert(
            id.clone(),
            avrag_rag_core_ports::NoulQuestion::new(
                format!("{} Candidate id: {id}.", strings.rerank_instructions),
                strings.rerank_when_true.clone(),
                strings.rerank_when_false.clone(),
            ),
        );
    }
    let resp = jev
        .evaluate(auth, "jev_rerank", "rerank", state, &questions)
        .await
        .map_err(|e| e.to_string())?;
    Ok((0..head)
        .map(|i| {
            resp.answers
                .get(&format!("c{i}"))
                .copied()
                .unwrap_or(0.0) as f32
        })
        .collect())
}

/// Soft-match scoring: score(chunk) = Σ_k qprob(k) · chunkp(k) · idf(k)
/// over fired labels k. Returns coordinate-bearing candidates in rank order.
fn score_candidates(
    answers: &BTreeMap<String, f64>,
    df: &std::collections::HashMap<String, i64>,
    n_chunks: f64,
    rows: Vec<avrag_retrieval_data_plane::FacetChunkRow>,
    limit: usize,
) -> Vec<serde_json::Value> {
    // idf(k) = ln(N / df); df = 0 cannot produce a row, guard anyway.
    let idf = |key: &str| -> f64 {
        let d = *df.get(key).unwrap_or(&0) as f64;
        if n_chunks > 0.0 && d > 0.0 {
            (n_chunks / d).ln()
        } else {
            0.0
        }
    };
    struct Cand {
        doc_id: Uuid,
        offset: Option<i64>,
        len: Option<i64>,
        head: Option<String>,
        score: f64,
    }
    let mut scores: BTreeMap<Uuid, Cand> = BTreeMap::new();
    for row in rows {
        let key = format!("{}:{}", row.axis, row.label);
        let qprob = answers.get(&key).copied().unwrap_or(0.0);
        let add = qprob * f64::from(row.p) * idf(&key);
        if add <= 0.0 {
            continue;
        }
        let cand = scores.entry(row.chunk_id).or_insert(Cand {
            doc_id: row.doc_id,
            offset: row.body_offset,
            len: row.body_len,
            head: row.head.clone(),
            score: 0.0,
        });
        cand.score += add;
    }
    let mut ranked: Vec<(Uuid, Cand)> = scores.into_iter().collect();
    ranked.sort_by(|a, b| {
        b.1.score
            .partial_cmp(&a.1.score)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a.0.cmp(&b.0))
    });
    ranked.truncate(limit);
    ranked
        .iter()
        .enumerate()
        .map(|(i, (cid, c))| {
            serde_json::json!({
                "rank": i + 1,
                "chunk_id": cid.to_string(),
                "doc_id": c.doc_id.to_string(),
                "offset": c.offset,
                "len": c.len,
                "score": c.score,
                "head": c.head,
            })
        })
        .collect()
}

/// Same continuation hint as `doc_grep`: the chunk right after each
/// candidate, so a hit ending on a section heading can be read onward
/// (E2E-149 q003).
async fn attach_next_candidates(
    runtime: &RagRuntime,
    auth: &AuthContext,
    candidates: &mut [serde_json::Value],
) {
    for c in candidates.iter_mut() {
        let Some(cid) = c["chunk_id"].as_str().and_then(|s| Uuid::parse_str(s).ok()) else {
            continue;
        };
        if let Ok(Some(next)) = runtime.data_plane.next_chunk(auth, cid).await {
            c["next"] = serde_json::json!({
                "chunk_id": next.chunk_id.to_string(),
                "doc_id": next.doc_id.to_string(),
                "offset": next.body_offset,
                "len": next.body_len,
                "head": next.head,
            });
        }
    }
}

fn ok(data: serde_json::Value, elapsed_ms: u64) -> ToolResult {
    ToolResult {
        tool: "route".to_string(),
        version: "1.0".to_string(),
        status: ToolStatus::Ok,
        data: Some(data),
        trace: Some(ToolTrace {
            elapsed_ms: Some(elapsed_ms),
            raw_hit_count: None,
            hydrated_hit_count: None,
            degrade_reason: None,
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use avrag_retrieval_data_plane::FacetChunkRow;

    fn row(chunk: u128, axis: &str, label: &str, p: f32) -> FacetChunkRow {
        FacetChunkRow {
            chunk_id: Uuid::from_u128(chunk),
            doc_id: Uuid::from_u128(999),
            axis: axis.to_string(),
            label: label.to_string(),
            p,
            body_offset: Some(0),
            body_len: Some(100),
            head: None,
        }
    }

    #[test]
    fn higher_product_ranks_first() {
        let answers: BTreeMap<String, f64> =
            [("subject:person".to_string(), 0.9)].into_iter().collect();
        let df: std::collections::HashMap<String, i64> =
            [("subject:person".to_string(), 2)].into_iter().collect();
        let rows = vec![
            row(1, "subject", "person", 0.4),
            row(2, "subject", "person", 0.9),
        ];
        let out = score_candidates(&answers, &df, 10.0, rows, 50);
        assert_eq!(out[0]["chunk_id"], Uuid::from_u128(2).to_string());
        assert!(out[0]["score"].as_f64().unwrap() > out[1]["score"].as_f64().unwrap());
    }

    #[test]
    fn rare_label_beats_common_label_via_idf() {
        // chunk 1 hits a common label (df=9 of 10), chunk 2 a rare one (df=1).
        let answers: BTreeMap<String, f64> = [
            ("subject:person".to_string(), 0.9),
            ("relation:contest".to_string(), 0.9),
        ]
        .into_iter()
        .collect();
        let df: std::collections::HashMap<String, i64> = [
            ("subject:person".to_string(), 9),
            ("relation:contest".to_string(), 1),
        ]
        .into_iter()
        .collect();
        let rows = vec![
            row(1, "subject", "person", 0.9),
            row(2, "relation", "contest", 0.9),
        ];
        let out = score_candidates(&answers, &df, 10.0, rows, 50);
        assert_eq!(out[0]["chunk_id"], Uuid::from_u128(2).to_string());
    }

    #[test]
    fn limit_truncates_and_zero_df_row_drops() {
        let answers: BTreeMap<String, f64> =
            [("subject:person".to_string(), 0.9)].into_iter().collect();
        // df missing for the label → idf 0 → row contributes nothing.
        let df = std::collections::HashMap::new();
        let rows = vec![
            row(1, "subject", "person", 0.9),
            row(2, "subject", "person", 0.8),
            row(3, "subject", "person", 0.7),
        ];
        let out = score_candidates(&answers, &df, 10.0, rows, 2);
        assert!(out.is_empty(), "df=0 rows must not score");

        let df: std::collections::HashMap<String, i64> =
            [("subject:person".to_string(), 5)].into_iter().collect();
        let rows = vec![
            row(1, "subject", "person", 0.9),
            row(2, "subject", "person", 0.8),
            row(3, "subject", "person", 0.7),
        ];
        let out = score_candidates(&answers, &df, 10.0, rows, 2);
        assert_eq!(out.len(), 2);
        assert_eq!(out[0]["rank"], 1);
    }
}
