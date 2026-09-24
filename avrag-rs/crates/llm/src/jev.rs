//! Jev (TypeSafe System One) client.
//!
//! Wire shape differs from chat completions: `POST {base}/v1/systemone` with
//! `{state, model, questions}` returns `answers` keyed by question id. The
//! `noul` primitive yields a probability that its yes/no question is true —
//! one `noul` per independently applicable label (ADR-0012 facet compile and
//! runtime route/judge share this client).
//!
//! Deployment: `JEV_BASE_URL` points at the relay endpoint (HK VPS); the
//! client appends `/v1/systemone`.

use crate::route::completion_http_client;
use crate::usage_observer::{ChatUsageRecord, TenantContext, UsageObserver};
use crate::ModelProviderConfig;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::Arc;

/// Browser UA required by the upstream edge — a bare client UA gets
/// Cloudflare 1010 (jevwiki lesson; applies through the relay too since nginx
/// forwards client headers verbatim).
const BROWSER_UA: &str = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 \
     (KHTML, like Gecko) Chrome/126.0 Safari/537.36";

/// One `noul` question sent to System One.
#[derive(Debug, Clone, Serialize)]
pub struct NoulQuestion {
    #[serde(rename = "type")]
    pub kind: &'static str,
    pub instructions: String,
    pub criteria: NoulCriteria,
}

#[derive(Debug, Clone, Serialize)]
pub struct NoulCriteria {
    #[serde(rename = "true")]
    pub when_true: String,
    #[serde(rename = "false")]
    pub when_false: String,
}

impl NoulQuestion {
    pub fn new(
        instructions: impl Into<String>,
        when_true: impl Into<String>,
        when_false: impl Into<String>,
    ) -> Self {
        Self {
            kind: "noul",
            instructions: instructions.into(),
            criteria: NoulCriteria {
                when_true: when_true.into(),
                when_false: when_false.into(),
            },
        }
    }
}

/// Parsed System One response: per-question `noul` probabilities + token usage.
#[derive(Debug, Clone)]
pub struct JevResponse {
    pub model: String,
    /// `question_id -> noul probability`, covering every asked question.
    pub answers: BTreeMap<String, f64>,
    pub input_tokens: u32,
    pub output_tokens: u32,
}

/// Jev failure classes, split by retry semantics: `Transient` may succeed on
/// retry (transport, timeout, 429/5xx, malformed body); `Rejected` is terminal
/// (auth, 4xx).
#[derive(Debug, thiserror::Error)]
pub enum JevError {
    #[error("jev transient: {0}")]
    Transient(String),
    #[error("jev rejected: {0}")]
    Rejected(String),
}

impl JevError {
    pub fn is_terminal(&self) -> bool {
        matches!(self, Self::Rejected(_))
    }
}

#[derive(Clone)]
pub struct JevClient {
    http: reqwest::Client,
    endpoint: String,
    api_key: String,
    model: String,
    observer: Option<(Arc<dyn UsageObserver>, TenantContext)>,
    document_id: Option<uuid::Uuid>,
    feature: String,
    stage: String,
}

impl std::fmt::Debug for JevClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("JevClient")
            .field("endpoint", &self.endpoint)
            .field("model", &self.model)
            .field("feature", &self.feature)
            .field("stage", &self.stage)
            .field("has_observer", &self.observer.is_some())
            .finish_non_exhaustive()
    }
}

impl JevClient {
    /// `None` when the provider is not configured (missing key or base URL);
    /// callers turn that into the terminal "jev not configured" failure.
    pub fn new(config: &ModelProviderConfig) -> Option<Self> {
        if config.api_key.is_empty() || config.base_url.is_empty() {
            return None;
        }
        Some(Self {
            http: completion_http_client(config.timeout_ms),
            endpoint: format!("{}/v1/systemone", config.base_url.trim_end_matches('/')),
            api_key: config.api_key.clone(),
            model: if config.model.is_empty() {
                "jev-latest".to_string()
            } else {
                config.model.clone()
            },
            observer: None,
            document_id: None,
            feature: "jev".to_string(),
            stage: String::new(),
        })
    }

    pub fn with_observer(
        mut self,
        observer: Arc<dyn UsageObserver>,
        tenant: TenantContext,
    ) -> Self {
        self.observer = Some((observer, tenant));
        self
    }

    pub fn with_document(mut self, document_id: uuid::Uuid) -> Self {
        self.document_id = Some(document_id);
        self
    }

    pub fn with_feature(mut self, feature: impl std::fmt::Display) -> Self {
        self.feature = feature.to_string();
        self
    }

    pub fn with_stage(mut self, stage: impl std::fmt::Display) -> Self {
        self.stage = stage.to_string();
        self
    }

