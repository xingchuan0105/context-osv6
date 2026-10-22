use contracts::chat::{Citation, DegradeReason, DegradeTraceItem};
use contracts::{ToolResult, ToolStatus};

use super::retrieval::{chunk_text_field, tool_result_chunk_items};

/// §3.5: project verbatim-attested ledger notes onto the persisted citation
/// surface. A note's eid resolves to the registered op entry; the entry's
/// serialized content carries the chunk anchors (`chunks[].chunk_id`,
/// `source_locator`) and doc ids the note was attested against.
///
/// Merge rule: a note whose chunk is already cited overwrites that citation's
/// preview/content with the attested quote (the verbatim span is the durable
/// provenance); a note on an otherwise uncited chunk appends a citation.
/// Notes that resolve to no chunk anchor are dropped — an unresolvable
/// citation cannot be rendered or referenced downstream.
pub fn apply_ledger_citations(
    citations: &mut Vec<Citation>,
    ledger: &avrag_rag_core::runtime::evidence::EvidenceLedger,
) {
    let mut next_id = citations.iter().map(|c| c.citation_id).max().unwrap_or(0) + 1;
    for note in &ledger.notes {
        let Some(entry) = ledger.ledger.iter().find(|e| e.eid == note.eid) else {
            continue;
        };
        let content = serde_json::from_str::<serde_json::Value>(&entry.content).ok();
        let chunk_id = content.as_ref().and_then(first_chunk_anchor);
        let source_locator = content
            .as_ref()
            .and_then(|c| c.get("source_locator"))
            .cloned();
        let doc_id = content
            .as_ref()
            .and_then(|c| c.get("doc_id"))
            .and_then(|v| v.as_str())
            .map(str::to_owned)
            .or_else(|| entry.doc_ids.first().cloned())
            .unwrap_or_default();
        let page = source_locator
            .as_ref()
            .and_then(|l| l.get("page"))
            .and_then(|v| v.as_u64())
            .map(|p| p as usize);

        if let Some(chunk_id) = chunk_id.as_deref()
            && let Some(existing) = citations
                .iter_mut()
                .find(|c| c.chunk_id.as_deref() == Some(chunk_id))
        {
            existing.preview = Some(note.quote.chars().take(200).collect());
            existing.content = Some(note.quote.clone());
            if source_locator.is_some() {
                existing.source_locator = source_locator;
            }
            if page.is_some() {
                existing.page = page;
            }
            continue;
        }
        let Some(chunk_id) = chunk_id else {
            continue;
        };
        let doc_id = if doc_id.is_empty() {
            chunk_id.clone()
        } else {
            doc_id
        };
        citations.push(Citation {
            source_scope: None,
            citation_status: None,
            citation_id: next_id,
            doc_id: doc_id.clone(),
            chunk_id: Some(chunk_id.clone()),
            page,
            doc_name: doc_id,
            preview: Some(note.quote.chars().take(200).collect()),
            content: Some(note.quote.clone()),
            score: 1.0,
            layer: Some(entry.op.clone()),
            chunk_type: Some("text".to_string()),
            asset_id: None,
            caption: None,
            image_url: None,
            parser_backend: None,
            source_locator,
            parse_run_id: None,
        });
        next_id += 1;
    }
}

/// First `chunk_id` in a serialized op payload — `chunks[]` (read/grep),
/// `candidates[]` (route), or a bare `chunk_id` field.
fn first_chunk_anchor(content: &serde_json::Value) -> Option<String> {
    for key in ["chunks", "candidates", "items"] {
        if let Some(id) = content
            .get(key)
            .and_then(|v| v.as_array())
            .and_then(|a| a.first())
            .and_then(|item| item.get("chunk_id"))
            .and_then(|v| v.as_str())
            .filter(|id| !id.is_empty())
        {
            return Some(id.to_string());
        }
    }
    content
        .get("chunk_id")
        .and_then(|v| v.as_str())
        .filter(|id| !id.is_empty())
        .map(str::to_owned)
}

