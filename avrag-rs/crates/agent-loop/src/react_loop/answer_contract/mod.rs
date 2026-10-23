//! Final-answer format gate plus the prose-path helpers.
//!
//! The synthesis answer *contracts* (JSON envelopes with a citations array) are
//! gone: `modes/*.yaml` never selected one, so the prose stream was always the
//! real path. What remains here is the format gate (`check_final_answer`), the
//! envelope peeler a model may still trigger by pasting JSON, and the citation
//! marker grammar consumers import from this module.

mod final_answer_rules;
mod parse;

pub use final_answer_rules::{
    FINAL_ANSWER_RULES, FinalAnswerRule, FinalAnswerViolation, check_final_answer,
    contains_executable_code_form, contains_host_observation_shell, contains_template_artifact,
    final_answer_contract_violation, is_code_only_answer,
};
pub use parse::extract_web_marker_indices_public;

use parse::{
    normalize_schema_version_value, normalize_synthesis_json_text, rewrite_legacy_web_markers,
    scrub_internal_answer_tokens,
};

/// C6: delegate to the shared stripper so every consumer sees the same fence
/// semantics (json_fence::strip_json_fence).
fn strip_json_fences(raw: &str) -> String {
    super::json_fence::strip_json_fence(raw)
}

/// Web-marker indices from `[[web:n]]` and legacy bare `[[n]]`.
pub fn extract_search_indices(answer: &str) -> Vec<u32> {
    let mut indices = Vec::new();
    let mut rest = answer;
    while let Some(start) = rest.find("[[") {
        let after = &rest[start + 2..];
        if let Some(end) = after.find("]]") {
            let inner = after[..end].trim();
            if inner.contains(',') {
                for part in inner.split(',') {
                    if let Ok(index) = part.trim().parse::<u32>() {
                        if !indices.contains(&index) {
                            indices.push(index);
                        }
                    }
                }
            } else if let Ok(index) = inner.parse::<u32>() {
                if !indices.contains(&index) {
                    indices.push(index);
                }
            }
            rest = &after[end + 2..];
        } else {
            break;
        }
    }
    indices
}

/// Peel synthesis JSON envelopes until only user prose remains.
pub fn ensure_user_visible_answer_text(raw: &str) -> String {
    let mut text = scrub_internal_answer_tokens(raw);
    // Peel nested / accidental envelope dumps (up to a few times).
    for _ in 0..4 {
        let trimmed = text.trim();
        if !trimmed.starts_with('{') {
            break;
        }
        match unwrap_synthesis_json_envelope(trimmed) {
            Some(inner) if inner.trim() != trimmed => {
                text = scrub_internal_answer_tokens(&inner);
            }
            _ => break,
        }
    }
    let text = rewrite_legacy_web_markers(&text);
    strip_model_source_wrappers(&text)
}

/// Remove model-invented source attribution shells like `[来源：…]` / `**[来源：…]**`.
/// Keeps inline `[[cite:]]` / `[[web:n]]` markers (rescued from inside wrappers).
pub fn strip_model_source_wrappers(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(found) = rest.find("[来源") {
        let mut start = found;
        if start >= 2 && rest.as_bytes()[start - 2] == b'*' && rest.as_bytes()[start - 1] == b'*' {
            start -= 2;
        }
        out.push_str(&rest[..start]);
        let after = &rest[start..];
        let Some(close) = after.find(']') else {
            if let Some(nl) = after.find('\n') {
                rest = &after[nl..];
            } else {
                rest = "";
            }
            continue;
        };
        let block = &after[..close + 1];
        // Rescue citation markers from inside the wrapper before dropping it.
        let rescued = extract_inline_markers_from(block);
        if !rescued.is_empty() {
            if !out.ends_with(|c: char| c.is_whitespace()) {
                out.push(' ');
            }
            out.push_str(&rescued);
            out.push(' ');
        }
        let mut end = close + 1;
        if after.get(end..end + 2) == Some("**") {
            end += 2;
        }
        rest = &after[end..];
    }
    out.push_str(rest);
    for empty in ["[来源： ]", "[来源: ]", "[来源：]", "[来源:]"] {
        out = out.replace(empty, "");
    }
    while out.contains("  ") {
        out = out.replace("  ", " ");
    }
    out
}

fn extract_inline_markers_from(block: &str) -> String {
    let mut parts = Vec::new();
    let mut rest = block;
    while let Some(start) = rest.find("[[") {
        let after = &rest[start + 2..];
        let Some(end) = after.find("]]") else {
            break;
        };
        let inner = after[..end].trim();
        if inner.starts_with("cite:")
            || inner.starts_with("image:")
            || inner.starts_with("web:")
            || inner.parse::<u32>().is_ok()
            || inner.contains(',')
        {
            parts.push(format!("[[{inner}]]"));
        }
        rest = &after[end + 2..];
    }
    parts.join(" ")
}

/// If a string is a leftover synthesis JSON envelope, return its `answer_text`.
pub fn unwrap_synthesis_json_envelope(raw: &str) -> Option<String> {
    let body = normalize_synthesis_json_text(&strip_json_fences(raw));
    let trimmed = body.trim();
    if !trimmed.starts_with('{') {
        return None;
    }
    let value: serde_json::Value = serde_json::from_str(trimmed).ok()?;
    let schema = value
        .get("schema_version")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let schema_norm = normalize_schema_version_value(schema);
    let looks_like_synthesis = schema_norm.contains("internal_answer")
        || schema_norm.contains("internal_search")
        || value.get("answer_text").is_some()
            && (value.get("citations").is_some() || value.get("coverage").is_some());
    if !looks_like_synthesis {
        return None;
    }
    let text = value.get("answer_text").and_then(|v| v.as_str())?;
    let t = scrub_internal_answer_tokens(text);
    if t.is_empty() {
        return None;
    }
    Some(rewrite_legacy_web_markers(&t))
}