    /// One System One call: all `questions` judged against `state` in a single
    /// request. Strict — a response missing any asked question id fails.
    pub async fn evaluate(
        &self,
        state: serde_json::Value,
        questions: &BTreeMap<String, NoulQuestion>,
    ) -> Result<JevResponse, JevError> {
        let body = serde_json::json!({
            "state": state,
            "model": self.model,
            "questions": questions,
        });
        let response = self
            .http
            .post(&self.endpoint)
            .header(reqwest::header::USER_AGENT, BROWSER_UA)
            .bearer_auth(&self.api_key)
            .json(&body)
            .send()
            .await
            .map_err(|e| JevError::Transient(e.to_string()))?;

        let status = response.status();
        if !status.is_success() {
            let text = response.text().await.unwrap_or_default();
            let detail = format!("http {}: {}", status.as_u16(), truncate(&text, 300));
            return Err(if status.is_client_error() {
                JevError::Rejected(detail)
            } else {
                JevError::Transient(detail)
            });
        }

        let raw: JevResponseRaw = response
            .json()
            .await
            .map_err(|e| JevError::Transient(format!("malformed response: {e}")))?;

        let mut answers = BTreeMap::new();
        for id in questions.keys() {
            let answer = raw.answers.get(id).ok_or_else(|| {
                JevError::Transient(format!("missing answer for question '{id}'"))
            })?;
            answers.insert(id.clone(), answer.noul);
        }

        self.record_usage(&raw).await;
        Ok(JevResponse {
            model: raw.model,
            answers,
            input_tokens: raw.usage.input_tokens,
            output_tokens: raw.usage.output_tokens,
        })
    }

    async fn record_usage(&self, raw: &JevResponseRaw) {
        let Some((observer, tenant)) = &self.observer else {
            return;
        };
        observer
            .record_chat(
                tenant,
                &ChatUsageRecord {
                    prompt_tokens: raw.usage.input_tokens,
                    completion_tokens: raw.usage.output_tokens,
                    total_tokens: raw.usage.input_tokens + raw.usage.output_tokens,
                    cached_tokens: 0,
                    reasoning_tokens: 0,
                    provider: "jev".to_string(),
                    model: raw.model.clone(),
                    feature: self.feature.clone(),
                    stage: self.stage.clone(),
                    session_id: None,
                    document_id: self.document_id,
                    request_id: None,
                    trace_id: None,
                },
            )
            .await;
    }
}

#[derive(Debug, Deserialize)]
struct JevResponseRaw {
    #[serde(default)]
    model: String,
    #[serde(default)]
    answers: BTreeMap<String, JevAnswerRaw>,
    #[serde(default)]
    usage: JevUsageRaw,
}

#[derive(Debug, Deserialize)]
struct JevAnswerRaw {
    #[serde(default)]
    noul: f64,
}

#[derive(Debug, Default, Deserialize)]
struct JevUsageRaw {
    #[serde(default)]
    input_tokens: u32,
    #[serde(default)]
    output_tokens: u32,
}

fn truncate(s: &str, max: usize) -> String {
    match s.char_indices().nth(max) {
        Some((idx, _)) => format!("{}…", &s[..idx]),
        None => s.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noul_question_serializes_typesafe_shape() {
        let q = NoulQuestion::new(
            "Is 'person' (a specific individual person) a PRIMARY characteristic?",
            "'person' is central to this passage",
            "'person' is absent or only incidental",
        );
        let v = serde_json::to_value(&q).unwrap();
        assert_eq!(v["type"], "noul");
        assert_eq!(
            v["criteria"]["true"],
            "'person' is central to this passage"
        );
        assert_eq!(
            v["criteria"]["false"],
            "'person' is absent or only incidental"
        );
    }

    #[test]
    fn unconfigured_config_yields_no_client() {
        let config = ModelProviderConfig {
            base_url: String::new(),
            api_key: String::new(),
            model: String::new(),
            timeout_ms: 1000,
            api_style: None,
            dimensions: None,
            enable_thinking: None,
            enable_cache: None,
            rpm_limit: None,
            tpm_limit: None,
        };
        assert!(JevClient::new(&config).is_none());
    }

    #[test]
    fn endpoint_appends_systemone_and_defaults_model() {
        let config = ModelProviderConfig {
            base_url: "https://relay.example.com/".to_string(),
            api_key: "k".to_string(),
            model: String::new(),
            timeout_ms: 1000,
            api_style: None,
            dimensions: None,
            enable_thinking: None,
            enable_cache: None,
            rpm_limit: None,
            tpm_limit: None,
        };
        let client = JevClient::new(&config).unwrap();
        assert_eq!(client.endpoint, "https://relay.example.com/v1/systemone");
        assert_eq!(client.model, "jev-latest");
    }

    #[test]
    fn response_raw_parses_typesafe_shape() {
        let raw: JevResponseRaw = serde_json::from_value(serde_json::json!({
            "model": "jev-1.13.0",
            "answers": {
                "subject:person": {"type": "noul", "noul": 0.95},
                "domain:sports": {"type": "noul", "noul": 0.02}
            },
            "usage": {"input_tokens": 296, "output_tokens": 20}
        }))
        .unwrap();
        assert_eq!(raw.model, "jev-1.13.0");
        assert_eq!(raw.answers["subject:person"].noul, 0.95);
        assert_eq!(raw.usage.input_tokens, 296);
        assert_eq!(raw.usage.output_tokens, 20);
    }
}
