use contracts::chat::{ChatRequest, RagPlanItem, RagTraceItem};
use uuid::Uuid;

use super::FINAL_RERANK_BUDGET;

pub(super) fn item_payload_kind(item: &RagPlanItem) -> &'static str {
    if item
        .summary
        .as_deref()
        .is_some_and(|value| matches!(value, "all" | "related"))
    {
        "summary"
    } else if item
        .bm25_terms
        .as_ref()
        .is_some_and(|terms| !terms.is_empty())
    {
        "bm25_terms"
    } else {
        "query"
    }
}

pub(super) fn effective_item_query(item: &RagPlanItem, default_query: &str) -> String {
    if let Some(query) = item
        .query
        .as_deref()
        .filter(|value| !value.trim().is_empty())
    {
        return query.trim().to_string();
    }
    if let Some(terms) = item.bm25_terms.as_ref().filter(|terms| !terms.is_empty()) {
        return terms
            .iter()
            .map(|value| value.trim())
            .filter(|value| !value.is_empty())
            .collect::<Vec<_>>()
            .join(" ");
    }
    default_query.to_string()
}

pub(super) fn allocate_item_candidate_budgets_with_total(
    items: &[RagPlanItem],
    total_candidate_budget: usize,
) -> Vec<usize> {
    let active_indices = items
        .iter()
        .enumerate()
        .filter_map(|(index, item)| (item_payload_kind(item) != "summary").then_some(index))
        .collect::<Vec<_>>();
    if active_indices.is_empty() {
        return vec![0; items.len()];
    }

    let mut budgets = vec![0; items.len()];
    if active_indices.len() >= total_candidate_budget {
        for index in active_indices.into_iter().take(total_candidate_budget) {
            budgets[index] = 1;
        }
        return budgets;
    }

    for &index in &active_indices {
        budgets[index] = 1;
    }

    let remaining = total_candidate_budget - active_indices.len();
    if remaining == 0 {
        return budgets;
    }

    let mut weights = active_indices
        .iter()
        .map(|&index| items[index].priority.clamp(0.0, 1.0))
        .collect::<Vec<_>>();
    let total_weight: f32 = weights.iter().sum();
    if total_weight <= f32::EPSILON {
        weights.fill(1.0);
    }
    let normalized_total: f32 = weights.iter().sum();

    let mut remainders = Vec::with_capacity(active_indices.len());
    let mut assigned_extra = 0usize;
    for (&index, weight) in active_indices.iter().zip(weights.iter()) {
        let exact = if normalized_total <= f32::EPSILON {
            0.0
        } else {
            (*weight / normalized_total) * remaining as f32
        };
        let extra = exact.floor() as usize;
        budgets[index] += extra;
        assigned_extra += extra;
        remainders.push((index, exact - extra as f32));
    }

    remainders.sort_by(
        |(left_index, left_fraction), (right_index, right_fraction)| {
            right_fraction
                .partial_cmp(left_fraction)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| left_index.cmp(right_index))
        },
    );

    let leftover = remaining.saturating_sub(assigned_extra);
    for (index, _) in remainders.into_iter().take(leftover) {
        budgets[index] += 1;
    }

    budgets
}

#[cfg(test)]
pub(super) fn allocate_item_candidate_budgets(items: &[RagPlanItem]) -> Vec<usize> {
    allocate_item_candidate_budgets_with_total(items, super::TOTAL_CANDIDATE_BUDGET)
}

pub(super) fn request_doc_ids(request: &ChatRequest) -> Option<Vec<Uuid>> {
    (!request.doc_scope.is_empty()).then(|| {
        request
            .doc_scope
            .iter()
            .filter_map(|id| Uuid::parse_str(id).ok())
            .collect::<Vec<_>>()
    })
}

