//! Codegen sandbox observation bridge — aligns with `iteration_codegen.rs`.

use contracts::{ToolResult, ToolStatus};

/// Parse sandbox stdout JSON into retrieval items for citation building.
///
/// Codegen observations use `content`; native tools use `text`. Both are normalized to `text`.
pub fn tool_result_from_code_execution_observation(observation: &str) -> Option<ToolResult> {
    let items = parse_retrieval_items_from_code_execution(observation)?;
    if items.is_empty() {
        return None;
    }
    Some(ToolResult {
        tool: "lexical_retrieval".to_string(),
        version: "1.0".to_string(),
        status: ToolStatus::Ok,
        data: Some(serde_json::Value::Array(items)),
        trace: None,
    })
}

fn parse_retrieval_items_from_code_execution(observation: &str) -> Option<Vec<serde_json::Value>> {
    let mut items = Vec::new();
    for segment in observation.split("[block ") {
        let Some(stdout_part) = segment.split_once("stdout:") else {
            continue;
        };
        let after_stdout = stdout_part.1;
        let stdout = after_stdout
            .split_once("stderr:")
            .map(|(stdout, _)| stdout)
            .unwrap_or(after_stdout)
            .trim();
        if stdout.is_empty() {
            continue;
        }
        let parsed = serde_json::from_str::<serde_json::Value>(stdout).ok()?;
        match parsed {
            serde_json::Value::Array(arr) => items.extend(normalize_retrieval_items(arr)),
            serde_json::Value::Object(map) => {
                if let Some(arr) = map.get("chunks").and_then(|v| v.as_array()) {
                    items.extend(normalize_retrieval_items(arr.clone()));
                }
            }
            _ => {}
        }
    }
    if items.is_empty() { None } else { Some(items) }
}

fn normalize_retrieval_items(items: Vec<serde_json::Value>) -> Vec<serde_json::Value> {
    items
        .into_iter()
        .filter_map(|mut item| {
            let obj = item.as_object_mut()?;
            if !obj.contains_key("text")
                && let Some(content) = obj.get("content").and_then(|v| v.as_str())
            {
                obj.insert(
                    "text".to_string(),
                    serde_json::Value::String(content.to_string()),
                );
            }
            obj.get("chunk_id")
                .and_then(|v| v.as_str())
                .is_some_and(|id| !id.is_empty())
                .then(|| item)
        })
        .collect()
}

/// When sandbox stdout is empty but bridge captured retrieval chunks, serialize them for
/// `<code_execution_result>` so the model and exit policy see the same evidence as `tool_results`.
pub fn bridge_tool_results_to_observation_stdout(block_bridge: &[ToolResult]) -> Option<String> {
    let mut items = Vec::new();
    let mut doc_scan_only = true;
    let mut doc_scan_chunk_count = 0usize;

    for result in block_bridge {
        if should_skip_bridge_tool_result(result) {
            doc_scan_chunk_count += count_bridge_tool_chunks(result);
            continue;
        }
        doc_scan_only = false;
        if result.status != ToolStatus::Ok {
            continue;
        }
        let Some(data) = &result.data else {
            continue;
        };
        match data {
            serde_json::Value::Array(arr) => {
                items.extend(normalize_retrieval_items(arr.clone()));
            }
            serde_json::Value::Object(map) => {
                if let Some(arr) = map.get("chunks").and_then(|v| v.as_array()) {
                    items.extend(normalize_retrieval_items(arr.clone()));
                }
            }
            _ => {}
        }
    }

    if !items.is_empty() {
        return serde_json::to_string(&items).ok();
    }
    if doc_scan_only && doc_scan_chunk_count > 0 {
        return Some(format!(
            "doc_scan loaded {doc_scan_chunk_count} segments into the sandbox for code-side scan/count; print a compact result (numbers or a short list)"
        ));
    }
    None
}

fn should_skip_bridge_tool_result(result: &ToolResult) -> bool {
    result.tool == "doc_scan"
}

