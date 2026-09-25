//! `judge` op (ADR-0012 §3.4): sufficiency judgement — one Jev call per
//! resolved target excerpt, caller-supplied `noul` questions.
//!
//! Targets are `{doc_id, offset?}` (resolved through the canonical body
//! window) or `{text}` (inline excerpt). Scope enforcement comes from the
//! host-injected `doc_ids`; targets outside it are rejected per-target.
//! A failed target yields `{target, error}` — it does not fail the batch.

use std::collections::{BTreeMap, HashSet};

use avrag_rag_core_ports::NoulQuestion;
use contracts::auth_runtime::AuthContext;
use contracts::{JudgeArgs, ToolResult, ToolStatus, ToolTrace};
use uuid::Uuid;

use crate::RagRuntime;

/// jevwiki corpus.py: MAX_TARGETS per judge call.
const MAX_TARGETS: usize = 300;
/// Excerpt window sent to System One (chars); doc targets centre on `offset`.
const EXCERPT_CHARS: usize = 1500;
const EXCERPT_BACK: i64 = 750;
const CONCURRENCY: usize = 4;

pub async fn run(runtime: &RagRuntime, auth: &AuthContext, args: &serde_json::Value) -> ToolResult {
    let mut normalized = args.clone();
    contracts::normalize_doc_id_alias(&mut normalized);
    let args: JudgeArgs = match serde_json::from_value(normalized) {
        Ok(a) => a,
        Err(e) => return super::error_result("judge", format!("invalid args: {e}")),
    };
    if args.targets.is_empty() {
        return super::error_result("judge", "targets must not be empty".to_string());
    }
    if args.targets.len() > MAX_TARGETS {
        return super::error_result(
            "judge",
            format!("targets exceeds cap {MAX_TARGETS}"),
        );
    }
    let questions = match parse_questions(&args.questions) {
        Ok(q) => q,
        Err(e) => return super::error_result("judge", e),
    };
    let Some(jev) = runtime.jev() else {
        return super::error_result("judge", "jev port is not configured".to_string());
    };
    let scope: HashSet<Uuid> = args
        .doc_ids
        .iter()
        .filter_map(|id| Uuid::parse_str(id).ok())
        .collect();

    let started = std::time::Instant::now();
    // JoinSet (worker facet.rs pattern): owned futures cap in-flight Jev calls;
    // results land back by target index so order is preserved.
    let mut join_set = tokio::task::JoinSet::new();
    let mut outcomes: Vec<Option<Result<avrag_rag_core_ports::JevResponse, String>>> =
        (0..args.targets.len()).map(|_| None).collect();
    for (i, target) in args.targets.iter().enumerate() {
        while join_set.len() >= CONCURRENCY {
            match join_set.join_next().await {
                Some(Ok((idx, outcome))) => outcomes[idx] = Some(outcome),
                Some(Err(e)) => {
                    return super::error_result("judge", format!("judge task failed: {e}"));
                }
                None => {}
            }
        }
        let jev = jev.clone();
        let questions = questions.clone();
        let scope = scope.clone();
        let task = args.task.clone();
        let target = target.clone();
        let runtime = (*runtime).clone();
        let auth = (*auth).clone();
        join_set.spawn(async move {
            let outcome = async {
                let excerpt = resolve_excerpt(&runtime, &auth, &target, &scope).await?;
                let mut state = serde_json::json!({ "document_excerpt": excerpt });
                if let Some(t) = task {
                    state["task"] = serde_json::json!(t);
                }
                jev.evaluate(&auth, "jev_judge", "judge", state, &questions)
                    .await
                    .map_err(|e| e.to_string())
            }
            .await;
            (i, outcome)
        });
    }
    while let Some(joined) = join_set.join_next().await {
        match joined {
            Ok((idx, outcome)) => outcomes[idx] = Some(outcome),
            Err(e) => {
                return super::error_result("judge", format!("judge task failed: {e}"));
            }
        }
    }

    let mut results = Vec::with_capacity(outcomes.len());
    let mut input_tokens = 0u32;
    let mut calls = 0u32;
    for (outcome, target) in outcomes.into_iter().zip(args.targets.iter()) {
        let outcome = outcome.expect("every spawned target collected");
        match outcome {
            Ok(resp) => {
                calls += 1;
                input_tokens += resp.input_tokens;
                results.push(serde_json::json!({
                    "target": target,
                    "answers": resp.answers,
                }));
            }
            Err(e) => {
                results.push(serde_json::json!({
                    "target": target,
                    "error": e,
                }));
            }
        }
    }

    ToolResult {
        tool: "judge".to_string(),
        version: "1.0".to_string(),
        status: ToolStatus::Ok,
        data: Some(serde_json::json!({
            "results": results,
            "usage": { "jev_calls": calls, "input_tokens": input_tokens },
        })),
        trace: Some(ToolTrace {
            elapsed_ms: Some(started.elapsed().as_millis() as u64),
            raw_hit_count: Some(args.targets.len()),
            hydrated_hit_count: Some(calls as usize),
            degrade_reason: None,
        }),
    }
}

