//! Offline MCP Jev / LLM access layer (spec §7 dual-track credentials).
//!
//! `jev.*` tools resolve credentials locally:
//! - **BYOK**: `TYPESAFE_API_KEY` / `JEV_API_KEY` (official `apikey_*`) → the
//!   client calls `JEV_BASE_URL` (default `api.typesafe.ai`) directly; the
//!   platform never sees the call and nothing is billed.
//! - **contextlm key** (`CONTEXT_OS_API_KEY`): calls go to
//!   `{api_base}/api/v1/jev/v1/systemone` — the platform authenticates the key,
//!   debits the owner wallet, swaps in the official key, and relays upstream.
//!
//! `llm.forward` is local-BYOK only (`CONTEXT_OS_LLM_*` / `OPENAI_*`):
//! contextlm does not relay other LLM providers.

use std::collections::BTreeMap;

use anyhow::{Context, Result, bail};
use serde::Deserialize;
use serde_json::{Value, json};

use avrag_llm::{JevClient, JevError, ModelProviderConfig, NoulQuestion};

use crate::config::{ClientConfig, first_nonempty_env};

/// Tool names handled locally (never forwarded to the platform MCP gateway).
pub const LOCAL_TOOL_NAMES: &[&str] = &[
    "jev.evaluate",
    "jev.route",
    "jev.judge",
    "llm.forward",
];

pub fn is_local_tool(name: &str) -> bool {
    LOCAL_TOOL_NAMES.contains(&name)
}

pub fn local_tool_definitions() -> Vec<Value> {
    vec![
        json!({
            "name": "jev.evaluate",
            "description": "Run Jev System One noul questions over a caller-supplied state. questions: {id: {type:'noul', instructions, criteria:{true,false}}}. With a TypeSafe official key this calls api.typesafe.ai directly (BYOK, unbilled); with a contextlm API key it goes through the platform Jev endpoint and debits the key owner's wallet.",
            "inputSchema": {
                "type": "object",
                "required": ["state", "questions"],
                "properties": {
                    "state": { "description": "Arbitrary JSON state the questions judge" },
                    "questions": {
                        "type": "object",
                        "description": "question id → noul question {instructions, criteria:{true,false}}",
                    },
                },
            },
        }),
        json!({
            "name": "jev.route",
            "description": "jev.evaluate with stage=route — expected-answer facet questions over a query state.",
            "inputSchema": {
                "type": "object",
                "required": ["state", "questions"],
                "properties": {
                    "state": {},
                    "questions": { "type": "object" },
                },
            },
        }),
        json!({
            "name": "jev.judge",
            "description": "jev.evaluate with stage=judge — sufficiency questions over an evidence excerpt state.",
            "inputSchema": {
                "type": "object",
                "required": ["state", "questions"],
                "properties": {
                    "state": {},
                    "questions": { "type": "object" },
                },
            },
        }),
        json!({
            "name": "llm.forward",
            "description": "Forward an OpenAI-compatible chat completion using the locally configured LLM (CONTEXT_OS_LLM_* / OPENAI_*). contextlm keys do not relay other LLM providers — configure a local provider key for this tool.",
            "inputSchema": {
                "type": "object",
                "required": ["messages"],
                "properties": {
                    "messages": { "type": "array" },
                    "model": { "type": "string" },
                    "temperature": { "type": "number" },
                    "max_tokens": { "type": "integer" },
                    "stream": { "type": "boolean", "description": "Ignored — responses are always non-streaming" },
                },
            },
        }),
    ]
}

/// Which credential track a `jev.*` call takes.
#[derive(Debug, Clone, PartialEq, Eq)]
enum JevTrack {
    /// TypeSafe official key — direct to upstream, unbilled.
    Byok,
    /// contextlm account key — platform endpoint, wallet-billed.
    Platform,
}

fn jev_client(cfg: &ClientConfig, stage: &str) -> Result<(JevClient, JevTrack)> {
    // BYOK wins when an official key is configured — direct and unbilled.
    if let Some(key) = first_nonempty_env(&["TYPESAFE_API_KEY", "JEV_API_KEY"]) {
        let base_url = first_nonempty_env(&["JEV_BASE_URL"])
            .unwrap_or_else(|| "https://api.typesafe.ai".to_string());
        let model = first_nonempty_env(&["JEV_MODEL"]).unwrap_or_default();
        let client = JevClient::new(&ModelProviderConfig {
            base_url,
            api_key: key,
            model,
            timeout_ms: jev_timeout_ms(),
            api_style: None,
            dimensions: None,
            enable_thinking: None,
            enable_cache: None,
            rpm_limit: None,
            tpm_limit: None,
        })
        .context("official Jev client unconfigured")?;
        return Ok((client.with_stage(stage), JevTrack::Byok));
    }
    if let Some(key) = cfg.api_key.clone().filter(|k| !k.trim().is_empty()) {
        let client = JevClient::new(&ModelProviderConfig {
            base_url: format!("{}/api/v1/jev", cfg.api_base),
            api_key: key,
            model: String::new(),
            timeout_ms: jev_timeout_ms(),
            api_style: None,
            dimensions: None,
            enable_thinking: None,
            enable_cache: None,
            rpm_limit: None,
            tpm_limit: None,
        })
        .context("platform Jev endpoint unconfigured")?;
        return Ok((client.with_stage(stage), JevTrack::Platform));
    }
    bail!(
        "No Jev credential: set TYPESAFE_API_KEY (BYOK direct) or \
         CONTEXT_OS_API_KEY (contextlm account key, wallet-billed)."
    )
}

