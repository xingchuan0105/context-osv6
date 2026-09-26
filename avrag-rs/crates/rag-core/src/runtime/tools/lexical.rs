use contracts::auth_runtime::AuthContext;
use contracts::chat::{ChatRequest, RagPlan, RagPlanItem};
use contracts::{LexicalRetrievalArgs, ToolResult, ToolStatus, ToolTrace};
use serde_json::json;

use crate::RagRuntime;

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
            let longlist = chunks.clone();
            // M2 (E2E-149 q046): the OR-fallback ranking is a word-count heap —
            // its steep gap (token-stuffed title chunk vs body chunks) is not
            // evidence of relevance, so the wide cut replaces the gap cut.
            let or_fallback = degrade_trace.iter().any(|d| {
                matches!(
                    &d.reason,
                    contracts::chat::DegradeReason::Other(s)
                        if s.contains("cjk_and_empty_or_fallback")
                )
            });
            let keep = if or_fallback {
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
            });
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
}