fn count_bridge_tool_chunks(result: &ToolResult) -> usize {
    if result.status != ToolStatus::Ok {
        return 0;
    }
    if let Some(count) = result.trace.as_ref().and_then(|t| t.raw_hit_count) {
        return count;
    }
    let Some(data) = &result.data else {
        return 0;
    };
    match data {
        serde_json::Value::Array(arr) => arr.len(),
        serde_json::Value::Object(map) => map
            .get("chunks")
            .and_then(|v| v.as_array())
            .map(|a| a.len())
            .unwrap_or(0),
        _ => 0,
    }
}

/// BASE SDK tools whose Ok `data` is the answer (clock / calc / weather), not retrieval chunks.
fn is_base_sdk_result(tool: &str) -> bool {
    matches!(tool, "user_context" | "calculator" | "weather_query")
}

/// Serialize Ok BASE-tool payloads when the model did not `print` them.
fn base_tools_observation_stdout(block_bridge: &[ToolResult]) -> Option<String> {
    let mut parts = Vec::new();
    for result in block_bridge {
        if result.status != ToolStatus::Ok || !is_base_sdk_result(&result.tool) {
            continue;
        }
        let Some(data) = &result.data else {
            continue;
        };
        parts.push(format!("{}: {}", result.tool, data));
    }
    if parts.is_empty() {
        None
    } else {
        Some(parts.join("\n"))
    }
}

fn fill_empty_stdout(exec_stdout: &str, block_bridge: &[ToolResult]) -> String {
    let retrieval = bridge_tool_results_to_observation_stdout(block_bridge);
    let base = base_tools_observation_stdout(block_bridge);
    match (retrieval, base) {
        (Some(r), Some(b)) => format!("{r}\n{b}"),
        (Some(r), None) => r,
        (None, Some(b)) => b,
        (None, None) => exec_stdout.to_string(),
    }
}