fn jev_timeout_ms() -> u64 {
    std::env::var("JEV_TIMEOUT_MS")
        .ok()
        .and_then(|v| v.trim().parse().ok())
        .unwrap_or(180_000)
}

#[derive(Debug, Deserialize)]
struct NoulQuestionInput {
    #[serde(default)]
    instructions: String,
    criteria: NoulCriteriaInput,
    /// Accepted but ignored — the wire always sends type:"noul".
    #[serde(rename = "type", default)]
    _kind: Option<String>,
}

#[derive(Debug, Deserialize)]
struct NoulCriteriaInput {
    #[serde(rename = "true")]
    when_true: String,
    #[serde(rename = "false")]
    when_false: String,
}

fn parse_questions(raw: &Value) -> Result<BTreeMap<String, NoulQuestion>> {
    let map = raw
        .as_object()
        .context("questions must be an object keyed by question id")?;
    if map.is_empty() {
        bail!("questions must not be empty");
    }
    let mut questions = BTreeMap::new();
    for (id, value) in map {
        let input: NoulQuestionInput = serde_json::from_value(value.clone())
            .with_context(|| format!("question '{id}' is not a valid noul shape"))?;
        questions.insert(
            id.clone(),
            NoulQuestion::new(
                input.instructions,
                input.criteria.when_true,
                input.criteria.when_false,
            ),
        );
    }
    Ok(questions)
}

fn tool_text_result(payload: Value) -> Value {
    let text = serde_json::to_string_pretty(&payload).unwrap_or_else(|_| payload.to_string());
    json!({
        "content": [{ "type": "text", "text": text }],
        "structuredContent": payload,
    })
}

fn tool_error_result(message: impl Into<String>) -> Value {
    json!({
        "content": [{ "type": "text", "text": message.into() }],
        "isError": true,
    })
}

/// Execute a local `jev.*` / `llm.*` tool. Returns the MCP `result` payload.
pub async fn call_local_tool(cfg: &ClientConfig, name: &str, arguments: &Value) -> Value {
    let result = match name {
        "jev.evaluate" | "jev.route" | "jev.judge" => {
            let stage = name.rsplit('.').next().unwrap_or("evaluate");
            call_jev(cfg, stage, arguments).await
        }
        "llm.forward" => call_llm_forward(arguments).await,
        _ => Err(anyhow::anyhow!("unsupported local tool: {name}")),
    };
    match result {
        Ok(value) => tool_text_result(value),
        Err(error) => tool_error_result(format!("{error:#}")),
    }
}

async fn call_jev(cfg: &ClientConfig, stage: &str, arguments: &Value) -> Result<Value> {
    let state = arguments
        .get("state")
        .cloned()
        .context("missing required argument: state")?;
    let questions = parse_questions(
        arguments
            .get("questions")
            .context("missing required argument: questions")?,
    )?;
    let (client, track) = jev_client(cfg, stage)?;
    let response = client.evaluate(state, &questions).await.map_err(|e| match e {
        JevError::Rejected(detail) => anyhow::anyhow!("jev rejected: {detail}"),
        JevError::Transient(detail) => anyhow::anyhow!("jev transient failure: {detail}"),
    })?;
    Ok(json!({
        "model": response.model,
        "answers": response.answers,
        "usage": {
            "input_tokens": response.input_tokens,
            "output_tokens": response.output_tokens,
        },
        "track": match track {
            JevTrack::Byok => "byok_direct",
            JevTrack::Platform => "platform_metered",
        },
    }))
}

// ---------------------------------------------------------------------------
// llm.forward — local BYOK OpenAI-compatible passthrough
// ---------------------------------------------------------------------------

