use std::time::Instant;

use avrag_llm::{LlmClient, LlmUsage};
use contracts::ToolResult;

use crate::runtime::{
    AgentRequest, AgentRunResult, AgentRunUsage, BudgetUsage, EvaluationSignals, FinalDecision,
    IterationRecord,
};

use super::telemetry::ReActIterationRecord;

/// Upper bound on sources disclosed when the answer carried no web marker.
/// The list renders unfolded only on demand, but every card is real DOM, so a
/// marker-less answer (a 40+ result merge is common) stays bounded here.
const MAX_DISCLOSED_WEB_SOURCES: usize = 10;

/// Search-layer citations, bounded, for the marker-less disclosure path.
fn disclose_web_citations(
    citations: &[contracts::chat::Citation],
) -> Vec<contracts::chat::Citation> {
    citations
        .iter()
        .filter(|citation| citation.layer.as_deref() == Some("search"))
        .take(MAX_DISCLOSED_WEB_SOURCES)
        .cloned()
        .collect()
}

pub struct RunContext<'a> {
    pub iteration: u8,
    pub max_iterations: u8,
    pub total_tool_calls: u32,
    pub telemetry_records: &'a [ReActIterationRecord],
    pub total_usage: &'a LlmUsage,
    pub reasoning_summary_acc: &'a str,
    pub start_time: Instant,
    /// Pre-loop query-card from `IterationState.query_card` (L0 题型卡), when
    /// the classification call succeeded; surfaced for white-box observability.
    pub query_card: Option<&'a super::query_card::QueryCard>,
    /// §3.5 evidence ledger — verbatim-attested notes project onto the
    /// persisted citation surface in `build_run_result`.
    pub evidence_ledger:
        Option<&'a std::sync::Mutex<avrag_rag_core::runtime::evidence::EvidenceLedger>>,
}

pub fn build_run_result(
    llm: &LlmClient,
    final_answer: String,
    request: &AgentRequest,
    collected_tool_results: &[ToolResult],
    ctx: &RunContext<'_>,
    final_decision: Option<FinalDecision>,
) -> AgentRunResult {
    let total_elapsed_ms = ctx.start_time.elapsed().as_millis() as u64;
    let mut all_citations =
        crate::helpers::build_all_citations_from_tool_results(collected_tool_results);
    if let Some(mutex) = ctx.evidence_ledger {
        let ledger = mutex.lock().unwrap_or_else(|e| e.into_inner());
        crate::helpers::apply_ledger_citations(&mut all_citations, &ledger);
    }
    // Models write bridge aliases `(#n)` + `SELECTED: #n`. Frontend only
    // renders `[[cite:chunk_id]]` / `[[web:n]]`. Materialize aliases into
    // user-visible cite markers and strip the SELECTED protocol line.
    let user_answer =
        crate::helpers::materialize_alias_citations_for_user(&final_answer, collected_tool_results);
    let mode_id = request.kind.as_canonical_str();
    let filtered =
        crate::helpers::filter_citations_for_mode(&mode_id, &user_answer, all_citations.clone());
    // Degradation: a turn that consulted the web can come back with no
    // resolvable marker (models drift to bare aliases, doc-style paren aliases,
    // or no attribution at all). Web sources are public URLs the turn actually
    // retrieved, so disclose them instead of shipping an answer whose facts
    // point nowhere. Doc citations stay marker-gated (ADR-0008): they identify
    // tenant data and must not reveal which documents were read.
    let citations = if filtered.is_empty() {
        let disclosed = disclose_web_citations(&all_citations);
        if !disclosed.is_empty() {
            tracing::warn!(
                target: "agent_loop::citations",
                disclosed = disclosed.len(),
                mode = %mode_id,
                "answer carried no resolvable web marker; disclosing retrieved sources"
            );
        }
        disclosed
    } else {
        filtered
    };
    let sources = crate::helpers::build_sources_from_tool_results(collected_tool_results);
    let degrade_trace = crate::helpers::degrade_trace_from_tool_results(collected_tool_results);

    AgentRunResult {
        answer: user_answer,
        answer_blocks: Vec::new(),
        citations,
        sources,
        reasoning_summary: if ctx.reasoning_summary_acc.is_empty() {
            None
        } else {
            Some(ctx.reasoning_summary_acc.to_string())
        },
        degrade_trace,
        usage: Some(AgentRunUsage {
            provider: if ctx.total_usage.provider.is_empty() {
                llm.config.provider_name()
            } else {
                ctx.total_usage.provider.clone()
            },
            model: if ctx.total_usage.model.is_empty() {
                llm.config.model.clone()
            } else {
                ctx.total_usage.model.clone()
            },
            prompt_tokens: ctx.total_usage.prompt_tokens as u64,
            completion_tokens: ctx.total_usage.completion_tokens as u64,
            total_tokens: ctx.total_usage.total_tokens as u64,
            request_count: ctx.telemetry_records.len() as u64,
            cached_tokens: ctx.total_usage.cached_tokens as u64,
            reasoning_tokens: ctx.total_usage.reasoning_tokens as u64,
        }),
        debug_payload: None,
        message_id: None,
        iterations: ctx
            .telemetry_records
            .iter()
            .map(|r| IterationRecord {
                iteration: r.iteration,
                plan: serde_json::json!({
                    "action_type": r.action_type,
                    "observation_preview": r.observation_preview,
                    "disclosed_skills": r.disclosed_skills,
                    "exit_reason": r.exit_reason,
                }),
                signals: EvaluationSignals::default(),
                decision: r.exit_reason.clone(),
                elapsed_ms: r.elapsed_ms,
                llm_evaluation: None,
                usage: r.llm_usage.clone(),
            })
            .collect(),
        total_tool_calls: ctx.total_tool_calls,
        tool_results: collected_tool_results.to_vec(),
        final_decision,
        trace_id: request.session_id.clone(),
        budget_used: Some(BudgetUsage {
            current: ctx.iteration,
            max: ctx.max_iterations,
        }),
        total_elapsed_ms: Some(total_elapsed_ms),
        routing_decision: None,
        query_card: ctx.query_card.cloned(),
        verify: None,
        knockout: None,
        ews: None,
        effective_model: None,
        effective_provider: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use contracts::chat::Citation;

    fn citation(id: i64, layer: Option<&str>) -> Citation {
        Citation {
            citation_id: id,
            source_scope: None,
            citation_status: None,
            doc_id: format!("https://example.com/{id}"),
            chunk_id: None,
            page: None,
            doc_name: "title".to_string(),
            preview: None,
            content: None,
            score: 1.0,
            layer: layer.map(str::to_string),
            chunk_type: Some("web".to_string()),
            asset_id: None,
            caption: None,
            image_url: None,
            parser_backend: None,
            source_locator: None,
            parse_run_id: None,
        }
    }

    /// Only web sources are disclosed on the marker-less path; doc citations
    /// stay marker-gated because they identify tenant data (ADR-0008).
    #[test]
    fn discloses_only_search_layer_citations() {
        let all = vec![
            citation(1, Some("search")),
            citation(2, Some("doc")),
            citation(3, Some("search")),
        ];
        let disclosed = disclose_web_citations(&all);
        assert_eq!(disclosed.len(), 2);
        assert!(
            disclosed
                .iter()
                .all(|c| c.layer.as_deref() == Some("search"))
        );
    }

    #[test]
    fn disclosed_list_is_bounded() {
        let all: Vec<Citation> = (1..=40).map(|id| citation(id, Some("search"))).collect();
        assert_eq!(
            disclose_web_citations(&all).len(),
            MAX_DISCLOSED_WEB_SOURCES
        );
    }
}
