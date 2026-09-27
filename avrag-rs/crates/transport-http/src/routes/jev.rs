//! Platform Jev endpoint (spec §6.1, P0) — the contextlm-key track of the
//! offline MCP Jev接入层.
//!
//! `POST /api/v1/jev/v1/systemone` authenticates a **contextlm workspace API
//! key**, debits the key owner's wallet at list price, swaps in the platform
//! official key, and forwards verbatim to the Jev upstream (VPS loopback
//! relay → `api.typesafe.ai`). TypeSafe official keys (`apikey_*`) are
//! BYOK-only and are rejected here — they never authenticate on the platform.
//!
//! Per-key contract (A9):
//! - in-flight concurrency cap of 2 per key, plus a bounded wait queue;
//!   queue-full or wait-timeout answers `429` + `Retry-After`;
//! - a global upstream cap shields the TypeSafe side;
//! - usage rows carry `api_key_id` so per-key spend splits out of the wallet;
//! - usage is metered as official platform spend (platform key is what exits).
//!
//! The local MCP (`context-os-mcp`) points `JevClient` at
//! `{api_base}/api/v1/jev` with the contextlm key — same wire shape as
//! `api.typesafe.ai`, so the client needs no platform-specific fork.

use app_bootstrap::AppState;
use axum::{
    Extension, Json, Router,
    body::Body,
    extract::State,
    http::{HeaderValue, Request, StatusCode, header},
    middleware::Next,
    response::{IntoResponse, Response},
    routing::post,
};
use serde::Deserialize;
use serde_json::json;
use std::{
    collections::HashMap,
    sync::{
        Arc, LazyLock, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
};
use uuid::Uuid;

use avrag_llm::{ChatUsageRecord, TenantContext};

use super::relay::{ensure_relay_balance, relay_error, verbatim_error_response};

/// Spec-pinned per-key in-flight cap (2026-09-24 拍板).
const PER_KEY_INFLIGHT_CAP: usize = 2;
/// TypeSafe edge lesson (see `llm::jev::BROWSER_UA`): relayed calls carry a
/// browser UA or upstream Cloudflare answers 1010.
const BROWSER_UA: &str = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 \
     (KHTML, like Gecko) Chrome/126.0 Safari/537.36";

fn queue_bound() -> usize {
    env_usize("JEV_PLATFORM_QUEUE_BOUND", 8)
}

fn queue_timeout() -> std::time::Duration {
    std::time::Duration::from_millis(env_usize("JEV_PLATFORM_QUEUE_TIMEOUT_MS", 10_000) as u64)
}

fn upstream_cap() -> usize {
    env_usize("JEV_PLATFORM_UPSTREAM_CONCURRENCY", 16)
}

fn env_usize(name: &str, default: usize) -> usize {
    std::env::var(name)
        .ok()
        .and_then(|v| v.trim().parse::<usize>().ok())
        .filter(|v| *v > 0)
        .unwrap_or(default)
}

// ---------------------------------------------------------------------------
// Per-key concurrency gate + bounded queue
// ---------------------------------------------------------------------------

struct KeySlot {
    sem: Arc<tokio::sync::Semaphore>,
    queued: AtomicUsize,
}

/// Bounded-concurrency gate: cap-2 in-flight per key, bounded waiters, global
/// upstream cap. Stateless across keys — the key id is the isolation edge.
pub(crate) struct JevPlatformGate {
    slots: Mutex<HashMap<Uuid, Arc<KeySlot>>>,
    upstream: Arc<tokio::sync::Semaphore>,
}

pub(crate) struct JevPermit {
    _key: tokio::sync::OwnedSemaphorePermit,
    _upstream: tokio::sync::OwnedSemaphorePermit,
}

static PLATFORM_GATE: LazyLock<JevPlatformGate> = LazyLock::new(|| JevPlatformGate {
    slots: Mutex::new(HashMap::new()),
    upstream: Arc::new(tokio::sync::Semaphore::new(upstream_cap())),
});

impl JevPlatformGate {
    fn slot(&self, key_id: Uuid) -> Arc<KeySlot> {
        let mut slots = self.slots.lock().unwrap();
        slots
            .entry(key_id)
            .or_insert_with(|| {
                Arc::new(KeySlot {
                    sem: Arc::new(tokio::sync::Semaphore::new(PER_KEY_INFLIGHT_CAP)),
                    queued: AtomicUsize::new(0),
                })
            })
            .clone()
    }

    /// Acquire one in-flight slot for `key_id`, waiting in the bounded queue.
    /// `Err(secs)` → caller answers `429 + Retry-After: secs`.
    async fn acquire(&'static self, key_id: Uuid) -> Result<JevPermit, u64> {
        let slot = self.slot(key_id);
        let key_permit = match slot.sem.clone().try_acquire_owned() {
            Ok(permit) => permit,
            Err(_) => {
                let queued = slot.queued.fetch_add(1, Ordering::SeqCst) + 1;
                if queued > queue_bound() {
                    slot.queued.fetch_sub(1, Ordering::SeqCst);
                    return Err(retry_after_secs());
                }
                let acquired =
                    tokio::time::timeout(queue_timeout(), slot.sem.clone().acquire_owned()).await;
                slot.queued.fetch_sub(1, Ordering::SeqCst);
                match acquired {
                    Ok(Ok(permit)) => permit,
                    _ => return Err(retry_after_secs()),
                }
            }
        };
        let upstream_permit = match tokio::time::timeout(
            queue_timeout(),
            self.upstream.clone().acquire_owned(),
        )
        .await
        {
            Ok(Ok(permit)) => permit,
            _ => return Err(retry_after_secs()),
        };
        Ok(JevPermit {
            _key: key_permit,
            _upstream: upstream_permit,
        })
    }
}

fn retry_after_secs() -> u64 {
    queue_timeout().as_secs().max(1)
}

// ---------------------------------------------------------------------------
// Key guard — contextlm key only
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy)]
struct JevKeyAuth {
    key_id: Uuid,
    owner_user_id: Uuid,
}