pub fn build_citations_from_tool_results(tool_results: &[ToolResult]) -> Vec<Citation> {
    let mut citations = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let mut next_id: i64 = 1;

    for result in tool_results {
        if result.status != ToolStatus::Ok {
            continue;
        }
        let Some(items) = result.data.as_ref().and_then(tool_result_chunk_items) else {
            continue;
        };
        for item in items {
            let Some(chunk_id) = item
                .get("chunk_id")
                .and_then(|v| v.as_str())
                .map(str::to_owned)
                .filter(|id| !id.is_empty())
            else {
                continue;
            };
            if !seen.insert(chunk_id.clone()) {
                continue;
            }
            let mut doc_id = item
                .get("doc_id")
                .and_then(|v| v.as_str())
                .map(str::to_owned)
                .unwrap_or_default();
            // doc_read 的 chunk 项不带 doc_id——真文档 id 在工具结果顶层
            // `data.doc_id`；两层都空才退回 chunk_id 保证 chip 可解析。
            if doc_id.is_empty() {
                doc_id = result
                    .data
                    .as_ref()
                    .and_then(|data| data.get("doc_id"))
                    .and_then(|v| v.as_str())
                    .map(str::to_owned)
                    .unwrap_or_else(|| chunk_id.clone());
            }
            let mut text = chunk_text_field(item).unwrap_or_default();
            // doc_read 的 chunks[] 带正文坐标不带正文——从窗口载荷按
            // (body_offset - data.offset, len) 切片取可读摘录。
            if text.is_empty()
                && let Some(data) = result.data.as_ref()
                && let Some(body) = data.get("text").and_then(|v| v.as_str())
            {
                let base = data.get("offset").and_then(|v| v.as_i64()).unwrap_or(0);
                let start = item.get("offset").and_then(|v| v.as_i64()).unwrap_or(0) - base;
                if start >= 0 {
                    let take = item.get("len").and_then(|v| v.as_i64()).unwrap_or(0);
                    text = body
                        .chars()
                        .skip(start as usize)
                        .take(take.max(0) as usize)
                        .collect();
                }
            }
            // doc_grep: `total_hits` 是运行时统计(命中行数),不在 chunk 原文里;
            // 附加到 content 前缀使 judge 可核对计数类 claim(2026-08-01 q079 回归)。
            if result.tool == "doc_grep"
                && let Some(data) = result.data.as_ref()
                && let Some(total_hits) = data.get("total_hits").and_then(|v| v.as_u64())
            {
                let truncated = data
                    .get("truncated")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                text = format!("[grep total_hits={total_hits}, truncated={truncated}]\n{text}");
            }
            let page = item
                .get("page")
                .and_then(|v| v.as_i64())
                .or_else(|| {
                    item.get("source_locator")
                        .and_then(|l| l.get("page"))
                        .and_then(|v| v.as_i64())
                })
                .map(|p| p as usize);
            let score = item.get("score").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;

            citations.push(Citation {
                source_scope: None,
                citation_status: None,
                citation_id: next_id,
                doc_id: doc_id.clone(),
                chunk_id: Some(chunk_id),
                page,
                doc_name: doc_id,
                preview: Some(text.chars().take(200).collect()),
                content: Some(text),
                score,
                layer: Some(result.tool.clone()),
                chunk_type: Some("text".to_string()),
                asset_id: None,
                caption: None,
                image_url: None,
                parser_backend: None,
                source_locator: item.get("source_locator").cloned(),
                parse_run_id: None,
            });
            next_id += 1;
        }
    }
    citations
}

pub fn build_search_citations_from_tool_results(tool_results: &[ToolResult]) -> Vec<Citation> {
    let mut citations = Vec::new();
    let mut next_id: i64 = 1;

    for result in tool_results {
        if result.tool != "web_search" || result.status != ToolStatus::Ok {
            continue;
        }
        let Some(data) = result.data.as_ref() else {
            continue;
        };
        let Ok(response) = serde_json::from_value::<avrag_search::SearchResponse>(data.clone())
        else {
            continue;
        };
        for search_result in response.results {
            let citation_id = search_result
                .citation_index
                .map(|index| index as i64)
                .unwrap_or(next_id);
            citations.push(Citation {
                source_scope: None,
                citation_status: None,
                citation_id,
                doc_id: search_result.url.clone(),
                chunk_id: None,
                page: None,
                doc_name: search_result.title.clone(),
                preview: Some(search_result.snippet.chars().take(200).collect()),
                content: Some(search_result.snippet.clone()),
                score: 1.0,
                layer: Some("search".to_string()),
                chunk_type: Some("web".to_string()),
                asset_id: None,
                caption: None,
                image_url: None,
                parser_backend: None,
                source_locator: Some(serde_json::json!({
                    "url": search_result.url,
                    "title": search_result.title,
                })),
                parse_run_id: None,
            });
            next_id = citation_id + 1;
        }
    }
    citations
}

