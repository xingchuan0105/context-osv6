//! Marker grammar and JSON-envelope normalization for the prose answer path.
//!
//! The structured synthesis contracts (internal_answer_v1 /
//! internal_search_answer_v1 / internal_answer_unified_v1) are deleted - no
//! mode ever enabled them. What survives is what the prose path needs: peeling a
//! JSON envelope a model might still emit, scrubbing internal salvage tokens, and
//! the citation-marker grammar re-exported to `helpers::citations`.

/// Normalize mangled model JSON keys/values (e.g. schemaversion -> schema_version).
pub(crate) fn normalize_synthesis_json_text(body: &str) -> String {
    let Ok(mut value) = serde_json::from_str::<serde_json::Value>(body) else {
        return body.to_string();
    };
    normalize_json_value_keys(&mut value);
    serde_json::to_string(&value).unwrap_or_else(|_| body.to_string())
}

fn normalize_json_value_keys(value: &mut serde_json::Value) {
    match value {
        serde_json::Value::Object(map) => {
            let keys: Vec<String> = map.keys().cloned().collect();
            let mut remapped = serde_json::Map::new();
            for k in keys {
                if let Some(mut v) = map.remove(&k) {
                    normalize_json_value_keys(&mut v);
                    let nk = normalize_synthesis_key(&k);
                    if nk == "schema_version" {
                        if let Some(s) = v.as_str() {
                            v = serde_json::Value::String(normalize_schema_version_value(s));
                        }
                    }
                    remapped.insert(nk, v);
                }
            }
            *map = remapped;
        }
        serde_json::Value::Array(arr) => {
            for v in arr {
                normalize_json_value_keys(v);
            }
        }
        _ => {}
    }
}

fn normalize_synthesis_key(key: &str) -> String {
    match key {
        "schemaversion" | "schemaVersion" | "schema_version" => "schema_version".into(),
        "answertext" | "answerText" | "answer_text" => "answer_text".into(),
        "chunkid" | "chunkId" | "chunk_id" => "chunk_id".into(),
        "refusalreason" | "refusalReason" | "refusal_reason" => "refusal_reason".into(),
        other => other.to_string(),
    }
}

pub(crate) fn normalize_schema_version_value(s: &str) -> String {
    let compact: String = s
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect::<String>()
        .to_ascii_lowercase();
    match compact.as_str() {
        "internalanswerunifiedv1" | "internalhybridanswerv1" => "internal_answer_unified_v1".into(),
        "internalanswerv1" => "internal_answer_v1".into(),
        "internalsearchanswerv1" => "internal_search_answer_v1".into(),
        _ => s.to_string(),
    }
}

/// Web-marker indices from `[[web:n]]` and legacy bare `[[n]]`.
pub fn extract_web_marker_indices_public(text: &str) -> Vec<u32> {
    avrag_rag_core::runtime::markers::extract_web_indices(text)
}

/// Rewrite legacy bare `[[n]]` web markers to `[[web:n]]` (leave [[cite:]] alone).
pub(crate) fn rewrite_legacy_web_markers(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find("[[") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        let Some(end) = after.find("]]") else {
            out.push_str(&rest[start..]);
            break;
        };
        let inner = after[..end].trim();
        if inner.starts_with("cite:") || inner.starts_with("image:") || inner.starts_with("web:") {
            out.push_str(&format!("[[{inner}]]"));
        } else if let Ok(n) = inner.parse::<u32>() {
            out.push_str(&format!("[[web:{n}]]"));
        } else {
            out.push_str(&format!("[[{inner}]]"));
        }
        rest = &after[end + 2..];
    }
    out.push_str(rest);
    out
}

/// Strip internal salvage tokens models sometimes append into answer_text.
pub(crate) fn scrub_internal_answer_tokens(text: &str) -> String {
    let mut t = text.to_string();
    for junk in [
        "EVIDENCEINSUFFICIENTFALLBACK",
        "EVIDENCE_INSUFFICIENT_FALLBACK",
        "PARTIAL_EVIDENCE_INSUFFICIENT",
    ] {
        t = t.replace(junk, "");
    }
    t.trim().to_string()
}
