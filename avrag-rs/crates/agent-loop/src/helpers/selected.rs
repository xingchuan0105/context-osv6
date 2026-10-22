//! SELECTED alias hydration for the single-agent (and any) run path.
//!
//! Agents circle evidence with `SELECTED: #n` (sandbox bridge aliases).
//! Product citations still filter on `[[cite:chunk_id]]` (ADR-0008). This
//! module replays tool_results in bridge order to resolve `#n` → chunk_id
//! so `filter_citations_for_mode` can keep those chunks.
//!
//! Mirrors app-chat `orchestrator/selected.rs` (keep logic aligned).

use std::collections::HashSet;

use contracts::{ToolResult, ToolStatus};

/// Tools whose chunk lists participate in the `#1 #2 …` alias namespace.
///
/// SaC sandbox injects aliases only for lexical / grep (bridge method
/// names). Host tool_result names below are the capture tags for those paths
/// plus index/read_lines.
pub(crate) const ALIASED_TOOLS: &[&str] = &[
    "lexical_retrieval",
    "index_lookup",
    "doc_grep",
    "doc_read_lines",
    // doc_read's covered chunks carry real chunk_ids; they join the #n
    // stream so the read window is citable in Lead synthesis / SELECTED.
    "doc_read",
];

/// Parse `SELECTED:` / `SELECTED：` / `选择:` / `选择：` lines into alias
/// numbers (dedupe, order preserved). Only `#n` tokens count.
pub fn parse_selected_aliases(text: &str) -> Vec<u64> {
    let mut out: Vec<u64> = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        // Allow blockquote / list / markdown fence ticks before SELECTED
        // (models often write `SELECTED: #1, #2`).
        let line = trimmed
            .trim_start_matches(|c: char| c == '>' || c == '-' || c == '*' || c == '`' || c == '|')
            .trim_start();
        let line = line.trim_end_matches('`').trim_end();
        let Some(rest) = selected_line_body(line) else {
            continue;
        };
        for token in rest.split(|c: char| !(c.is_ascii_digit() || c == '#')) {
            let Some(digits) = token.strip_prefix('#') else {
                continue;
            };
            if digits.is_empty() || !digits.chars().all(|c| c.is_ascii_digit()) {
                continue;
            }
            if let Ok(n) = digits.parse::<u64>() {
                if !out.contains(&n) {
                    out.push(n);
                }
            }
        }
    }
    out
}

fn selected_line_body(line: &str) -> Option<&str> {
    for prefix in ["SELECTED", "选择"] {
        if let Some(rest) = line.strip_prefix(prefix) {
            let rest = rest.trim_start();
            let rest = rest.strip_prefix(':').or_else(|| rest.strip_prefix('：'))?;
            return Some(rest);
        }
    }
    None
}

/// Chunk ids in alias order: position `i` is `#{i+1}`.
pub fn alias_chunk_ids_in_order(tool_results: &[ToolResult]) -> Vec<String> {
    let mut out = Vec::new();
    for tr in tool_results {
        if tr.status != ToolStatus::Ok || !ALIASED_TOOLS.contains(&tr.tool.as_str()) {
            continue;
        }
        let Some(data) = tr.data.as_ref() else {
            continue;
        };
        // Aliased tools carry the hit list either as a top-level array or
        // under `chunks` (lexical wraps chunks with retrieval metadata).
        let list = data
            .as_array()
            .or_else(|| data.get("chunks").and_then(|v| v.as_array()));
        let Some(list) = list else {
            continue;
        };
        for item in list {
            let Some(chunk_id) = item.get("chunk_id").and_then(|v| v.as_str()) else {
                continue;
            };
            if chunk_id.is_empty() {
                continue;
            }
            out.push(chunk_id.to_string());
        }
    }
    out
}

/// Resolve SELECTED aliases in `answer` to chunk_ids via tool_results order.
pub fn resolve_selected_chunk_ids(answer: &str, tool_results: &[ToolResult]) -> Vec<String> {
    let aliases = parse_selected_aliases(answer);
    if aliases.is_empty() {
        return Vec::new();
    }
    let stream = alias_chunk_ids_in_order(tool_results);
    let mut out = Vec::new();
    for alias in aliases {
        let Some(id) = (alias as usize)
            .checked_sub(1)
            .and_then(|idx| stream.get(idx))
            .cloned()
        else {
            tracing::warn!(alias, "SELECTED alias did not resolve to a retrieved chunk");
            continue;
        };
        if !out.contains(&id) {
            out.push(id);
        }
    }
    out
}