async fn call_llm_forward(arguments: &Value) -> Result<Value> {
    let base_url = first_nonempty_env(&["CONTEXT_OS_LLM_BASE_URL", "OPENAI_BASE_URL"])
        .unwrap_or_else(|| "https://api.openai.com/v1".to_string());
    let api_key = first_nonempty_env(&["CONTEXT_OS_LLM_API_KEY", "OPENAI_API_KEY"])
        .context(
            "llm.forward needs a local LLM key (CONTEXT_OS_LLM_API_KEY or OPENAI_API_KEY); \
             contextlm keys never relay other LLM providers",
        )?;
    let default_model =
        first_nonempty_env(&["CONTEXT_OS_LLM_MODEL", "OPENAI_MODEL"]).unwrap_or_default();

    let mut payload = arguments.clone();
    let obj = payload
        .as_object_mut()
        .context("llm.forward arguments must be a JSON object")?;
    if !obj.contains_key("messages") {
        bail!("missing required argument: messages");
    }
    if !obj.get("model").and_then(|m| m.as_str()).is_some_and(|m| !m.is_empty()) {
        if default_model.is_empty() {
            bail!("missing model: pass it in arguments or set CONTEXT_OS_LLM_MODEL");
        }
        obj.insert("model".into(), json!(default_model));
    }
    obj.insert("stream".into(), json!(false));
    obj.insert("stream_options".into(), json!({"include_usage": true}));

    let url = format!("{}/chat/completions", base_url.trim_end_matches('/'));
    let resp = reqwest::Client::new()
        .post(&url)
        .bearer_auth(&api_key)
        .json(&payload)
        .timeout(std::time::Duration::from_secs(180))
        .send()
        .await
        .with_context(|| format!("llm.forward upstream unreachable at {base_url}"))?;
    let status = resp.status();
    let body: Value = resp.json().await.unwrap_or_else(|_| json!({"raw": "unparseable"}));
    if !status.is_success() {
        bail!("llm.forward upstream HTTP {}: {}", status.as_u16(), body);
    }
    Ok(body)
}

/// Merge local tool defs into a forwarded `tools/list` result payload.
pub fn merge_tools_list(remote_result: &mut Value) {
    let Some(result) = remote_result.get_mut("result") else {
        return;
    };
    let Some(tools) = result.get_mut("tools").and_then(|t| t.as_array_mut()) else {
        return;
    };
    tools.extend(local_tool_definitions());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg_with_key(key: Option<&str>) -> ClientConfig {
        ClientConfig {
            api_base: "http://127.0.0.1:18080".into(),
            api_key: key.map(|k| k.into()),
            user_token: None,
            user_token_source: crate::config::UserTokenSource::None,
            workspace_id: None,
            mcp_url: "http://127.0.0.1:18080/api/v1/mcp".into(),
            health_url: "http://127.0.0.1:18080/health".into(),
        }
    }

    #[test]
    fn local_tools_registered() {
        assert!(is_local_tool("jev.evaluate"));
        assert!(is_local_tool("jev.route"));
        assert!(is_local_tool("jev.judge"));
        assert!(is_local_tool("llm.forward"));
        assert!(!is_local_tool("workspace.rag_query"));
    }

    #[test]
    fn questions_parse_wire_shape() {
        let questions = parse_questions(&json!({
            "subject:person": {
                "type": "noul",
                "instructions": "Is 'person' primary?",
                "criteria": {"true": "person central", "false": "absent"}
            }
        }))
        .unwrap();
        assert!(questions.contains_key("subject:person"));
    }

    fn official_jev_env_present() -> bool {
        first_nonempty_env(&["TYPESAFE_API_KEY", "JEV_API_KEY"]).is_some()
    }

    #[tokio::test]
    async fn jev_requires_credential() {
        if official_jev_env_present() {
            return; // BYOK env configured on this host — credential is present.
        }
        // No TYPESAFE_API_KEY / JEV_API_KEY and no contextlm key → clear error.
        let cfg = cfg_with_key(None);
        let result = call_local_tool(
            &cfg,
            "jev.evaluate",
            &json!({"state": {}, "questions": {"q": {"criteria": {"true": "t", "false": "f"}}}}),
        )
        .await;
        assert_eq!(result["isError"], json!(true));
        let text = result["content"][0]["text"].as_str().unwrap();
        assert!(text.contains("TYPESAFE_API_KEY") || text.contains("CONTEXT_OS_API_KEY"));
    }

    #[tokio::test]
    async fn contextlm_key_selects_platform_track() {
        if official_jev_env_present() {
            return; // BYOK correctly wins when an official key is configured.
        }
        // A contextlm key must route to the platform endpoint (we only assert
        // the track was selected, not the network).
        let cfg = cfg_with_key(Some("ctx_test_key"));
        let (client, track) = jev_client(&cfg, "route").unwrap();
        assert_eq!(track, JevTrack::Platform);
        drop(client);
    }

    #[test]
    fn llm_forward_requires_local_key() {
        if first_nonempty_env(&["CONTEXT_OS_LLM_API_KEY", "OPENAI_API_KEY"]).is_some() {
            return; // local LLM configured — forward would be attempted.
        }
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(async {
            let result = call_local_tool(
                &cfg_with_key(Some("ctx_test_key")),
                "llm.forward",
                &json!({"messages": [{"role": "user", "content": "hi"}]}),
            )
            .await;
            assert_eq!(result["isError"], json!(true));
        });
    }
}