pub fn build_all_citations_from_tool_results(tool_results: &[ToolResult]) -> Vec<Citation> {
    let mut citations = build_citations_from_tool_results(tool_results);
    let search_citations = build_search_citations_from_tool_results(tool_results);
    // Preserve search observation indices (1..N) for [[n]] markers — do not renumber.
    citations.extend(search_citations);
    citations
}

/// Filter citations to those explicitly referenced in the answer.
/// RAG: `[[cite:CHUNK_ID]]`; Search: `[[n]]`; no markers → empty (ADR-0008).
pub fn filter_citations_by_answer_references(
    answer: &str,
    citations: Vec<Citation>,
) -> Vec<Citation> {
    filter_citations_for_mode("rag", answer, citations)
}

pub fn filter_citations_for_mode(
    mode_id: &str,
    answer: &str,
    citations: Vec<Citation>,
) -> Vec<Citation> {
    if citations.is_empty() {
        return citations;
    }

    // Prefer [[web:n]] (+ legacy bare [[n]]) for web; [[cite:id]] for docs.
    let web_indices = extract_web_citation_indices(answer);
    let cited_chunk_ids = crate::cite_extract::extract_referenced_chunk_ids(answer);

    if mode_id == "search" {
        if web_indices.is_empty() {
            return Vec::new();
        }
        return citations
            .into_iter()
            .filter(|citation| {
                citation.layer.as_deref() == Some("search")
                    && web_indices.contains(&citation.citation_id)
            })
            .collect();
    }

    // chat / rag / dual (product dual uses AgentKind::Rag → mode_id "rag"):
    // keep both doc chunk cites and web indices. Never drop web when only [[web:n]] is used.
    let mut docs: Vec<Citation> = citations
        .iter()
        .filter(|citation| {
            citation.layer.as_deref() != Some("search")
                && citation
                    .chunk_id
                    .as_ref()
                    .is_some_and(|id| cited_chunk_ids.contains(id))
        })
        .cloned()
        .collect();
    // Stable renumber only for doc citations (frontend resolves docs by chunk_id).
    for (index, citation) in docs.iter_mut().enumerate() {
        citation.citation_id = (index + 1) as i64;
    }

    let mut webs: Vec<Citation> = citations
        .into_iter()
        .filter(|citation| {
            citation.layer.as_deref() == Some("search")
                && web_indices.contains(&citation.citation_id)
        })
        .collect();
    // Keep original search observation indices so [[web:n]] continues to resolve.

    docs.append(&mut webs);
    docs
}

fn extract_web_citation_indices(answer: &str) -> std::collections::HashSet<i64> {
    // [[web:n]] + legacy bare [[n]] / [[1, 2]]
    let mut set: std::collections::HashSet<i64> =
        crate::react_loop::answer_contract::extract_web_marker_indices_public(answer)
            .into_iter()
            .map(|index| index as i64)
            .collect();
    for index in crate::react_loop::answer_contract::extract_search_indices(answer) {
        set.insert(index as i64);
    }
    set
}

/// §3.5 run-local ledger gates: `note`/`answer`/`ledger` failures are
/// model-correctable validation rejections, not capability unavailability —
/// they never belong in the degrade trace. `stage_document` is a real write
/// port, so its failures stay.
const RUN_LOCAL_GATE_TOOLS: &[&str] = &["note", "answer", "ledger"];

pub fn degrade_trace_from_tool_results(tool_results: &[ToolResult]) -> Vec<DegradeTraceItem> {
    let mut trace = Vec::new();
    for result in tool_results {
        if RUN_LOCAL_GATE_TOOLS.contains(&result.tool.as_str()) {
            continue;
        }
        if let Some(tool_trace) = result.trace.as_ref()
            && let Some(reason) = tool_trace.degrade_reason.as_ref()
        {
            trace.push(DegradeTraceItem {
                stage: result.tool.clone(),
                reason: parse_tool_degrade_reason(reason),
                impact: format!("{} degraded", result.tool),
            });
        }
        if result.status != ToolStatus::Ok {
            trace.push(DegradeTraceItem {
                stage: result.tool.clone(),
                reason: DegradeReason::ToolUnavailable,
                impact: format!("{} unavailable", result.tool),
            });
        }
    }
    trace
}