pub(super) fn build_item_trace_with_total(
    request: &ChatRequest,
    rag_plan: &contracts::chat::RagPlan,
    total_candidate_budget: usize,
) -> Vec<RagTraceItem> {
    let candidate_budgets =
        allocate_item_candidate_budgets_with_total(&rag_plan.items, total_candidate_budget);

    rag_plan
        .items
        .iter()
        .zip(candidate_budgets)
        .map(|(item, recall_budget)| {
            let payload_kind = item_payload_kind(item).to_string();
            let effective_query = effective_item_query(item, &request.query);
            RagTraceItem {
                priority: item.priority,
                payload_kind: payload_kind.clone(),
                query: item
                    .query
                    .clone()
                    .or_else(|| (payload_kind == "query").then_some(effective_query)),
                bm25_terms: item.bm25_terms.clone().unwrap_or_default(),
                summary: item.summary.clone(),
                recall_budget,
                bm25_k: if payload_kind == "bm25_terms" {
                    recall_budget
                } else {
                    0
                },
                dense_k: 0,
                rerank_budget: total_candidate_budget.min(FINAL_RERANK_BUDGET),
                source_count: 0,
                source_ids: Vec::new(),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime::TOTAL_CANDIDATE_BUDGET;
    use contracts::chat::{ChatRequest, RagPlan, RagPlanItem};

    fn make_request(query: &str) -> ChatRequest {
        ChatRequest {
            query: query.to_string(),
            workspace_id: None,
            session_id: None,
            agent_type: "rag".to_string(),
            capabilities: None,
            client_context: None,
            client_ip: None,
            source_type: None,
            source_token: None,
            doc_scope: Vec::new(),
            messages: Vec::new(),
            stream: false,
            debug: false,
            language: None,
            format_hint: None,
            attachments: Vec::new(),
            turnstile_token: None,
        }
    }

    #[test]
    fn candidate_budget_allocation_sums_to_total_budget() {
        let items = vec![
            RagPlanItem {
                priority: 0.7,
                query: Some("alpha".to_string()),
                bm25_terms: None,
                summary: None,
            },
            RagPlanItem {
                priority: 0.2,
                query: None,
                bm25_terms: Some(vec!["beta".to_string()]),
                summary: None,
            },
            RagPlanItem {
                priority: 0.1,
                query: None,
                bm25_terms: None,
                summary: Some("related".to_string()),
            },
        ];

        let budgets = allocate_item_candidate_budgets(&items);

        assert_eq!(budgets.len(), 3);
        assert_eq!(budgets[2], 0);
        assert_eq!(budgets[0] + budgets[1], TOTAL_CANDIDATE_BUDGET);
        assert!(budgets[0] > budgets[1]);
    }

    #[test]
    fn candidate_budget_allocation_falls_back_to_even_split_for_zero_weights() {
        let items = vec![
            RagPlanItem {
                priority: 0.0,
                query: Some("alpha".to_string()),
                bm25_terms: None,
                summary: None,
            },
            RagPlanItem {
                priority: 0.0,
                query: None,
                bm25_terms: Some(vec!["beta".to_string()]),
                summary: None,
            },
        ];

        let budgets = allocate_item_candidate_budgets(&items);

        assert_eq!(budgets[0] + budgets[1], TOTAL_CANDIDATE_BUDGET);
        assert!((budgets[0] as isize - budgets[1] as isize).abs() <= 1);
    }

    #[test]
    fn build_item_trace_reflects_bm25_and_summary_payloads() {
        let request = make_request("fallback query");
        let plan = RagPlan {
            plan_version: "rag-item-v2".to_string(),
            plan_confidence: 0.9,
            clarify_needed: false,
            clarify_message: String::new(),
            items: vec![
                RagPlanItem {
                    priority: 0.7,
                    query: None,
                    bm25_terms: Some(vec!["atlas".to_string(), "rollback".to_string()]),
                    summary: None,
                },
                RagPlanItem {
                    priority: 0.1,
                    query: None,
                    bm25_terms: None,
                    summary: Some("related".to_string()),
                },
            ],
        };

        let trace = build_item_trace_with_total(&request, &plan, TOTAL_CANDIDATE_BUDGET);

        assert_eq!(trace.len(), 2);
        assert_eq!(trace[0].payload_kind, "bm25_terms");
        assert_eq!(
            trace[0].bm25_terms,
            vec!["atlas".to_string(), "rollback".to_string()]
        );
        assert!(trace[0].bm25_k > 0);
        assert_eq!(trace[0].dense_k, 0);

        assert_eq!(trace[1].payload_kind, "summary");
        assert_eq!(trace[1].summary.as_deref(), Some("related"));
        assert_eq!(trace[1].recall_budget, 0);
        assert_eq!(trace[1].bm25_k, 0);
    }
}
