use crate::conversation_api::{encode_path_segment, trim_base_url};
use crate::transport::TransportError;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BillingPlanQuota {
    pub metric_type: String,
    pub soft_limit: Option<i64>,
    pub hard_limit: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BillingPlan {
    pub plan_id: String,
    pub name: String,
    pub description: String,
    pub price_label_cny: String,
    #[serde(default)]
    pub price_label_usd: String,
    pub interval: String,
    // 后端恒定输出；缺省按可购处理，避免旧适配器静默禁掉购买入口。
    #[serde(default = "default_checkout_available")]
    pub checkout_available: bool,
    #[serde(default)]
    pub current: bool,
    #[serde(default)]
    pub quotas: Vec<BillingPlanQuota>,
}

fn default_checkout_available() -> bool {
    true
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BillingPlansResponse {
    pub plans: Vec<BillingPlan>,
    #[serde(default)]
    pub current_plan_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WalletBalanceResponse {
    pub user_id: String,
    pub balance_fen: i64,
    pub lifetime_paid_topup_fen: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TopupPack {
    pub pack_id: String,
    pub amount_fen: i64,
    pub amount_yuan: i64,
    pub label_cny: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckoutRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plan_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub topup_pack_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckoutResponse {
    pub url: String,
    pub session_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BillingOrderStatusResponse {
    pub order_id: String,
    pub status: String, // "pending" | "paid"
    pub plan_id: String,
}

pub fn billing_plans_url(base_url: &str) -> String {
    format!("{}/api/v1/billing/plans", trim_base_url(base_url))
}

pub fn wallet_balance_url(base_url: &str) -> String {
    format!("{}/api/v1/billing/wallet", trim_base_url(base_url))
}

pub fn topup_packs_url(base_url: &str) -> String {
    format!("{}/api/v1/billing/wallet/topup-packs", trim_base_url(base_url))
}

pub fn checkout_session_url(base_url: &str) -> String {
    format!("{}/api/v1/billing/checkout-session", trim_base_url(base_url))
}

pub fn order_status_url(base_url: &str, order_id: &str) -> String {
    format!(
        "{}/api/v1/billing/orders/{}",
        trim_base_url(base_url),
        encode_path_segment(order_id)
    )
}

// 2026-09-26: the backend wraps every billing payload in the
// `{success, data}` envelope, but these parsers deserialized the raw body —
// so `/pricing` failed with "invalid type: map, expected a sequence" and the
// wallet showed "余额 未知". They now share `parse_direct_or_envelope`
// (defined below), which accepts both shapes.
pub fn parse_billing_plans(body: &[u8]) -> Result<BillingPlansResponse, TransportError> {
    parse_direct_or_envelope(body)
}

pub fn parse_wallet_balance(body: &[u8]) -> Result<WalletBalanceResponse, TransportError> {
    parse_direct_or_envelope(body)
}

pub fn parse_topup_packs(body: &[u8]) -> Result<Vec<TopupPack>, TransportError> {
    parse_direct_or_envelope(body)
}

pub fn parse_checkout_response(body: &[u8]) -> Result<CheckoutResponse, TransportError> {
    parse_direct_or_envelope(body)
}

pub fn parse_order_status(body: &[u8]) -> Result<BillingOrderStatusResponse, TransportError> {
    parse_direct_or_envelope(body)
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UsageWindowBucket {
    pub used: f64,
    pub limit: f64,
    #[serde(default)]
    pub used_tokens_approx: Option<f64>,
    #[serde(default)]
    pub limit_tokens_approx: Option<f64>,
    pub percentage: f64,
    pub reset_at: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LimitHits {
    pub rolling_5h: bool,
    pub rolling_7d: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UsageWindowResponse {
    pub plan_id: String,
    #[serde(default)]
    pub margin_multiplier: Option<f64>,
    pub rolling_5h: UsageWindowBucket,
    pub rolling_7d: UsageWindowBucket,
    pub soft_limit_hit: LimitHits,
    pub hard_limit_hit: LimitHits,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DailyUsage {
    pub date: String,
    pub tokens: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UsageHistoryResponse {
    pub daily: Vec<DailyUsage>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UsageForecastResponse {
    pub current_plan: String,
    pub avg_30d_tokens: i64,
    pub projected_30d_tokens: i64,
    pub current_limit_7d: i64,
    pub upgrade_recommended: bool,
    #[serde(default)]
    pub suggestion_zh: String,
    #[serde(default)]
    pub suggestion_en: String,
}

pub fn usage_window_url(base_url: &str) -> String {
    format!("{}/api/v1/billing/usage/window", trim_base_url(base_url))
}

pub fn usage_history_url(base_url: &str, days: u32) -> String {
    format!(
        "{}/api/v1/billing/usage/history?days={days}",
        trim_base_url(base_url)
    )
}

pub fn usage_forecast_url(base_url: &str) -> String {
    format!("{}/api/v1/billing/usage/forecast", trim_base_url(base_url))
}

pub fn parse_usage_window(body: &[u8]) -> Result<UsageWindowResponse, TransportError> {
    parse_direct_or_envelope(body)
}

pub fn parse_usage_history(body: &[u8]) -> Result<UsageHistoryResponse, TransportError> {
    parse_direct_or_envelope(body)
}

pub fn parse_usage_forecast(body: &[u8]) -> Result<UsageForecastResponse, TransportError> {
    parse_direct_or_envelope(body)
}

/// Accepts both payload shapes the billing routes can return: the
/// `ApiResponse` envelope the transport layer produces (`{success, data}`
/// — the shape `/api/v1/billing/*` actually sends) and a bare object
/// (older/adapter responses). `ok` is the admin-API spelling of `success`;
/// either marker with a `data` member means the payload is nested.
fn parse_direct_or_envelope<T: serde::de::DeserializeOwned>(
    body: &[u8],
) -> Result<T, TransportError> {
    if let Ok(value) = serde_json::from_slice::<serde_json::Value>(body) {
        let marked = value.get("ok").and_then(serde_json::Value::as_bool) == Some(true)
            || value.get("success").and_then(serde_json::Value::as_bool) == Some(true);
        if marked
            && let Some(data) = value.get("data")
        {
            return serde_json::from_value(data.clone()).map_err(TransportError::from);
        }
        serde_json::from_value(value).map_err(TransportError::from)
    } else {
        serde_json::from_slice(body).map_err(TransportError::from)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The live `/api/v1/billing/*` shape: `ApiResponse::success` serializes
    /// `{success, data, ok}`-style envelopes that the raw deserializer used
    /// to reject (E2E g5-live-smoke J3).
    const PLANS_ENVELOPE: &str = r#"{"success":true,"data":{"plans":[
        {"plan_id":"free","name":"Free","description":"d","price_label_cny":"",
         "interval":"month","current":true}
    ],"current_plan_id":"free"}}"#;

    #[test]
    fn plans_parse_unwraps_success_envelope() {
        let parsed: BillingPlansResponse = parse_billing_plans(PLANS_ENVELOPE.as_bytes())
            .expect("envelope must unwrap");
        assert_eq!(parsed.current_plan_id, "free");
        assert_eq!(parsed.plans.len(), 1);
        assert_eq!(parsed.plans[0].plan_id, "free");
    }

    #[test]
    fn plans_parse_accepts_ok_spelling_envelope() {
        let body = PLANS_ENVELOPE.replace("\"success\"", "\"ok\"");
        let parsed: BillingPlansResponse =
            parse_billing_plans(body.as_bytes()).expect("ok spelling must unwrap");
        assert_eq!(parsed.plans.len(), 1);
    }

    #[test]
    fn plans_parse_still_accepts_bare_object() {
        let bare = r#"{"plans":[{"plan_id":"free","name":"Free","description":"d",
            "price_label_cny":"","interval":"month"}],"current_plan_id":"free"}"#;
        let parsed: BillingPlansResponse =
            parse_billing_plans(bare.as_bytes()).expect("bare object must still parse");
        assert_eq!(parsed.plans.len(), 1);
    }

    #[test]
    fn wallet_parse_unwraps_envelope() {
        let body = r#"{"success":true,"data":{"user_id":"u1","balance_fen":100000,
            "lifetime_paid_topup_fen":0}}"#;
        let parsed: WalletBalanceResponse =
            parse_wallet_balance(body.as_bytes()).expect("wallet envelope must unwrap");
        assert_eq!(parsed.balance_fen, 100000);
        assert_eq!(parsed.user_id, "u1");
    }

    #[test]
    fn topup_packs_parse_unwraps_array_in_data() {
        // The regression signature: `plans` inside `data` is an array, but the
        // top level is a map — deserializing the raw body demanded a sequence.
        let body = r#"{"success":true,"data":[{"pack_id":"p1","amount_fen":5000,
            "amount_yuan":50,"label_cny":"¥50"}]}"#;
        let packs: Vec<TopupPack> =
            parse_topup_packs(body.as_bytes()).expect("array-in-data must unwrap");
        assert_eq!(packs.len(), 1);
        assert_eq!(packs[0].pack_id, "p1");
    }
}