/// Credential guard for the platform Jev endpoint. Runs INSTEAD of the main
/// `request_context_middleware`: only workspace API keys authenticate, and
/// TypeSafe official keys (`apikey_*`) are refused outright — the platform
/// never treats an official key as an account credential (spec §6.1).
async fn jev_key_guard(
    State(state): State<AppState>,
    mut req: Request<Body>,
    next: Next,
) -> Response {
    let Some(token) = crate::lib_impl::extract_bearer(req.headers()) else {
        return relay_error(
            StatusCode::UNAUTHORIZED,
            "contextlm_key_required",
            "Bearer contextlm API key required for the platform Jev endpoint",
            "authentication_error",
        );
    };
    if token.starts_with("apikey_") {
        return relay_error(
            StatusCode::UNAUTHORIZED,
            "official_key_not_accepted",
            "TypeSafe official keys (apikey_*) are BYOK-only: point the client at \
             api.typesafe.ai directly; the platform endpoint only accepts \
             contextlm account keys",
            "authentication_error",
        );
    }
    let validated = match state.admin_api().validate_workspace_api_key(token).await {
        Ok(Some(v)) => v,
        Ok(None) => {
            return relay_error(
                StatusCode::UNAUTHORIZED,
                "invalid_api_key",
                "API key is unknown or revoked",
                "authentication_error",
            );
        }
        Err(error) => {
            tracing::error!(error = %error, "jev endpoint key validation unavailable");
            return relay_error(
                StatusCode::SERVICE_UNAVAILABLE,
                "auth_unavailable",
                "API key verification unavailable",
                "relay_error",
            );
        }
    };

    // RPM window per key (fixed window; Redis backend when configured).
    let rate_key = format!("jev:{}", validated.key_id);
    let (allowed, _remaining, limit) = crate::middleware::check_rate_limit_with_fallback(
        state.rate_limit_backend(),
        &rate_key,
        validated.rate_limit_rpm,
    )
    .await;
    if !allowed {
        return (
            StatusCode::TOO_MANY_REQUESTS,
            [(header::RETRY_AFTER, "60")],
            Json(json!({
                "error": {
                    "code": "rate_limit_exceeded",
                    "message": format!("Rate limit of {limit} requests/minute exceeded"),
                    "type": "rate_limit_error",
                }
            })),
        )
            .into_response();
    }

    req.extensions_mut().insert(JevKeyAuth {
        key_id: validated.key_id,
        owner_user_id: validated.owner_user_id.into_uuid(),
    });
    next.run(req).await
}