/// Excerpt for one target: `{text}` → first EXCERPT_CHARS chars;
/// `{doc_id[, offset]}` → canonical-body window centred on `offset` (or the
/// document head when `offset` is absent).
async fn resolve_excerpt(
    runtime: &RagRuntime,
    auth: &AuthContext,
    target: &serde_json::Value,
    scope: &HashSet<Uuid>,
) -> Result<String, String> {
    if let Some(text) = target.get("text").and_then(|v| v.as_str()) {
        return Ok(text.chars().take(EXCERPT_CHARS).collect());
    }
    let doc_raw = target
        .get("doc_id")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "target must carry `text` or `doc_id`".to_string())?;
    let doc_id = Uuid::parse_str(doc_raw)
        .map_err(|e| format!("invalid doc_id '{doc_raw}': {e}"))?;
    if !scope.is_empty() && !scope.contains(&doc_id) {
        return Err("target doc_id outside enforced scope".to_string());
    }
    let (offset, len) = match target.get("offset").and_then(|v| v.as_i64()) {
        Some(o) => ((o - EXCERPT_BACK).max(0), EXCERPT_CHARS as i64),
        None => (0, EXCERPT_CHARS as i64),
    };
    let window = runtime
        .data_plane
        .body_window(auth, doc_id, offset, len)
        .await
        .map_err(|e| e.to_string())?;
    Ok(super::doc_read::slice_body(&window, offset, len))
}

