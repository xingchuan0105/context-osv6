//! Stateless Semdex payment proxy.
//!
//! Semdex owns `semdex_subscriptions` in its own database. This module signs
//! one-time Alipay `trade.precreate` QR orders, queries their status, and
//! verifies async notifications. It deliberately has no Semdex tables.
//!
//! The `agreement`/`charge`/`unsign` routes are the legacy cycle-deduction
//! surface. Semdex no longer schedules charges; they stay only so an old
//! deployment can still unsign an existing agreement during migration.
//!
//! Caller authentication is a service secret, not a user session: the Semdex
//! backend is the only caller and must never let a browser choose amount_fen.

use app_bootstrap::AppState;
use avrag_billing::{AlipayClient, BillingConfig};
use axum::{
    Json, Router,
    body::Bytes,
    extract::State,
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::post,
};
use serde::Deserialize;
use serde_json::json;

pub(crate) fn router() -> Router<AppState> {
    Router::new()
        .route("/precreate", post(precreate))
        .route("/query", post(query))
        .route("/agreement", post(agreement))
        .route("/charge", post(charge))
        .route("/unsign", post(unsign))
        .route("/verify-notify", post(verify_notify))
}

#[derive(Debug, Deserialize)]
struct PrecreateRequest {
    out_trade_no: String,
    amount_fen: i64,
    subject: String,
    notify_url: String,
}

#[derive(Debug, Deserialize)]
struct QueryRequest {
    out_trade_no: String,
}

#[derive(Debug, Deserialize)]
struct AgreementRequest {
    external_agreement_no: String,
    amount_fen: i64,
    #[serde(default = "default_period_months")]
    period_months: u32,
    #[serde(default = "default_sign_scene")]
    sign_scene: String,
    return_url: String,
    notify_url: String,
}

fn default_period_months() -> u32 {
    1
}

fn default_sign_scene() -> String {
    std::env::var("SEMDEX_ALIPAY_SIGN_SCENE")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| "INDUSTRY|GENERAL".to_string())
}

#[derive(Debug, Deserialize)]
struct ChargeRequest {
    agreement_no: String,
    out_trade_no: String,
    amount_fen: i64,
    subject: String,
    notify_url: String,
}

#[derive(Debug, Deserialize)]
struct UnsignRequest {
    agreement_no: String,
    notify_url: String,
}

fn proxy_error(status: StatusCode, code: &str, message: &str) -> Response {
    (
        status,
        Json(json!({"success": false, "error": {"code": code, "message": message}})),
    )
        .into_response()
}

fn constant_time_eq(left: &str, right: &str) -> bool {
    let left = left.as_bytes();
    let right = right.as_bytes();
    if left.is_empty() || left.len() != right.len() {
        return false;
    }
    left.iter()
        .zip(right)
        .fold(0u8, |acc, (a, b)| acc | (a ^ b))
        == 0
}

fn guard(headers: &HeaderMap) -> Result<(), Response> {
    let expected = std::env::var("SEMDEX_PROXY_SECRET").unwrap_or_default();
    if expected.trim().is_empty() {
        return Err(proxy_error(
            StatusCode::SERVICE_UNAVAILABLE,
            "semdex_proxy_unconfigured",
            "SEMDEX_PROXY_SECRET is not configured",
        ));
    }
    let provided = headers
        .get("x-semdex-proxy-secret")
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default();
    if !constant_time_eq(expected.as_str(), provided) {
        return Err(proxy_error(
            StatusCode::UNAUTHORIZED,
            "semdex_proxy_unauthorized",
            "invalid Semdex proxy secret",
        ));
    }
    Ok(())
}

fn valid_http_url(value: &str) -> bool {
    value.starts_with("https://") || value.starts_with("http://")
}

fn valid_amount(amount_fen: i64) -> bool {
    (1..=10_000_00).contains(&amount_fen)
}

