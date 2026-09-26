use std::collections::BTreeMap;

use avrag_rag_core_ports::NoulQuestion;
use contracts::auth_runtime::AuthContext;
use contracts::chat::{ChatRequest, RagPlan, RagPlanItem};
use contracts::{LexicalRetrievalArgs, ToolResult, ToolStatus, ToolTrace};
use serde_json::json;

use crate::RagRuntime;

/// Rerank (2026-09-26 ruling — hybrid elasticity, replaces the retired
/// `judge` op): when the score shape has no clear winner, the host asks Jev
/// one noul question per candidate and reorders by relevance. Query-time
/// enrichment, NOT the compile substrate — a Jev failure degrades to the
/// original order (fail-open), unlike ingestion facet compile (fail-stop).
const RERANK_CANDIDATES: usize = 8;
const RERANK_EXCERPT_CHARS: usize = 400;

pub async fn run(runtime: &RagRuntime, auth: &AuthContext, args: &serde_json::Value) -> ToolResult {
    let args: LexicalRetrievalArgs = match serde_json::from_value(args.clone()) {
        Ok(a) => a,
        Err(e) => {
            return super::error_result("lexical_retrieval", format!("invalid args: {e}"));
        }
    };

    if args.terms.is_empty() {
        return super::error_result("lexical_retrieval", "terms must not be empty".to_string());
    }

    let query = args.terms.join(" ");
    let request = ChatRequest {
        query: query.clone(),
        workspace_id: None,
        session_id: None,
        agent_type: "chat".to_string(),
        capabilities: None,
        client_context: None,
        client_ip: None,
        source_type: None,
        source_token: None,
        doc_scope: args.doc_scope.clone(),
        messages: Vec::new(),
        stream: false,
        debug: false,
        language: None,
        format_hint: None,
            attachments: Vec::new(),
            turnstile_token: None,
    };

    let terms_for_hint = args.terms.clone();
    let rag_plan = RagPlan {
        plan_version: "rag-item-v2".to_string(),
        plan_confidence: 1.0,
        clarify_needed: false,
        clarify_message: String::new(),
        items: vec![RagPlanItem {
            priority: 1.0,
            query: None,
            bm25_terms: Some(args.terms),
            summary: None,
        }],
    };

    let started = std::time::Instant::now();
    let bm25_result = runtime.retrieve_bm25_stage(&request, auth, &rag_plan).await;

    match bm25_result {
        Ok((lists, degrade_trace)) => {
            let mut chunks: Vec<crate::ScoredChunk> =
                lists.into_iter().flat_map(|list| list.chunks).collect();
            let scores: Vec<f32> = chunks.iter().map(|c| c.score).collect();
            let adaptive = super::super::adaptive_k::adaptive_k(&scores);
            // M2 (E2E-149 q046): the OR-fallback ranking is a word-count heap —
            // its steep gap (token-stuffed title chunk vs body chunks) is not
            // evidence of relevance.
            let or_fallback = degrade_trace.iter().any(|d| {
                matches!(
                    &d.reason,
                    contracts::chat::DegradeReason::Other(s)
                        if s.contains("cjk_and_empty_or_fallback")
                )
            });
            // Rerank (2026-09-26 ruling — hybrid elasticity): recall without a
            // clear winner (fallback heap or flat shape) → Jev reorders by
            // relevance. Fail-open: a Jev error keeps the original order.
            let flat =
                or_fallback || adaptive.shape != super::super::adaptive_k::ScoreShape::Steep;
            let mut rerank_p: Option<Vec<f32>> = None;
            let mut rerank_meta = json!({ "triggered": false });
            if chunks.len() >= 2 && flat && runtime.jev().is_some() {
                match jev_rerank(runtime, auth, &query, &chunks).await {
                    Ok(p) => {
                        let n = p.len();
                        let mut order: Vec<usize> = (0..n).collect();
                        order.sort_by(|&a, &b| {
                            p[b]
                                .partial_cmp(&p[a])
                                .unwrap_or(std::cmp::Ordering::Equal)
                                .then_with(|| {
                                    chunks[b]
                                        .score
                                        .partial_cmp(&chunks[a].score)
                                        .unwrap_or(std::cmp::Ordering::Equal)
                                })
                        });
                        let mut reordered: Vec<crate::ScoredChunk> =
                            order.iter().map(|&i| chunks[i].clone()).collect();
                        reordered.extend_from_slice(&chunks[n..]);
                        chunks = reordered;
                        rerank_meta = json!({ "triggered": true, "candidates": n });
                        // p follows the same permutation as the chunks.
                        rerank_p = Some(order.iter().map(|&i| p[i]).collect());
                    }
                    Err(e) => rerank_meta = json!({ "triggered": false, "error": e }),
                }
            }
            let scores: Vec<f32> = match &rerank_p {
                Some(p) => {
                    let mut s = p.clone();
                    s.extend(chunks[p.len()..].iter().map(|c| c.score));
                    s
                }
                None => chunks.iter().map(|c| c.score).collect(),
            };
            let adaptive = super::super::adaptive_k::adaptive_k(&scores);
            let longlist = chunks.clone();
            // A successful rerank replaces the untrustworthy fallback heap
            // ranking, so the wide cut only applies to the unreranked path.
            let keep = if or_fallback && rerank_p.is_none() {
                super::super::adaptive_k::K_MAX.min(chunks.len())
            } else {
                adaptive.k
            };
            chunks.truncate(keep);
            chunks = crate::merge::finalize_evidence_package(
                runtime.content_store().as_deref(),
                auth,
                chunks,
                longlist,
            )
            .await;

            let chunk_json: Vec<_> = chunks.iter().map(super::scored_chunk_to_json).collect();
            // K1: always the object shape — carries the adaptive-k decision +
            // coaching hint. Extractors (store/progress/eval/observed-ids)
            // tolerate both shapes.
            let mut data = json!({
                "chunks": chunk_json,
                "adaptive_k": adaptive.k,
                "score_shape": adaptive.shape.as_str(),
                "request_query": query,
                "request_terms": terms_for_hint,
                "rerank": rerank_meta,
            });
            if let Some(p) = &rerank_p {
                if let Some(arr) = data["chunks"].as_array_mut() {
                    for (i, item) in arr.iter_mut().enumerate().take(p.len()) {
                        item["rerank_p"] = json!(p[i]);
                    }
                }
            }
            if chunks.is_empty() {
                // 2026-07-29: 0 命中数据 hint——AND 语义下哪个词杀死了查询是
                // 服务端可确定的事实（按词命中数），直接给数据而非建议。
                let hint =
                    zero_hit_data_hint(runtime, auth, &terms_for_hint, &args.doc_scope).await;
                data["retrieval_hint"] = json!(hint);
            } else if let Some(hint) = super::super::adaptive_k::hint_text(&adaptive) {
                data["retrieval_hint"] = json!(hint);
            }
            ToolResult {
                tool: "lexical_retrieval".to_string(),
                version: "1.0".to_string(),
                status: ToolStatus::Ok,
                data: Some(data),
                trace: Some(ToolTrace {
                    elapsed_ms: Some(started.elapsed().as_millis() as u64),
                    raw_hit_count: Some(chunks.len()),
                    hydrated_hit_count: Some(chunks.len()),
                    degrade_reason: if degrade_trace.is_empty() {
                        None
                    } else {
                        Some(
                            degrade_trace
                                .iter()
                                .map(|d| d.reason.as_str())
                                .collect::<Vec<_>>()
                                .join("; "),
                        )
                    },
                }),
            }
        }
        Err(e) => super::error_result("lexical_retrieval", e.to_string()),
    }
}