/// `questions`: id → string | `{instructions, true, false}`.
fn parse_questions(
    raw: &std::collections::HashMap<String, serde_json::Value>,
) -> Result<BTreeMap<String, NoulQuestion>, String> {
    if raw.is_empty() {
        return Err("questions must not be empty".to_string());
    }
    let mut out = BTreeMap::new();
    for (id, v) in raw {
        let q = match v {
            serde_json::Value::String(s) => {
                let strings = avrag_rag_core_ports::runtime_strings();
                NoulQuestion::new(
                    s.clone(),
                    strings.judge_when_true.clone(),
                    strings.judge_when_false.clone(),
                )
            }
            serde_json::Value::Object(o) => {
                let get = |k: &str| {
                    o.get(k)
                        .and_then(|v| v.as_str())
                        .map(str::to_string)
                        .ok_or_else(|| format!("question '{id}' missing `{k}`"))
                };
                NoulQuestion::new(get("instructions")?, get("true")?, get("false")?)
            }
            _ => return Err(format!("question '{id}' must be a string or noul object")),
        };
        out.insert(id.clone(), q);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    use avrag_rag_core_ports::{JevError, JevPort, JevResponse};
    use contracts::auth_runtime::{SubjectKind, UserId};

    /// Fails only the call whose excerpt contains "FAIL" — proves per-target
    /// error isolation; other calls answer one fixed noul probability.
    struct FlakyJev;

    #[async_trait::async_trait]
    impl JevPort for FlakyJev {
        async fn evaluate(
            &self,
            _auth: &AuthContext,
            _feature: &str,
            _stage: &str,
            state: serde_json::Value,
            _questions: &BTreeMap<String, NoulQuestion>,
        ) -> Result<JevResponse, JevError> {
            if state["document_excerpt"]
                .as_str()
                .unwrap_or_default()
                .contains("FAIL")
            {
                return Err(JevError::Transient("upstream 503".to_string()));
            }
            Ok(JevResponse {
                model: "stub".to_string(),
                answers: [("sufficient".to_string(), 0.8)].into_iter().collect(),
                input_tokens: 10,
                output_tokens: 2,
            })
        }
    }

    struct PanickingPlane;

    #[async_trait::async_trait]
    impl avrag_retrieval_data_plane::RetrievalReadPort for PanickingPlane {
        async fn search_bm25(
            &self,
            _: avrag_retrieval_data_plane::Bm25SearchRequest,
        ) -> anyhow::Result<avrag_retrieval_data_plane::Bm25SearchOutput> {
            panic!("data plane must not be reached");
        }
    }

    fn make_runtime(jev: Option<Arc<dyn JevPort>>) -> RagRuntime {
        let config = crate::test_doubles::test_rag_config().with_jev(jev);
        RagRuntime::with_data_plane(
            config,
            Arc::new(PanickingPlane) as Arc<dyn avrag_retrieval_data_plane::RetrievalReadPort>,
        )
    }

    fn auth() -> AuthContext {
        AuthContext::new(UserId::new(Uuid::from_u128(9)), SubjectKind::System)
    }

    #[tokio::test]
    async fn per_target_failure_keeps_order_and_batch_ok() {
        let runtime = make_runtime(Some(Arc::new(FlakyJev)));
        let args = serde_json::json!({
            "targets": [
                { "text": "first excerpt" },
                { "text": "this will FAIL" },
                { "text": "third excerpt" },
            ],
            "questions": { "sufficient": "Is this enough?" },
        });
        let res = run(&runtime, &auth(), &args).await;
        assert_eq!(res.status, ToolStatus::Ok);
        let data = res.data.unwrap();
        let results = data["results"].as_array().unwrap();
        assert_eq!(results.len(), 3);
        assert_eq!(results[0]["answers"]["sufficient"], 0.8);
        assert!(results[1]["error"].as_str().unwrap().contains("503"));
        assert_eq!(results[2]["answers"]["sufficient"], 0.8);
        assert_eq!(data["usage"]["jev_calls"], 2);
        // Target order preserved.
        assert_eq!(results[0]["target"]["text"], "first excerpt");
        assert_eq!(results[2]["target"]["text"], "third excerpt");
    }

    #[tokio::test]
    async fn missing_jev_port_is_deterministic_error() {
        let runtime = make_runtime(None);
        let args = serde_json::json!({
            "targets": [{ "text": "x" }],
            "questions": { "q": "ok?" },
        });
        let res = run(&runtime, &auth(), &args).await;
        assert_eq!(res.status, ToolStatus::Error);
        assert!(res.data.unwrap()["error"]
            .as_str()
            .unwrap()
            .contains("jev"));
    }

    #[tokio::test]
    async fn out_of_scope_doc_target_errors_not_batch() {
        let runtime = make_runtime(Some(Arc::new(FlakyJev)));
        let in_scope = Uuid::from_u128(1).to_string();
        let out_scope = Uuid::from_u128(2).to_string();
        let args = serde_json::json!({
            "targets": [{ "doc_id": out_scope }],
            "questions": { "q": "ok?" },
            "doc_ids": [in_scope],
        });
        let res = run(&runtime, &auth(), &args).await;
        assert_eq!(res.status, ToolStatus::Ok);
        let results = res.data.unwrap()["results"].as_array().unwrap().clone();
        assert!(results[0]["error"]
            .as_str()
            .unwrap()
            .contains("scope"));
    }
}