fn valid_out_trade_no(value: &str) -> bool {
    let value = value.trim();
    !value.is_empty()
        && value.len() <= 64
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

fn fen_to_yuan(amount_fen: i64) -> String {
    format!("{}.{:02}", amount_fen / 100, amount_fen % 100)
}

async fn precreate(
    State(_state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<PrecreateRequest>,
) -> Response {
    if let Err(response) = guard(&headers) {
        return response;
    }
    if !valid_out_trade_no(&body.out_trade_no)
        || !valid_amount(body.amount_fen)
        || body.subject.trim().is_empty()
        || body.subject.len() > 128
        || !valid_http_url(&body.notify_url)
    {
        return proxy_error(
            StatusCode::BAD_REQUEST,
            "invalid_request",
            "invalid precreate request",
        );
    }
    let client = client();
    if !client.enabled() {
        return proxy_error(
            StatusCode::SERVICE_UNAVAILABLE,
            "alipay_unconfigured",
            "Alipay is not configured",
        );
    }
    match client
        .create_precreate_order(
            &fen_to_yuan(body.amount_fen),
            body.subject.trim(),
            body.out_trade_no.trim(),
            body.notify_url.trim(),
        )
        .await
    {
        Ok(qr_code) => Json(json!({
            "success": true,
            "out_trade_no": body.out_trade_no.trim(),
            "amount_fen": body.amount_fen,
            "qr_code": qr_code,
        }))
        .into_response(),
        Err(error) => proxy_error(
            StatusCode::BAD_GATEWAY,
            "alipay_precreate_failed",
            &error.to_string(),
        ),
    }
}

async fn query(
    State(_state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<QueryRequest>,
) -> Response {
    if let Err(response) = guard(&headers) {
        return response;
    }
    if !valid_out_trade_no(&body.out_trade_no) {
        return proxy_error(
            StatusCode::BAD_REQUEST,
            "invalid_request",
            "invalid query request",
        );
    }
    let client = client();
    if !client.enabled() {
        return proxy_error(
            StatusCode::SERVICE_UNAVAILABLE,
            "alipay_unconfigured",
            "Alipay is not configured",
        );
    }
    match client.query_trade(body.out_trade_no.trim()).await {
        Ok(Some((trade_status, amount_fen))) => Json(json!({
            "success": true,
            "found": true,
            "trade_status": trade_status,
            "amount_fen": amount_fen,
        }))
        .into_response(),
        Ok(None) => Json(json!({"success": true, "found": false})).into_response(),
        Err(error) => proxy_error(
            StatusCode::BAD_GATEWAY,
            "alipay_query_failed",
            &error.to_string(),
        ),
    }
}

fn client() -> AlipayClient {
    AlipayClient::new(BillingConfig::from_env())
}

async fn agreement(
    State(_state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<AgreementRequest>,
) -> Response {
    if let Err(response) = guard(&headers) {
        return response;
    }
    if body.external_agreement_no.trim().is_empty()
        || body.external_agreement_no.len() > 64
        || !valid_amount(body.amount_fen)
        || !valid_http_url(&body.return_url)
        || !valid_http_url(&body.notify_url)
    {
        return proxy_error(
            StatusCode::BAD_REQUEST,
            "invalid_request",
            "invalid agreement request",
        );
    }
    let client = client();
    if !client.enabled() {
        return proxy_error(
            StatusCode::SERVICE_UNAVAILABLE,
            "alipay_unconfigured",
            "Alipay is not configured",
        );
    }
    match client
        .agreement_sign_url(
            body.external_agreement_no.trim(),
            body.amount_fen,
            body.period_months.max(1),
            body.sign_scene.trim(),
            body.return_url.trim(),
            body.notify_url.trim(),
        )
        .await
    {
        Ok(url) => Json(json!({"success": true, "url": url})).into_response(),
        Err(error) => proxy_error(
            StatusCode::BAD_GATEWAY,
            "alipay_agreement_failed",
            &error.to_string(),
        ),
    }
}

async fn charge(
    State(_state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<ChargeRequest>,
) -> Response {
    if let Err(response) = guard(&headers) {
        return response;
    }
    if body.agreement_no.trim().is_empty()
        || body.out_trade_no.trim().is_empty()
        || body.subject.trim().is_empty()
        || !valid_amount(body.amount_fen)
        || !valid_http_url(&body.notify_url)
    {
        return proxy_error(
            StatusCode::BAD_REQUEST,
            "invalid_request",
            "invalid charge request",
        );
    }
    let client = client();
    if !client.enabled() {
        return proxy_error(
            StatusCode::SERVICE_UNAVAILABLE,
            "alipay_unconfigured",
            "Alipay is not configured",
        );
    }
    match client
        .pay_with_agreement(
            body.agreement_no.trim(),
            body.out_trade_no.trim(),
            body.amount_fen,
            body.subject.trim(),
            body.notify_url.trim(),
        )
        .await
    {
        Ok(response) => Json(json!({"success": true, "response": response})).into_response(),
        Err(error) => proxy_error(
            StatusCode::BAD_GATEWAY,
            "alipay_charge_failed",
            &error.to_string(),
        ),
    }
}

async fn unsign(
    State(_state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<UnsignRequest>,
) -> Response {
    if let Err(response) = guard(&headers) {
        return response;
    }
    if body.agreement_no.trim().is_empty() || !valid_http_url(&body.notify_url) {
        return proxy_error(
            StatusCode::BAD_REQUEST,
            "invalid_request",
            "invalid unsign request",
        );
    }
    let client = client();
    if !client.enabled() {
        return proxy_error(
            StatusCode::SERVICE_UNAVAILABLE,
            "alipay_unconfigured",
            "Alipay is not configured",
        );
    }
    match client
        .unsign_agreement(body.agreement_no.trim(), body.notify_url.trim())
        .await
    {
        Ok(response) => Json(json!({"success": true, "response": response})).into_response(),
        Err(error) => proxy_error(
            StatusCode::BAD_GATEWAY,
            "alipay_unsign_failed",
            &error.to_string(),
        ),
    }
}

async fn verify_notify(
    State(_state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if let Err(response) = guard(&headers) {
        return response;
    }
    let client = client();
    if !client.enabled() {
        return proxy_error(
            StatusCode::SERVICE_UNAVAILABLE,
            "alipay_unconfigured",
            "Alipay is not configured",
        );
    }
    match client.verify_notify(&body) {
        Ok(event) => Json(json!({"success": true, "event": event})).into_response(),
        Err(error) => proxy_error(
            StatusCode::BAD_REQUEST,
            "alipay_notify_invalid",
            &error.to_string(),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn proxy_secret_comparison_is_exact() {
        assert!(constant_time_eq("abc", "abc"));
        assert!(!constant_time_eq("abc", "abd"));
        assert!(!constant_time_eq("abc", "ab"));
        assert!(!constant_time_eq("", ""));
    }

    #[test]
    fn amounts_and_urls_are_bounded() {
        assert!(valid_amount(1));
        assert!(valid_amount(1990));
        assert!(!valid_amount(0));
        assert!(!valid_amount(10_000_01));
        assert!(valid_http_url("https://example.test/notify"));
        assert!(!valid_http_url("javascript:alert(1)"));
        assert!(!valid_http_url("//example.test"));
    }

    #[test]
    fn trade_numbers_are_restricted_to_provider_safe_characters() {
        assert!(valid_out_trade_no("ord_0123456789ab"));
        assert!(valid_out_trade_no("renew-abc_1"));
        assert!(!valid_out_trade_no(""));
        assert!(!valid_out_trade_no("ord 1"));
        assert!(!valid_out_trade_no("ord<1>"));
        assert!(!valid_out_trade_no(&"a".repeat(65)));
    }

    #[test]
    fn fen_is_formatted_as_two_decimal_yuan() {
        assert_eq!(fen_to_yuan(1990), "19.90");
        assert_eq!(fen_to_yuan(89000), "890.00");
        assert_eq!(fen_to_yuan(5), "0.05");
    }
}
