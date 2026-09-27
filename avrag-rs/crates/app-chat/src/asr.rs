//! Platform voice input: short composer dictation clips forwarded to the
//! platform ASR provider (DashScope `qwen3-asr-flash`), metered under the
//! platform account. Audio is never persisted.
//!
//! Users who need a custom ASR model integrate it in their own agent and call
//! the workspace over MCP — the platform does not host per-user ASR keys.

use avrag_llm::asr::{AsrConfig, transcribe_audio as provider_transcribe};
use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use common::AppError;
use contracts::chat::{AsrRequest, AsrResponse};

use crate::context::ChatContext;

const DEFAULT_ASR_MODEL: &str = "qwen3-asr-flash";
const DEFAULT_ASR_BASE_URL: &str = "https://dashscope.aliyuncs.com/compatible-mode/v1";

/// Validate the request without touching the provider: returns the normalized
/// container format and the decoded audio byte length.
fn validate_asr_request(req: &AsrRequest) -> Result<(String, usize), AppError> {
    let format = req
        .format
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .unwrap_or("webm")
        .to_string();
    if !format.chars().all(|c| c.is_ascii_alphanumeric()) {
        return Err(AppError::validation("invalid_asr_format", "invalid audio format"));
    }
    let decoded_len = BASE64.decode(req.audio_base64.trim()).map(|d| d.len()).map_err(|_| {
        AppError::validation("invalid_asr_audio", "audio_base64 is not valid base64")
    })?;
    if decoded_len == 0 {
        return Err(AppError::validation("empty_asr_audio", "audio payload is empty"));
    }
    if decoded_len > contracts::chat::MAX_ASR_AUDIO_BYTES {
        return Err(AppError::validation(
            "asr_audio_too_large",
            "audio exceeds the 10MB ASR limit",
        ));
    }
    Ok((format, decoded_len))
}

impl ChatContext {
    pub async fn transcribe_audio(&self, req: AsrRequest) -> Result<AsrResponse, AppError> {
        let (format, decoded_len) = validate_asr_request(&req)?;
        let api_key = std::env::var("DASHSCOPE_API_KEY").unwrap_or_default();
        if api_key.is_empty() {
            return Err(AppError::upstream_unavailable(
                "platform ASR is not configured (DASHSCOPE_API_KEY missing)",
            ));
        }

        let config = AsrConfig {
            api_key,
            base_url: std::env::var("ASR_BASE_URL")
                .unwrap_or_else(|_| DEFAULT_ASR_BASE_URL.to_string()),
            model: std::env::var("ASR_MODEL").unwrap_or_else(|_| DEFAULT_ASR_MODEL.to_string()),
        };
        let result = provider_transcribe(
            &config,
            req.audio_base64.trim(),
            &format,
            req.language.as_deref(),
        )
        .await
        .map_err(|error| AppError::upstream_unavailable(format!("asr upstream failed: {error}")))?;

        self.record_cost_event_if_available(app_billing::CostEventRecord {
            event_name: analytics::CostEventName::AsrUsageMetered,
            feature: "chat_voice_input",
            session_id: None,
            workspace_id: None,
            usage: &result.usage,
            source: "asr",
            metadata: serde_json::json!({
                "audio_bytes": decoded_len,
                "format": format,
            }),
        })
        .await;

        Ok(AsrResponse { text: result.text })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn req(audio_base64: &str) -> AsrRequest {
        AsrRequest {
            audio_base64: audio_base64.to_string(),
            format: None,
            language: None,
        }
    }

    #[test]
    fn valid_clip_defaults_to_webm() {
        let (format, len) = validate_asr_request(&req("aGVsbG8=")).expect("valid");
        assert_eq!(format, "webm");
        assert_eq!(len, 5);
    }

    #[test]
    fn rejects_invalid_base64() {
        let err = validate_asr_request(&req("not-base64!!")).unwrap_err();
        assert!(matches!(err, AppError::Validation { .. }));
    }

    #[test]
    fn rejects_empty_audio() {
        let err = validate_asr_request(&req("")).unwrap_err();
        assert!(matches!(err, AppError::Validation { .. }));
    }

    #[test]
    fn rejects_oversize_audio() {
        let oversized = BASE64.encode(vec![0u8; contracts::chat::MAX_ASR_AUDIO_BYTES + 1]);
        let err = validate_asr_request(&req(&oversized)).unwrap_err();
        assert!(matches!(err, AppError::Validation { .. }));
    }

    #[test]
    fn rejects_non_alphanumeric_format() {
        let mut request = req("aGVsbG8=");
        request.format = Some("../../etc".to_string());
        let err = validate_asr_request(&request).unwrap_err();
        assert!(matches!(err, AppError::Validation { .. }));
    }
}