fn parse_tool_degrade_reason(raw: &str) -> DegradeReason {
    for part in raw
        .split(';')
        .map(str::trim)
        .filter(|part| !part.is_empty())
    {
        let parsed = DegradeReason::from_str(part);
        if part == parsed.as_str() {
            return parsed;
        }
    }
    DegradeReason::from_str(raw.trim())
}

#[cfg(test)]
mod tests {
    use super::*;
    use avrag_rag_core::runtime::evidence::EvidenceLedger;
    use contracts::ToolResult;

    fn tr(tool: &str, status: ToolStatus, data: Option<serde_json::Value>) -> ToolResult {
        ToolResult {
            tool: tool.to_string(),
            version: "1.0".to_string(),
            status,
            data,
            trace: None,
        }
    }

    fn ledger_with_read_note() -> EvidenceLedger {
        let mut ledger = EvidenceLedger::default();
        let read_output = serde_json::json!({
            "doc_id": "d1",
            "offset": 0,
            "char_len": 60,
            "text": "Oliver Mtukudzi was a Zimbabwean musician whose career spanned decades.",
            "source_locator": {"page": 2},
            "chunks": [{"chunk_id": "ck1", "offset": 0, "len": 60}]
        });
        let eid = ledger.register(
            "read",
            &serde_json::json!({"doc_id": "d1", "offset": 0, "len": 60}),
            vec!["d1".to_string()],
            serde_json::to_string(&read_output).unwrap(),
        );
        let out = ledger.note(
            &eid,
            "Oliver Mtukudzi was a Zimbabwean musician whose career spanned",
            "mtukudzi nationality",
        );
        assert!(out.starts_with("ok"), "{out}");
        ledger
    }

    #[test]
    fn ledger_note_appends_citation_with_attested_quote() {
        let ledger = ledger_with_read_note();
        let mut citations = Vec::new();
        apply_ledger_citations(&mut citations, &ledger);
        assert_eq!(citations.len(), 1);
        let c = &citations[0];
        assert_eq!(c.chunk_id.as_deref(), Some("ck1"));
        assert_eq!(c.doc_id, "d1");
        assert_eq!(
            c.content.as_deref(),
            Some("Oliver Mtukudzi was a Zimbabwean musician whose career spanned")
        );
        assert_eq!(c.page, Some(2));
        assert_eq!(c.source_locator, Some(serde_json::json!({"page": 2})));
    }

    #[test]
    fn ledger_note_overwrites_captured_chunk_preview() {
        let ledger = ledger_with_read_note();
        let results = vec![tr(
            "doc_read",
            ToolStatus::Ok,
            Some(serde_json::json!([
                {"chunk_id": "ck1", "doc_id": "d1", "text": "raw blob", "score": 0.5}
            ])),
        )];
        let mut citations = build_all_citations_from_tool_results(&results);
        apply_ledger_citations(&mut citations, &ledger);
        assert_eq!(citations.len(), 1);
        assert_eq!(
            citations[0].content.as_deref(),
            Some("Oliver Mtukudzi was a Zimbabwean musician whose career spanned")
        );
        assert_eq!(citations[0].page, Some(2));
    }

    #[test]
    fn doc_read_chunks_inherit_result_level_doc_id() {
        // doc_read 的 chunks[] 只有 chunk_id；文档 id 在结果顶层 data.doc_id。
        // 继承它，前端才能把引用解析到真文档（打开资料预览/显示文件名）。
        let results = vec![tr(
            "doc_read",
            ToolStatus::Ok,
            Some(serde_json::json!({
                "doc_id": "d-real",
                "offset": 10,
                "text": "AAAAABBBBBCCCCC",
                "chunks": [{"chunk_id": "ck1", "offset": 15, "len": 5, "source_locator": {"page": 3}}]
            })),
        )];
        let citations = build_citations_from_tool_results(&results);
        assert_eq!(citations.len(), 1);
        assert_eq!(citations[0].doc_id, "d-real");
        assert_eq!(citations[0].chunk_id.as_deref(), Some("ck1"));
        // 正文坐标切片：(15-10)=5 起 5 字符 → "BBBBB"；页位从 source_locator 透传。
        assert_eq!(citations[0].preview.as_deref(), Some("BBBBB"));
        assert_eq!(citations[0].page, Some(3));
    }

