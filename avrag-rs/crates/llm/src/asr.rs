//! Platform speech-to-text via DashScope `qwen3-asr-flash`
//! (OpenAI-compatible /chat/completions with an `input_audio` content part).
//!
//! Scope: short synchronous clips (composer dictation, <=10MB). Long-audio
//! batch transcription is a different surface (`qwen3-asr-flash-filetrans`,
//! handled offline by tools such as asr-filetrans) — do not reuse this module.

use crate::schema::{LlmError, LlmUsage};
use serde::Deserialize;

const DEFAULT_TIMEOUT_MS: u64 = 30_000;

#[derive(Debug, Clone)]
pub struct AsrConfig {
    pub api_key: String,
    /// OpenAI-compatible root, e.g. https://dashscope.aliyuncs.com/compatible-mode/v1
    pub base_url: String,
    pub model: String,
}

#[derive(Debug, Clone)]
pub struct AsrResult {
    pub text: String,
    pub usage: LlmUsage,
}

#[derive(Deserialize)]
struct AsrResponse {
    choices: Option<Vec<AsrChoice>>,
    usage: Option<AsrUsage>,
}

#[derive(Deserialize)]
struct AsrChoice {
    message: Option<AsrMessage>,
}

#[derive(Deserialize)]
struct AsrMessage {
    content: Option<serde_json::Value>,
}

#[derive(Deserialize)]
struct AsrUsage {
    prompt_tokens: Option<u32>,
    completion_tokens: Option<u32>,
    total_tokens: Option<u32>,
}

pub async fn transcribe_audio(
    config: &AsrConfig,
    audio_base64: &str,
    format: &str,
    language: Option<&str>,
) -> Result<AsrResult, LlmError> {
    let client = crate::route::completion_http_client(DEFAULT_TIMEOUT_MS);
    let url = format!(
        "{}/chat/completions",
        config.base_url.trim_end_matches('/')
    );
    let data_uri = format!("data:audio/{format};base64,{audio_base64}");
    let mut asr_options = serde_json::json!({ "enable_itn": true });
    if let Some(lang) = language.filter(|v| !v.is_empty()) {
        asr_options["language"] = serde_json::Value::String(lang.to_string());
    }
    let body = serde_json::json!({
        "model": config.model,
        "messages": [{
            "role": "user",
            "content": [{
                "type": "input_audio",
                "input_audio": { "data": data_uri },
            }],
        }],
        "asr_options": asr_options,
    });
    let response = client
        .post(&url)
        .bearer_auth(&config.api_key)
        .json(&body)
        .send()
        .await?;
    let status = response.status();
    if !status.is_success() {
        return Err(LlmError::Api {
            status: status.as_u16(),
            body: response.text().await.unwrap_or_default(),
        });
    }
    let payload: AsrResponse = response
        .json()
        .await
        .map_err(|e| LlmError::Parse(e.to_string()))?;
    let text = payload
        .choices
        .as_ref()
        .and_then(|choices| choices.first())
        .and_then(|choice| choice.message.as_ref())
        .and_then(|message| message.content.as_ref())
        .map(content_to_text)
        .unwrap_or_default()
        .trim()
        .to_string();
    if text.is_empty() {
        return Err(LlmError::Parse(
            "asr response carried no transcript text".to_string(),
        ));
    }
    let upstream = payload.usage.unwrap_or(AsrUsage {
        prompt_tokens: None,
        completion_tokens: None,
        total_tokens: None,
    });
    Ok(AsrResult {
        text,
        usage: LlmUsage {
            prompt_tokens: upstream.prompt_tokens.unwrap_or(0),
            completion_tokens: upstream.completion_tokens.unwrap_or(0),
            total_tokens: upstream.total_tokens.unwrap_or(0),
            provider: "dashscope".to_string(),
            model: config.model.clone(),
            ..LlmUsage::zeroed()
        },
    })
}

/// `content` may be a plain string or an array of parts, depending on provider.
fn content_to_text(content: &serde_json::Value) -> String {
    match content {
        serde_json::Value::String(text) => text.clone(),
        serde_json::Value::Array(parts) => parts
            .iter()
            .filter_map(|part| part.get("text").and_then(|t| t.as_str()))
            .collect(),
        _ => String::new(),
    }
}