/// Append synthetic `[[cite:id]]` markers for SELECTED-resolved chunks so
/// ADR-0008 filter keeps them without rewriting the user-visible answer.
pub fn answer_with_selected_cite_markers(answer: &str, tool_results: &[ToolResult]) -> String {
    let ids = resolve_selected_chunk_ids(answer, tool_results);
    if ids.is_empty() {
        return answer.to_string();
    }
    let mut out = answer.to_string();
    // Only append ids not already present as [[cite:…]]
    let existing = crate::cite_extract::extract_referenced_chunk_ids(answer);
    let mut appended = false;
    for id in ids {
        if existing.contains(&id) {
            continue;
        }
        if !appended {
            out.push('\n');
            appended = true;
        }
        out.push_str("[[cite:");
        out.push_str(&id);
        out.push_str("]]");
    }
    out
}

/// Canonicalize web markers to the double-bracket protocol form.
///
/// The product grammar is `[[web:n]]` (see `rag_core::runtime::markers`), but
/// models quote the evidence-pack alias verbatim instead: `web:18` bare, or
/// `（web:9）` in (full-width) parentheses, and occasionally `[web:n]`. Only the
/// double-bracket form reaches citation filtering, so any other spelling leaves
/// `citations` empty while the UI still has text that looks like a reference.
/// Normalizing here — the single choke point for the persisted/streamed answer —
/// keeps filtering, persistence and display on one form.
///
/// A bare `web:N` is only rewritten when `N` is an index this turn actually
/// exposes (`allowed`), so prose that happens to mention `web:…` is untouched.
/// Bracket and parenthesis spellings are explicit enough to rewrite as-is.
/// Idempotent: `[[web:N]]` in the input stays `[[web:N]]`.
fn normalize_web_markers(text: &str, allowed: &HashSet<u32>) -> String {
    // 1 = bracketed, 2 = parenthesized, 3 = bare alias.
    let re = regex::Regex::new(
        r"[\[［]{1,2}\s*web\s*[:：]\s*(\d+)\s*[\]］]{0,2}|[（(]\s*web\s*[:：]\s*(\d+)\s*[）)]?|web\s*[:：]\s*(\d+)",
    )
    .expect("web marker regex");
    re.replace_all(text, |caps: &regex::Captures| {
        let (digits, needs_allowed) = if let Some(m) = caps.get(1) {
            (m.as_str(), false)
        } else if let Some(m) = caps.get(2) {
            (m.as_str(), false)
        } else {
            (caps.get(3).map_or("", |m| m.as_str()), true)
        };
        let Ok(index) = digits.parse::<u32>() else {
            return caps[0].to_string();
        };
        if needs_allowed && !allowed.contains(&index) {
            return caps[0].to_string();
        }
        format!("[[web:{index}]]")
    })
    .into_owned()
}

/// Rewrite `(#n)` / `（#n）` alias groups to real markers.
///
/// Models write the doc alias style for web evidence too — `（#25, #9, #36）`
/// against the merged web index space — so a group resolves per number: a
/// bridge alias (`#n` → retrieved chunk id) first, then a web index. Numbers
/// that resolve to neither stay as prose, and a group with no resolution is
/// returned untouched.
///
/// Bare `#n` outside parentheses is left alone: it is too noisy in headings and
/// markdown anchors to rewrite safely.
fn rewrite_alias_groups(text: &str, stream: &[String], web_indices: &HashSet<u32>) -> String {
    let re = regex::Regex::new(r"[（(]\s*(#[0-9]+(?:[\s,、，]*#[0-9]+)*)\s*[）)]")
        .expect("alias group regex");
    re.replace_all(text, |caps: &regex::Captures| {
        let mut parts: Vec<String> = Vec::new();
        let mut any_resolved = false;
        for token in
            caps[1].split(|c: char| c == ',' || c == '、' || c == '，' || c.is_whitespace())
        {
            let Some(digits) = token.trim().strip_prefix('#') else {
                continue;
            };
            let Ok(n) = digits.parse::<u64>() else {
                continue;
            };
            if let Some(id) = (n as usize).checked_sub(1).and_then(|idx| stream.get(idx)) {
                parts.push(format!("[[cite:{id}]]"));
                any_resolved = true;
            } else if u32::try_from(n).is_ok_and(|index| web_indices.contains(&index)) {
                parts.push(format!("[[web:{n}]]"));
                any_resolved = true;
            } else {
                parts.push(format!("#{n}"));
            }
        }
        if any_resolved {
            parts.join("")
        } else {
            caps[0].to_string()
        }
    })
    .into_owned()
}