    #[test]
    fn test_build_citations_dedupes_by_chunk_id() {
        let results = vec![tr(
            "lexical_retrieval",
            ToolStatus::Ok,
            Some(serde_json::json!([
                {"chunk_id": "c1", "doc_id": "d1", "text": "text1", "score": 0.8},
                {"chunk_id": "c1", "doc_id": "d1", "text": "text1", "score": 0.8}
            ])),
        )];
        let citations = build_citations_from_tool_results(&results);
        assert_eq!(citations.len(), 1);
        assert_eq!(citations[0].citation_id, 1);
    }

    #[test]
    fn doc_grep_citations_carry_total_hits_prefix() {
        // total_hits 是运行时统计,不在 chunk 原文——附加到 content 前缀,
        // judge 才能核对计数类 claim(q079 回归)。
        let results = vec![tr(
            "doc_grep",
            ToolStatus::Ok,
            Some(serde_json::json!({
                "total_hits": 81,
                "truncated": false,
                "hits": [{"chunk_id": "c1", "text": "概念阶段行"}],
                "chunks": [{"chunk_id": "c1", "doc_id": "d1", "text": "活动清单..."}],
            })),
        )];
        let citations = build_citations_from_tool_results(&results);
        assert_eq!(citations.len(), 1);
        let content = citations[0].content.as_deref().unwrap();
        assert!(
            content.starts_with("[grep total_hits=81, truncated=false]"),
            "content: {content}"
        );
        // 非 grep 工具不受影响
        let lex = vec![tr(
            "lexical_retrieval",
            ToolStatus::Ok,
            Some(serde_json::json!([{"chunk_id": "c2", "text": "x"}])),
        )];
        let c2 = build_citations_from_tool_results(&lex);
        assert_eq!(c2[0].content.as_deref(), Some("x"));
    }

    fn sample_citation(id: i64, chunk_id: &str) -> Citation {
        Citation {
            citation_id: id,
            source_scope: None,
            citation_status: None,
            doc_id: "doc-1".to_string(),
            chunk_id: Some(chunk_id.to_string()),
            page: None,
            doc_name: "doc-1".to_string(),
            preview: Some("preview".to_string()),
            content: Some("content".to_string()),
            score: 1.0,
            layer: Some("lexical_retrieval".to_string()),
            chunk_type: Some("text".to_string()),
            asset_id: None,
            caption: None,
            image_url: None,
            parser_backend: None,
            source_locator: None,
            parse_run_id: None,
        }
    }