/// One Jev call, N candidate questions: `state = {question, candidates}`,
/// answers keyed `c0..cN` — the route op's 1-call-N-questions shape, with the
/// candidates in the state instead of the facet scheme.
async fn jev_rerank(
    runtime: &RagRuntime,
    auth: &AuthContext,
    query: &str,
    chunks: &[crate::ScoredChunk],
) -> Result<Vec<f32>, String> {
    let jev = runtime
        .jev()
        .ok_or_else(|| "jev port is not configured".to_string())?;
    let strings = avrag_rag_core_ports::runtime_strings();
    let head = chunks.len().min(RERANK_CANDIDATES);
    let mut state = json!({ "question": query, "candidates": [] });
    let mut questions = BTreeMap::new();
    for (i, chunk) in chunks.iter().take(head).enumerate() {
        let id = format!("c{i}");
        state["candidates"]
            .as_array_mut()
            .expect("candidates array")
            .push(json!({
                "id": id,
                "text": chunk.content.chars().take(RERANK_EXCERPT_CHARS).collect::<String>(),
            }));
        questions.insert(
            id.clone(),
            NoulQuestion::new(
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
    Ok(
        (0..head)
            .map(|i| {
                resp.answers
                    .get(&format!("c{i}"))
                    .copied()
                    .unwrap_or(0.0) as f32
            })
            .collect(),
    )
}

/// 0 命中时按词计命中数（复用同一 bm25 通道，仅该路径触发，封顶 8 词）。
/// 返回 (词, 池内命中数)；池上限 100，达到即"≥100"语义。
async fn per_term_hit_counts(
    runtime: &RagRuntime,
    auth: &AuthContext,
    terms: &[String],
    doc_scope: &[String],
) -> Vec<(String, usize)> {
    let mut out = Vec::new();
    for term in terms.iter().take(8) {
        let request = ChatRequest {
            query: term.clone(),
            workspace_id: None,
            session_id: None,
            agent_type: "chat".to_string(),
            capabilities: None,
            client_context: None,
            client_ip: None,
            source_type: None,
            source_token: None,
            doc_scope: doc_scope.to_vec(),
            messages: Vec::new(),
            stream: false,
            debug: false,
            language: None,
            format_hint: None,
            attachments: Vec::new(),
            turnstile_token: None,
        };
        let plan = RagPlan {
            plan_version: "rag-item-v2".to_string(),
            plan_confidence: 1.0,
            clarify_needed: false,
            clarify_message: String::new(),
            items: vec![RagPlanItem {
                priority: 1.0,
                query: None,
                bm25_terms: Some(vec![term.clone()]),
                summary: None,
            }],
        };
        let n = runtime
            .retrieve_bm25_stage(&request, auth, &plan)
            .await
            .map(|(lists, _)| lists.iter().map(|l| l.chunks.len()).sum())
            .unwrap_or(0);
        out.push((term.clone(), n));
    }
    out
}

fn fmt_counts(counts: &[(String, usize)]) -> String {
    counts
        .iter()
        .map(|(t, n)| {
            if *n >= 100 {
                format!("「{t}」=≥100 条")
            } else {
                format!("「{t}」={n} 条")
            }
        })
        .collect::<Vec<_>>()
        .join("、")
}

/// 数据形态 0 命中 hint（2026-07-29，替代 E3 散文 hint）：多词 AND 下哪个词
/// 使整查归零是服务端可确定的事实——给词级命中数，删词动作由模型自读。
async fn zero_hit_data_hint(
    runtime: &RagRuntime,
    auth: &AuthContext,
    terms: &[String],
    doc_scope: &[String],
) -> String {
    if terms.len() == 1 {
        return format!(
            "0 命中：「{}」在 scope 内不存在。换词/换表述，或按查无流程处理。",
            terms[0]
        );
    }
    let counts = per_term_hit_counts(runtime, auth, terms, doc_scope).await;
    let detail = fmt_counts(&counts);
    let zeros: Vec<&str> = counts
        .iter()
        .filter(|(_, n)| *n == 0)
        .map(|(t, _)| t.as_str())
        .collect();
    if zeros.len() == counts.len() {
        format!(
            "0 命中：{detail}——全部词在 scope 内均不存在，按查无流程处理（不要换措辞重试同类查询）；多轮对话先回看上文答案是否已含该数据。"
        )
    } else if !zeros.is_empty() {
        format!(
            "0 命中（多词 AND）：{detail}——「{}」在 scope 内不存在；AND 语义下一词为零整查归零，删去 0 条词重试。",
            zeros.join("」「")
        )
    } else {
        format!("0 命中（多词 AND）：{detail}——各词分别存在但不共现于同一段；减词或拆成单词查询。")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    use avrag_rag_core_ports::{JevError, JevPort, JevResponse};
    use avrag_retrieval_data_plane::{
        Bm25SearchOutput, Bm25SearchRequest, Bm25SearchTrace, ScoredChunk,
    };
    use contracts::auth_runtime::{SubjectKind, UserId};
    use uuid::Uuid;

    #[test]
    fn fmt_counts_marks_pool_ceiling() {
        let counts = vec![
            ("详细设计".to_string(), 3usize),
            ("阶段".to_string(), 100usize),
        ];
        let s = fmt_counts(&counts);
        assert!(s.contains("「详细设计」=3 条"), "{s}");
        assert!(s.contains("「阶段」=≥100 条"), "{s}");
    }

    // ── rerank (2026-09-26 ruling) ────────────────────────────────────────

    struct FixedChunks(Vec<ScoredChunk>);

    #[async_trait::async_trait]
    impl avrag_retrieval_data_plane::RetrievalReadPort for FixedChunks {
        async fn search_bm25(
            &self,
            _request: Bm25SearchRequest,
        ) -> anyhow::Result<Bm25SearchOutput> {
            Ok(Bm25SearchOutput {
                chunks: self.0.clone(),
                trace: Bm25SearchTrace {
                    backend: "stub".to_string(),
                    raw_hit_count: self.0.len(),
                    hydrated_hit_count: self.0.len(),
                    fallback_reason: None,
                },
            })
        }
    }

    /// Records whether Jev was called; answers each `cN` from the map, or fails.
    struct MapJev {
        answers: BTreeMap<String, f64>,
        called: Arc<std::sync::atomic::AtomicBool>,
        fail: bool,
    }

    #[async_trait::async_trait]
    impl JevPort for MapJev {
        async fn evaluate(
            &self,
            _auth: &AuthContext,
            _feature: &str,
            _stage: &str,
            _state: serde_json::Value,
            questions: &BTreeMap<String, NoulQuestion>,
        ) -> Result<JevResponse, JevError> {
            self.called
                .store(true, std::sync::atomic::Ordering::SeqCst);
            if self.fail {
                return Err(JevError::Transient("stub 503".to_string()));
            }
            assert!(!questions.is_empty());
            Ok(JevResponse {
                model: "stub".to_string(),
                answers: self.answers.clone(),
                input_tokens: 1,
                output_tokens: 1,
            })
        }
    }

    fn chunk(id: u128, score: f32) -> ScoredChunk {
        ScoredChunk::new_text(
            Uuid::from_u128(id),
            Uuid::from_u128(100 + id),
            format!("chunk {id}"),
            score,
            "stub".to_string(),
            None,
        )
    }

    fn make_runtime(
        scores: &[f32],
        answers: BTreeMap<String, f64>,
        fail: bool,
    ) -> (RagRuntime, Arc<std::sync::atomic::AtomicBool>) {
        let called = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let config = crate::test_doubles::test_rag_config().with_jev(Some(Arc::new(MapJev {
            answers,
            called: Arc::clone(&called),
            fail,
        })));
        let plane: Arc<dyn avrag_retrieval_data_plane::RetrievalReadPort> = Arc::new(FixedChunks(
            scores
                .iter()
                .enumerate()
                .map(|(i, s)| chunk(i as u128, *s))
                .collect(),
        ));
        (RagRuntime::with_data_plane(config, plane), called)
    }

    fn auth() -> AuthContext {
        AuthContext::new(UserId::new(Uuid::from_u128(9)), SubjectKind::System)
    }

    fn args_with_terms(v: &[&str]) -> serde_json::Value {
        serde_json::json!({
            "terms": v,
            "doc_scope": ["00000000-0000-0000-0000-000000000001"],
        })
    }

    #[tokio::test]
    async fn flat_scores_trigger_rerank_and_reorder() {
        // Flat Jev distribution (no dominant gap) → all candidates returned in
        // Jev-relevance order.
        let answers = BTreeMap::from([
            ("c0".to_string(), 0.82),
            ("c1".to_string(), 0.9),
            ("c2".to_string(), 0.87),
            ("c3".to_string(), 0.85),
        ]);
        let (runtime, called) = make_runtime(&[0.5, 0.5, 0.5, 0.5], answers, false);
        let res = run(&runtime, &auth(), &args_with_terms(&["词"])).await;
        assert_eq!(res.status, ToolStatus::Ok);
        let data = res.data.expect("data");
        assert_eq!(data["rerank"]["triggered"], true);
        let chunks = data["chunks"].as_array().expect("chunks");
        // Reordered by Jev relevance: c1 first, then c2, c3, c0.
        assert_eq!(chunks[0]["text"], "chunk 1");
        assert!(
            (chunks[0]["rerank_p"].as_f64().unwrap() - 0.9).abs() < 1e-6,
            "{}",
            chunks[0]["rerank_p"]
        );
        assert_eq!(chunks[1]["text"], "chunk 2");
        assert_eq!(chunks[2]["text"], "chunk 3");
        assert_eq!(chunks[3]["text"], "chunk 0");
        assert!(called.load(std::sync::atomic::Ordering::SeqCst));
    }

    #[tokio::test]
    async fn steep_scores_skip_rerank() {
        let (runtime, called) = make_runtime(&[0.95, 0.1], BTreeMap::new(), false);
        let res = run(&runtime, &auth(), &args_with_terms(&["词"])).await;
        assert_eq!(res.status, ToolStatus::Ok);
        let data = res.data.expect("data");
        assert_eq!(data["rerank"]["triggered"], false);
        assert!(
            data.get("rerank").and_then(|r| r.get("error")).is_none(),
            "skip must not surface a rerank error: {data}"
        );
        assert!(!called.load(std::sync::atomic::Ordering::SeqCst));
    }

    #[tokio::test]
    async fn jev_failure_degrades_to_original_order() {
        let (runtime, called) = make_runtime(&[0.5, 0.5], BTreeMap::new(), true);
        let res = run(&runtime, &auth(), &args_with_terms(&["词"])).await;
        assert_eq!(res.status, ToolStatus::Ok, "fail-open: rerank is elasticity");
        let data = res.data.expect("data");
        assert_eq!(data["rerank"]["triggered"], false);
        assert!(
            data["rerank"]["error"]
                .as_str()
                .unwrap_or_default()
                .contains("503")
        );
        let chunks = data["chunks"].as_array().expect("chunks");
        assert_eq!(chunks[0]["text"], "chunk 0");
        assert!(!chunks[0].as_object().unwrap().contains_key("rerank_p"));
        assert!(called.load(std::sync::atomic::Ordering::SeqCst));
    }
}