/// User-facing answer rewrite for the product UI:
/// 1. Map bridge aliases `(#n)` / `（#n）` → `[[cite:chunk_id]]` (frontend chips).
/// 2. Canonicalize web references (`web:n`, `（web:n）`, `[web:n]`) → `[[web:n]]`.
/// 3. Strip protocol lines `SELECTED: #n…` / `选择: …` (not user prose).
/// 4. If SELECTED listed aliases with no inline markers, append missing `[[cite:…]]`
///    so filter + trailing chips still work.
///
/// Call this for the **persisted / streamed** answer string; filtering may use
/// the same result (already contains `[[cite:]]`).
pub fn materialize_alias_citations_for_user(answer: &str, tool_results: &[ToolResult]) -> String {
    let stream = alias_chunk_ids_in_order(tool_results);
    let selected_ids = resolve_selected_chunk_ids(answer, tool_results);

    // Drop SELECTED / 选择 protocol lines (keep other content).
    let mut body = String::new();
    for line in answer.lines() {
        let trimmed = line.trim();
        let line_for_sel = trimmed
            .trim_start_matches(|c: char| c == '>' || c == '-' || c == '*' || c == '`' || c == '|')
            .trim_start();
        let line_for_sel = line_for_sel.trim_end_matches('`').trim_end();
        if selected_line_body(line_for_sel).is_some() {
            continue;
        }
        body.push_str(line);
        body.push('\n');
    }
    // Preserve no trailing newline if original had none.
    if !answer.ends_with('\n') && body.ends_with('\n') {
        body.pop();
    }

    // Web-only answers have no chunk aliases (empty `stream`), so this must run
    // before the early return below. `allowed` is exactly the index space the
    // search tool results expose, so bare aliases resolve to a real source.
    let web_indices: HashSet<u32> =
        super::citations::build_search_citations_from_tool_results(tool_results)
            .into_iter()
            .filter(|citation| citation.layer.as_deref() == Some("search"))
            .filter_map(|citation| u32::try_from(citation.citation_id).ok())
            .collect();
    // Web-only answers have no chunk aliases (`stream` is empty), so both marker
    // rewrites must run before any early return. `web_indices` is exactly the
    // index space the search tool results expose, so an alias resolves to a
    // real source instead of an invented one.
    let body = normalize_web_markers(&body, &web_indices);
    let mut out = rewrite_alias_groups(&body, &stream, &web_indices);

    // SELECTED-only (or partial inline): ensure every selected chunk is cited.
    if !selected_ids.is_empty() {
        let existing = crate::cite_extract::extract_referenced_chunk_ids(&out);
        let mut appended = false;
        for id in selected_ids {
            if existing.contains(&id) {
                continue;
            }
            if !appended {
                if !out.is_empty() && !out.ends_with('\n') {
                    out.push('\n');
                }
                appended = true;
            }
            out.push_str("[[cite:");
            out.push_str(&id);
            out.push_str("]]");
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tr(tool: &str, chunks: serde_json::Value) -> ToolResult {
        ToolResult {
            tool: tool.to_string(),
            version: "1.0".to_string(),
            status: ToolStatus::Ok,
            data: Some(chunks),
            trace: None,
        }
    }

    #[test]
    fn parse_selected_and_blockquote() {
        assert_eq!(parse_selected_aliases("SELECTED: #2, #5\nbody"), vec![2, 5]);
        assert_eq!(parse_selected_aliases("> SELECTED: #1（示例）"), vec![1]);
        assert_eq!(parse_selected_aliases("选择： #4、#6"), vec![4, 6]);
        assert_eq!(parse_selected_aliases("`SELECTED: #1, #2`"), vec![1, 2]);
    }

    #[test]
    fn resolve_aliases_in_order() {
        let results = vec![
            tr(
                "lexical_retrieval",
                serde_json::json!({"chunks": [
                    {"chunk_id": "c1", "text": "a"},
                    {"chunk_id": "c2", "text": "b"},
                ]}),
            ),
            tr(
                "doc_grep",
                serde_json::json!({"chunks": [{"chunk_id": "c3", "text": "g"}]}),
            ),
        ];
        assert_eq!(
            resolve_selected_chunk_ids("SELECTED: #3, #1", &results),
            vec!["c3".to_string(), "c1".to_string()]
        );
    }

    #[test]
    fn unlisted_tools_do_not_join_alias_namespace() {
        // Only ALIASED_TOOLS feed the #n namespace; other result shapes are
        // skipped even when they carry arrays.
        let with_catalog = vec![tr(
            "doc_metadata",
            serde_json::json!({"relations": [{"table_name": "t0"}]}),
        )];
        assert!(alias_chunk_ids_in_order(&with_catalog).is_empty());
    }

    #[test]
    fn filter_markers_append_without_duplicating() {
        let results = vec![tr(
            "lexical_retrieval",
            serde_json::json!([{"chunk_id": "c1", "text": "t"}]),
        )];
        let ans = "答案正文\nSELECTED: #1";
        let with = answer_with_selected_cite_markers(ans, &results);
        assert!(with.contains("[[cite:c1]]"));
        assert!(with.contains("SELECTED: #1"));
        // Already has cite — no duplicate append of same id
        let already = "x [[cite:c1]]\nSELECTED: #1";
        let with2 = answer_with_selected_cite_markers(already, &results);
        assert_eq!(with2.matches("[[cite:c1]]").count(), 1);
    }

    #[test]
    fn materialize_rewrites_paren_aliases_and_strips_selected() {
        let results = vec![tr(
            "lexical_retrieval",
            serde_json::json!({"chunks": [
                {"chunk_id": "c1", "text": "a"},
                {"chunk_id": "c2", "text": "b"},
                {"chunk_id": "c3", "text": "c"},
            ]}),
        )];
        let ans = "战略定位之一（#1）。\n痛点（#3）。\n\nSELECTED: #1, #3\n";
        let out = materialize_alias_citations_for_user(ans, &results);
        assert!(out.contains("[[cite:c1]]"), "{out}");
        assert!(out.contains("[[cite:c3]]"), "{out}");
        assert!(!out.contains("SELECTED"), "{out}");
        assert!(!out.contains("（#1）"), "{out}");
        assert!(!out.contains("(#3)"), "{out}");
        // halfwidth parens
        let ans2 = "x (#2)\nSELECTED: #2";
        let out2 = materialize_alias_citations_for_user(ans2, &results);
        assert!(out2.contains("[[cite:c2]]"));
        assert!(!out2.contains("SELECTED"));
    }

    fn web_index_set(indices: &[u32]) -> HashSet<u32> {
        indices.iter().copied().collect()
    }

    #[test]
    fn normalize_web_markers_canonicalizes_and_is_idempotent() {
        let allowed = web_index_set(&[3, 16]);
        assert_eq!(normalize_web_markers("[web:3]", &allowed), "[[web:3]]");
        assert_eq!(normalize_web_markers("[[web:3]]", &allowed), "[[web:3]]");
        assert_eq!(normalize_web_markers("[ web : 3 ]", &allowed), "[[web:3]]");
        assert_eq!(
            normalize_web_markers("[[web:16]][web:3]", &allowed),
            "[[web:16]][[web:3]]"
        );
        assert_eq!(
            normalize_web_markers("no markers here", &allowed),
            "no markers here"
        );
    }

    /// Production shape: models quote the evidence-pack alias directly —
    /// `web:18` bare or `（web:9）` in full-width parentheses — with no brackets
    /// at all. Those must become `[[web:n]]` or nothing resolves.
    #[test]
    fn normalize_web_markers_rewrites_bare_and_fullwidth_paren_aliases() {
        let allowed = web_index_set(&[9, 18, 35]);
        assert_eq!(
            normalize_web_markers("web:18 的概括", &allowed),
            "[[web:18]] 的概括"
        );
        assert_eq!(
            normalize_web_markers("（web:9）也一致", &allowed),
            "[[web:9]]也一致"
        );
        assert_eq!(normalize_web_markers("(web:35)", &allowed), "[[web:35]]");
    }

    /// An alias this turn never produced stays as prose — no invented citation.
    #[test]
    fn normalize_web_markers_leaves_unknown_bare_aliases_alone() {
        let allowed = web_index_set(&[18]);
        assert_eq!(
            normalize_web_markers("见 web:999 与 web:18", &allowed),
            "见 web:999 与 [[web:18]]"
        );
    }

    /// Production shape of a web answer: the model uses the doc alias style
    /// `（#25, #9, #36）`, and those numbers index the merged web results.
    #[test]
    fn alias_groups_resolve_to_web_indices_without_doc_chunks() {
        let web = web_index_set(&[9, 25, 36]);
        let out = rewrite_alias_groups("依据（#25, #9, #36）可知", &[], &web);
        assert_eq!(out, "依据[[web:25]][[web:9]][[web:36]]可知");
    }

    #[test]
    fn alias_groups_prefer_doc_chunks_then_fall_back_to_web() {
        let stream = vec!["c1".to_string()];
        let web = web_index_set(&[5]);
        assert_eq!(
            rewrite_alias_groups("（#1, #5）", &stream, &web),
            "[[cite:c1]][[web:5]]"
        );
    }

    #[test]
    fn alias_groups_leave_unresolved_numbers_alone() {
        let web = web_index_set(&[2]);
        assert_eq!(rewrite_alias_groups("（#99）", &[], &web), "（#99）");
        // Mixed group keeps the raw number for the part that resolved to nothing.
        assert_eq!(
            rewrite_alias_groups("（#2, #99）", &[], &web),
            "[[web:2]]#99"
        );
    }

    /// End-to-end: a web-only turn with doc-style aliases attaches sources.
    #[test]
    fn materialize_attaches_web_citations_for_doc_style_aliases() {
        let results = vec![tr(
            "web_search",
            serde_json::json!({
                "query_type": "web",
                "sub_queries": ["q"],
                "results": [
                    {"title": "T25", "url": "https://a.example", "snippet": "s", "citation_index": 25},
                    {"title": "T9", "url": "https://b.example", "snippet": "s", "citation_index": 9}
                ],
                "synthesized_answer": ""
            }),
        )];
        let out = materialize_alias_citations_for_user("依据（#25, #9）可知。", &results);
        assert_eq!(out, "依据[[web:25]][[web:9]]可知。");
    }

    /// Regression: a web-only answer has no doc aliases (empty stream), so the
    /// marker rewrite has to run before that early return — otherwise the answer
    /// keeps the single-bracket form, citation filtering finds no double-bracket
    /// marker, and the UI renders chips that resolve to nothing.
    #[test]
    fn materialize_canonicalizes_web_markers_without_doc_aliases() {
        let out = materialize_alias_citations_for_user("事实[web:16]与[web:3]。", &[]);
        assert_eq!(out, "事实[[web:16]]与[[web:3]]。");
    }

    /// End-to-end shape of the production answer: the alias space comes from
    /// the merged `web_search` tool result, so bare aliases resolve to sources.
    #[test]
    fn materialize_resolves_bare_web_aliases_against_tool_results() {
        let results = vec![tr(
            "web_search",
            serde_json::json!({
                "query_type": "web",
                "sub_queries": ["q"],
                "results": [
                    {"title": "T18", "url": "https://a.example", "snippet": "s", "citation_index": 18},
                    {"title": "T9", "url": "https://b.example", "snippet": "s", "citation_index": 9}
                ],
                "synthesized_answer": ""
            }),
        )];
        let out = materialize_alias_citations_for_user(
            "web:18 的概括很精准，（web:9）也一致。",
            &results,
        );
        assert!(out.contains("[[web:18]]"), "{out}");
        assert!(out.contains("[[web:9]]"), "{out}");
        assert!(!out.contains("web:18 "), "{out}");
    }
}