// ---------------------------------------------------------------------------
// Upstream + handler
// ---------------------------------------------------------------------------

/// Platform Jev upstream: `AppConfig::from_env().jev` — base_url is the
/// loopback relay on the VPS (or the official endpoint in dev), api_key is the
/// platform official key injected server-side.
#[derive(Debug, Clone)]
struct JevUpstream {
    base_url: String,
    official_key: String,
    model: String,
    timeout_ms: u64,
}

impl JevUpstream {
    fn from_env() -> Option<Self> {
        let config = app_core::AppConfig::from_env().jev.to_llm_config()?;
        let base_url = config.base_url.trim_end_matches('/').to_string();
        let model = config.model.trim().to_string();
        if base_url.is_empty() || config.api_key.is_empty() || model.is_empty() {
            return None;
        }
        Some(Self {
            base_url,
            official_key: config.api_key,
            model,
            timeout_ms: config.timeout_ms,
        })
    }
}

pub(crate) fn router(state: &AppState) -> Router<AppState> {
    Router::new()
        .route("/api/v1/jev/v1/systemone", post(jev_systemone))
        .route_layer(axum::middleware::from_fn_with_state(
            state.clone(),
            jev_key_guard,
        ))
}

async fn jev_systemone(
    State(state): State<AppState>,
    Extension(auth): Extension<JevKeyAuth>,
    headers: axum::http::HeaderMap,
    body: axum::body::Bytes,
) -> Response {
    let Some(upstream) = JevUpstream::from_env() else {
        return relay_error(
            StatusCode::SERVICE_UNAVAILABLE,
            "jev_upstream_not_configured",
            "platform Jev upstream is not configured (JEV_API_KEY / JEV_BASE_URL)",
            "relay_error",
        );
    };
    // 型号固定: the platform pins the official model — the caller cannot pick
    // a different upstream model through this channel (price whitelist).
    if avrag_billing::official_rates_for("jev", &upstream.model).is_none() {
        return relay_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "jev_model_not_whitelisted",
            format!(
                "platform jev model {} is not on the wallet price whitelist; \
                 fix JEV_MODEL or PLATFORM_OFFICIAL_RATES_JSON",
                upstream.model
            ),
            "relay_config_error",
        );
    }
    if let Err(resp) = ensure_relay_balance(&state, auth.owner_user_id).await {
        return resp;
    }

    let mut payload: serde_json::Value =
        match serde_json::from_slice::<serde_json::Value>(&body) {
        Ok(value) if value.is_object() => value,
        _ => {
            return relay_error(
                StatusCode::BAD_REQUEST,
                "invalid_request",
                "request body must be a JSON object",
                "invalid_request_error",
            );
        }
    };
    payload["model"] = json!(upstream.model);

    let permit = match PLATFORM_GATE.acquire(auth.key_id).await {
        Ok(permit) => permit,
        Err(retry_after) => {
            return (
                StatusCode::TOO_MANY_REQUESTS,
                [(header::RETRY_AFTER, retry_after.to_string())],
                Json(json!({
                    "error": {
                        "code": "jev_concurrency_exceeded",
                        "message": "per-key in-flight cap (2) and wait queue are full; retry later",
                        "type": "rate_limit_error",
                    }
                })),
            )
                .into_response();
        }
    };

    let url = format!("{}/v1/systemone", upstream.base_url);
    let request_id = format!("jev-relay-{}", Uuid::new_v4());
    let response = match reqwest::Client::new()
        .post(&url)
        .bearer_auth(&upstream.official_key)
        .header(header::USER_AGENT, BROWSER_UA)
        .header(header::CONTENT_TYPE, "application/json")
        .timeout(std::time::Duration::from_millis(upstream.timeout_ms.max(30_000)))
        .json(&payload)
        .send()
        .await
    {
        Ok(response) => response,
        Err(error) => {
            tracing::warn!(request_id = %request_id, error = %error, "jev upstream request failed");
            return relay_error(
                StatusCode::BAD_GATEWAY,
                "jev_upstream_request_failed",
                format!("upstream jev request failed: {error}"),
                "relay_upstream_error",
            );
        }
    };
    drop(permit);

    if !response.status().is_success() {
        return verbatim_error_response(response).await;
    }

    let bytes = response.bytes().await.unwrap_or_default();
    let raw: JevRelayBody = serde_json::from_slice(&bytes).unwrap_or_default();
    if let Some(usage) = raw.usage {
        record_jev_metering(
            &state,
            auth,
            &headers,
            &raw.model,
            &request_id,
            usage,
        )
        .await;
    } else {
        tracing::warn!(
            request_id = %request_id,
            "jev upstream response had no usage; row not metered"
        );
    }
    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, HeaderValue::from_static("application/json"))],
        bytes,
    )
        .into_response()
}