/// Resolve stdout text shown to the model after codegen; bridge chunks and BASE
/// tool Ok payloads (`user_context` / `calculator` / `weather_query`) fill empty stdout.
pub fn codegen_observation_stdout(exec_stdout: &str, block_bridge: &[ToolResult]) -> String {
    if !crate::react_loop::exit_policy::stdout_is_placeholder(exec_stdout.trim())
        && !exec_stdout.trim().is_empty()
    {
        return exec_stdout.to_string();
    }
    fill_empty_stdout(exec_stdout, block_bridge)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::helpers::citations::build_citations_from_tool_results;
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

    #[test]
    fn test_codegen_observation_stdout_uses_bridge_when_exec_stdout_empty() {
        let bridge = vec![tr(
            "lexical_retrieval",
            ToolStatus::Ok,
            Some(serde_json::json!({
                "chunks": [
                    {"chunk_id": "6c16ac99-e934-4355-be1c-f0956acb51d1", "doc_id": "5a6de5e8-e913-46c9-a109-43eb65ae4e79", "content": "hello", "score": 0.9}
                ]
            })),
        )];
        let stdout = codegen_observation_stdout("", &bridge);
        assert!(
            stdout.contains("6c16ac99-e934-4355-be1c-f0956acb51d1"),
            "stdout={stdout}"
        );
        assert!(stdout.contains("hello"));
        let observation = format!(
            "<code_execution_result>\n[block 0] stdout: {stdout}\nstderr: \n</code_execution_result>"
        );
        assert!(crate::react_loop::exit_policy::code_execution_has_evidence(
            &observation
        ));
    }

    #[test]
    fn empty_stdout_includes_user_context_ok_payload() {
        let bridge = vec![tr(
            "user_context",
            ToolStatus::Ok,
            Some(serde_json::json!({
                "geo": {
                    "city": null,
                    "confidence": "none",
                    "country": null,
                    "reason": "missing_client_ip",
                    "region": null,
                    "source": "maxmind_geolite2"
                },
                "local_time": "2026-07-19 15:04:05",
                "timezone": "Asia/Shanghai"
            })),
        )];
        let stdout = codegen_observation_stdout("", &bridge);
        assert!(stdout.contains("2026-07-19 15:04:05"), "stdout={stdout}");
        assert!(stdout.contains("user_context"), "stdout={stdout}");
        assert!(stdout.contains("Asia/Shanghai"), "stdout={stdout}");
    }

    #[test]
    fn printed_stdout_wins_over_user_context_bridge() {
        let bridge = vec![tr(
            "user_context",
            ToolStatus::Ok,
            Some(serde_json::json!({"local_time": "2026-07-19 15:04:05"})),
        )];
        let stdout = codegen_observation_stdout("already printed\n", &bridge);
        assert_eq!(stdout, "already printed\n");
    }

    #[test]
    fn empty_stdout_includes_calculator_ok_payload() {
        let bridge = vec![tr(
            "calculator",
            ToolStatus::Ok,
            Some(serde_json::json!({"expression": "(1+2)*3", "result": 9.0})),
        )];
        let stdout = codegen_observation_stdout("", &bridge);
        assert!(stdout.contains("calculator"), "stdout={stdout}");
        assert!(stdout.contains("9"), "stdout={stdout}");
    }

    #[test]
    fn test_codegen_observation_stdout_keeps_exec_stdout_when_present() {
        let bridge = vec![tr(
            "lexical_retrieval",
            ToolStatus::Ok,
            Some(serde_json::json!({
                "chunks": [{"chunk_id": "c1", "text": "bridge"}]
            })),
        )];
        let stdout = codegen_observation_stdout(r#"{"chunk_id":"from_print"}"#, &bridge);
        assert_eq!(stdout, r#"{"chunk_id":"from_print"}"#);
    }

    #[test]
    fn test_code_execution_observation_builds_lexical_retrieval_tool_result() {
        let observation = r#"[block 0] stdout: [{"chunk_id":"c1","doc_id":"d1","content":"hello","score":0.9}]
stderr:
"#;
        let result = tool_result_from_code_execution_observation(observation).unwrap();
        assert_eq!(result.tool, "lexical_retrieval");
        let arr = result.data.as_ref().unwrap().as_array().unwrap();
        assert_eq!(arr[0]["chunk_id"], "c1");
        assert_eq!(arr[0]["text"], "hello");
        let citations = build_citations_from_tool_results(std::slice::from_ref(&result));
        assert_eq!(citations.len(), 1);
        assert_eq!(citations[0].chunk_id.as_deref(), Some("c1"));
    }

    #[test]
    fn test_bridge_skips_doc_scan_and_returns_compact_hint() {
        let bridge = vec![tr(
            "doc_scan",
            ToolStatus::Ok,
            Some(serde_json::json!([
                {"chunk_id": "c1", "doc_id": "d1", "content": "full body", "score": 0.0},
                {"chunk_id": "c2", "doc_id": "d1", "content": "more body", "score": 0.0},
            ])),
        )];
        let stdout = codegen_observation_stdout("", &bridge);
        assert!(
            stdout.contains("doc_scan loaded 2 segments"),
            "stdout={stdout}"
        );
        assert!(
            stdout.contains("code-side scan") || stdout.contains("compact"),
            "stdout={stdout}"
        );
        assert!(!stdout.contains("full body"));
    }

    #[test]
    fn test_bridge_skips_doc_scan_but_keeps_lexical_retrieval() {
        let bridge = vec![
            tr(
                "lexical_retrieval",
                ToolStatus::Ok,
                Some(serde_json::json!({
                    "chunks": [{"chunk_id": "c1", "doc_id": "d1", "content": "lexical hit", "score": 0.9}]
                })),
            ),
            tr(
                "doc_scan",
                ToolStatus::Ok,
                Some(serde_json::json!([
                    {"chunk_id": "c2", "doc_id": "d1", "content": "scan body", "score": 0.0}
                ])),
            ),
        ];
        let stdout = codegen_observation_stdout("", &bridge);
        assert!(stdout.contains("c1"), "stdout={stdout}");
        assert!(stdout.contains("lexical hit"));
        assert!(!stdout.contains("scan body"));
    }
}