    #[test]
    fn filter_citations_keeps_only_referenced_chunk_ids() {
        let citations = vec![sample_citation(1, "chunk-a"), sample_citation(2, "chunk-b")];
        let filtered = filter_citations_by_answer_references("Answer [[cite:chunk-a]]", citations);
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].citation_id, 1);
        assert_eq!(filtered[0].chunk_id.as_deref(), Some("chunk-a"));
    }

    #[test]
    fn filter_citations_returns_empty_when_answer_has_no_markers_and_no_evidence_layer() {
        let citations = vec![sample_citation(1, "chunk-a")];
        let filtered =
            filter_citations_for_mode("chat", "Answer without explicit cite markers", citations);
        assert!(filtered.is_empty());
    }

    #[test]
    fn filter_citations_strict_empty_when_rag_markers_missing() {
        let citations = vec![sample_citation(1, "chunk-a")];
        let filtered =
            filter_citations_for_mode("rag", "Answer without explicit cite markers", citations);
        assert!(filtered.is_empty());
    }

    fn sample_search_citation(id: i64, url: &str) -> Citation {
        Citation {
            citation_id: id,
            source_scope: None,
            citation_status: None,
            doc_id: url.to_string(),
            chunk_id: None,
            page: None,
            doc_name: "title".to_string(),
            preview: Some("snippet".to_string()),
            content: Some("snippet".to_string()),
            score: 1.0,
            layer: Some("search".to_string()),
            chunk_type: Some("web".to_string()),
            asset_id: None,
            caption: None,
            image_url: None,
            parser_backend: None,
            source_locator: None,
            parse_run_id: None,
        }
    }

    #[test]
    fn no_marker_returns_empty_citations() {
        let citations = vec![sample_search_citation(1, "https://a.example")];
        let filtered = filter_citations_for_mode("search", "Answer without markers", citations);
        assert!(filtered.is_empty());
    }

    #[test]
    fn search_filter_keeps_observation_index_two() {
        let citations = vec![
            sample_search_citation(1, "https://a.example"),
            sample_search_citation(2, "https://b.example"),
            sample_search_citation(3, "https://c.example"),
        ];
        let filtered = filter_citations_for_mode("search", "Answer [[2]] here", citations);
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].citation_id, 2);
        assert_eq!(filtered[0].doc_id, "https://b.example");
    }

    /// Regression: models drift to the single-bracket `[web:n]` form. The
    /// materializer canonicalizes it before filtering, so the search lane still
    /// attaches sources — previously the answer kept `[web:n]`, filtering found
    /// no double-bracket marker, and citations came back empty while the UI
    /// still drew chips pointing at nothing.
    #[test]
    fn single_bracket_web_markers_survive_materialize_then_filter() {
        let citations = vec![
            sample_search_citation(1, "https://a.example"),
            sample_search_citation(16, "https://p.example"),
        ];
        let user_answer =
            crate::helpers::materialize_alias_citations_for_user("本体是形式化规范[web:16]。", &[]);
        assert!(user_answer.contains("[[web:16]]"), "{user_answer}");
        let filtered = filter_citations_for_mode("search", &user_answer, citations);
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].doc_id, "https://p.example");
    }

    #[test]
    fn search_filter_expands_combined_index_marker() {
        let citations = vec![
            sample_search_citation(1, "https://a.example"),
            sample_search_citation(2, "https://b.example"),
        ];
        let filtered = filter_citations_for_mode("search", "Refs [[1, 2]]", citations);
        assert_eq!(filtered.len(), 2);
        assert_eq!(filtered[0].doc_id, "https://a.example");
        assert_eq!(filtered[1].doc_id, "https://b.example");
    }

    #[test]
    fn build_all_preserves_search_citation_indices() {
        let results = vec![tr(
            "web_search",
            ToolStatus::Ok,
            Some(serde_json::json!({
                "query_type": "web",
                "sub_queries": ["q"],
                "synthesized_answer": "",
                "results": [
                    {"url": "https://a.example", "title": "A", "snippet": "a", "citation_index": 1},
                    {"url": "https://b.example", "title": "B", "snippet": "b", "citation_index": 2}
                ]
            })),
        )];
        let citations = build_all_citations_from_tool_results(&results);
        let search: Vec<_> = citations
            .iter()
            .filter(|c| c.layer.as_deref() == Some("search"))
            .collect();
        assert_eq!(search.len(), 2);
        assert_eq!(search[0].citation_id, 1);
        assert_eq!(search[1].citation_id, 2);
    }

    #[test]
    fn rag_mode_keeps_web_markers_even_without_doc_cites() {
        let citations = vec![
            sample_citation(1, "chunk-a"),
            sample_search_citation(4, "https://g.example"),
            sample_search_citation(2, "https://b.example"),
        ];
        let filtered = filter_citations_for_mode(
            "rag",
            "Best practice [[web:4]] and also [[web:2]]",
            citations,
        );
        assert_eq!(filtered.len(), 2);
        assert!(
            filtered
                .iter()
                .all(|c| c.layer.as_deref() == Some("search"))
        );
        assert_eq!(filtered[0].citation_id, 4);
        assert_eq!(filtered[1].citation_id, 2);
        assert_eq!(filtered[0].doc_id, "https://g.example");
    }

    #[test]
    fn mixed_rag_and_search_keeps_search_observation_indices() {
        let results = vec![
            tr(
                "lexical_retrieval",
                ToolStatus::Ok,
                Some(serde_json::json!([
                    {"chunk_id": "c1", "doc_id": "d1", "text": "t", "score": 0.9}
                ])),
            ),
            tr(
                "web_search",
                ToolStatus::Ok,
                Some(serde_json::json!({
                    "query_type": "web",
                    "sub_queries": ["q"],
                    "synthesized_answer": "",
                    "results": [
                        {"url": "https://a.example", "title": "A", "snippet": "a", "citation_index": 1}
                    ]
                })),
            ),
        ];
        let citations = build_all_citations_from_tool_results(&results);
        let search = citations
            .iter()
            .find(|c| c.layer.as_deref() == Some("search"))
            .expect("search citation");
        assert_eq!(search.citation_id, 1);
        let filtered = filter_citations_for_mode("search", "Web [[1]]", citations);
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].doc_id, "https://a.example");
    }
}