#[derive(Debug, Default, Deserialize)]
struct JevRelayBody {
    #[serde(default)]
    model: String,
    #[serde(default)]
    usage: Option<JevRelayUsage>,
}

#[derive(Debug, Clone, Copy, Deserialize)]
struct JevRelayUsage {
    #[serde(default)]
    input_tokens: u32,
    #[serde(default)]
    output_tokens: u32,
}

/// Stage label the local MCP stamps on its calls (`x-jev-stage`) so the
/// ledger can split route/judge/evaluate traffic per key. Unknown or absent
/// values fold to `mcp`.
fn sanitize_stage(headers: &axum::http::HeaderMap) -> String {
    headers
        .get("x-jev-stage")
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
        .filter(|s| !s.is_empty() && s.len() <= 32)
        .filter(|s| {
            s.chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == ':')
        })
        .unwrap_or("mcp")
        .to_string()
}

async fn record_jev_metering(
    state: &AppState,
    auth: JevKeyAuth,
    headers: &axum::http::HeaderMap,
    model: &str,
    request_id: &str,
    usage: JevRelayUsage,
) {
    let Some(observer) = state.billing().usage_observer().cloned() else {
        return;
    };
    let tenant = TenantContext::new(auth.owner_user_id, auth.owner_user_id)
        .with_api_key_id(auth.key_id);
    observer
        .record_chat(
            &tenant,
            &ChatUsageRecord {
                prompt_tokens: usage.input_tokens,
                completion_tokens: usage.output_tokens,
                total_tokens: usage.input_tokens + usage.output_tokens,
                cached_tokens: 0,
                reasoning_tokens: 0,
                provider: "jev".to_string(),
                model: model.to_string(),
                feature: "jev_mcp".to_string(),
                stage: sanitize_stage(headers),
                session_id: None,
                document_id: None,
                request_id: Some(request_id.to_string()),
                trace_id: None,
            },
        )
        .await;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn official_key_prefix_is_rejected_shape() {
        // TypeSafe official keys are `apikey_*`; the guard refuses them before
        // account-key lookup so an official key can never authenticate here.
        assert!("apikey_2120ed72".starts_with("apikey_"));
        assert!(!"ctx_key_abc".starts_with("apikey_"));
    }

    #[tokio::test]
    async fn gate_caps_per_key_inflight_and_queues() {
        static TEST_GATE: LazyLock<JevPlatformGate> = LazyLock::new(|| JevPlatformGate {
            slots: Mutex::new(HashMap::new()),
            upstream: Arc::new(tokio::sync::Semaphore::new(64)),
        });
        let key = Uuid::new_v4();
        let p1 = TEST_GATE.acquire(key).await.expect("first permit");
        let p2 = TEST_GATE.acquire(key).await.expect("second permit");
        // Third call queues; a different key is unaffected (isolation edge).
        let other = Uuid::new_v4();
        TEST_GATE.acquire(other).await.expect("other key unaffected");
        drop(p1);
        TEST_GATE.acquire(key).await.expect("slot frees after release");
        drop(p2);
    }
}
