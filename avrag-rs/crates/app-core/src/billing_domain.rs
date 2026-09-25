use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub const PLAN_FREE: &str = "free";
pub const PLAN_PRO: &str = "pro";
pub const PLAN_PLUS: &str = "plus";
/// ADR-0010 §2.1 / §7.4: annual share-slot SKU (~10 months price).
pub const PLAN_PLUS_ANNUAL: &str = "plus_annual";
pub const PLAN_PRO_ANNUAL: &str = "pro_annual";
/// Annual price months equivalent (default 10).
pub const ANNUAL_PRICE_MONTHS: f64 = 10.0;
pub const PLAN_DESKTOP_STANDARD: &str = "desktop-standard";
pub const PLAN_DESKTOP_PRO: &str = "desktop-pro";

pub fn is_desktop_license_plan(plan_id: &str) -> bool {
    matches!(
        plan_id.trim(),
        PLAN_DESKTOP_STANDARD | PLAN_DESKTOP_PRO | "standard" | "desktop_pro"
    ) || plan_id.trim().starts_with("desktop-")
}

/// Normalize annual SKUs to monthly share quota base plan.
pub fn base_plan_for_share_quota(plan_id: &str) -> &str {
    match plan_id.trim() {
        PLAN_PLUS_ANNUAL => PLAN_PLUS,
        PLAN_PRO_ANNUAL => PLAN_PRO,
        other => other,
    }
}

/// Alipay subscription period length in days (ADR-0010 annual = 365).
pub fn alipay_subscription_period_days(plan_id: &str) -> i32 {
    let p = plan_id.trim().to_ascii_lowercase();
    if p.ends_with("_annual") || p.contains("annual") {
        365
    } else {
        30
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alipay_period_annual_is_365() {
        assert_eq!(alipay_subscription_period_days("plus_annual"), 365);
        assert_eq!(alipay_subscription_period_days("pro_annual"), 365);
        assert_eq!(alipay_subscription_period_days("PLUS_ANNUAL"), 365);
    }

    #[test]
    fn alipay_period_monthly_is_30() {
        assert_eq!(alipay_subscription_period_days("plus"), 30);
        assert_eq!(alipay_subscription_period_days("pro"), 30);
        assert_eq!(alipay_subscription_period_days("free"), 30);
    }

    #[test]
    fn base_plan_maps_annual() {
        assert_eq!(base_plan_for_share_quota("plus_annual"), "plus");
        assert_eq!(base_plan_for_share_quota("pro_annual"), "pro");
        assert_eq!(base_plan_for_share_quota("plus"), "plus");
    }
}
pub const STATUS_ACTIVE: &str = "active";
pub const STATUS_CANCELED: &str = "canceled";
pub const STATUS_PAST_DUE: &str = "past_due";
pub const STATUS_UNPAID: &str = "unpaid";
pub const ADMIN_ROLE_SUPER: &str = "super_admin";

#[derive(Clone, Debug, Default)]
pub struct BillingConfig {
    /// Residual label fields (display only; not Stripe API).
    pub billing_price_label_pro: String,
    pub billing_price_label_plus: String,
    pub public_app_base_url: String,

    // Creem Config (international cards — primary non-CN checkout)
    pub creem_api_key: String,
    pub creem_webhook_secret: String,
    pub creem_price_pro: String,
    pub creem_price_plus: String,
    pub creem_price_pro_annual: String,
    pub creem_price_plus_annual: String,
    pub creem_product_pro: String,
    pub creem_product_plus: String,
    pub creem_product_pro_annual: String,
    pub creem_product_plus_annual: String,
    pub creem_product_desktop_standard: String,
    pub creem_product_desktop_pro: String,
    /// Optional Creem one-time product ids for wallet top-up packs (ADR-0010 PR5).
    pub creem_product_topup_50: String,
    pub creem_product_topup_100: String,
    pub creem_product_topup_200: String,

    // Alipay Config
    pub alipay_app_id: String,
    pub alipay_private_key: String,
    pub alipay_public_key: String,
    pub alipay_gateway_url: String,
    pub alipay_notify_url: Option<String>,
    pub alipay_price_pro: String,
    pub alipay_price_plus: String,
    pub alipay_price_pro_annual: String,
    pub alipay_price_plus_annual: String,
    pub alipay_price_desktop_standard: String,
    pub alipay_price_desktop_pro: String,
}

impl BillingConfig {
    pub fn from_env() -> Self {
        Self {
            billing_price_label_pro: std::env::var("BILLING_PRICE_LABEL_PRO")
                .unwrap_or_else(|_| "¥129 / 月 · $19 / 月".to_string()),
            billing_price_label_plus: std::env::var("BILLING_PRICE_LABEL_PLUS")
                .or_else(|_| std::env::var("BILLING_PRICE_LABEL_ENTERPRISE"))
                .unwrap_or_else(|_| "¥49 / 月 · $9 / 月".to_string()),
            // Prefer PUBLIC_APP_BASE_URL; fall back to AVRAG_PUBLIC_BASE_URL (same value on
            // product hosts) so Creem success_url is never the localhost default in prod.
            public_app_base_url: std::env::var("PUBLIC_APP_BASE_URL")
                .or_else(|_| std::env::var("AVRAG_PUBLIC_BASE_URL"))
                .unwrap_or_else(|_| "http://127.0.0.1:3000".to_string())
                .trim_end_matches('/')
                .to_string(),

            // Creem Config
            creem_api_key: std::env::var("CREEM_API_KEY").unwrap_or_default(),
            creem_webhook_secret: std::env::var("CREEM_WEBHOOK_SECRET").unwrap_or_default(),
            creem_product_pro: std::env::var("CREEM_PRODUCT_PRO").unwrap_or_default(),
            creem_product_plus: std::env::var("CREEM_PRODUCT_PLUS").unwrap_or_default(),
            creem_product_desktop_standard: std::env::var("CREEM_PRODUCT_DESKTOP_STANDARD")
                .unwrap_or_default(),
            creem_product_desktop_pro: std::env::var("CREEM_PRODUCT_DESKTOP_PRO")
                .unwrap_or_default(),
            creem_product_topup_50: std::env::var("CREEM_PRODUCT_TOPUP_50").unwrap_or_default(),
            creem_product_topup_100: std::env::var("CREEM_PRODUCT_TOPUP_100").unwrap_or_default(),
            creem_product_topup_200: std::env::var("CREEM_PRODUCT_TOPUP_200").unwrap_or_default(),
            creem_price_pro: std::env::var("CREEM_PRICE_PRO")
                .unwrap_or_else(|_| "19.00".to_string()),
            creem_price_plus: std::env::var("CREEM_PRICE_PLUS")
                .unwrap_or_else(|_| "9.00".to_string()),
            creem_price_pro_annual: std::env::var("CREEM_PRICE_PRO_ANNUAL").unwrap_or_default(),
            creem_price_plus_annual: std::env::var("CREEM_PRICE_PLUS_ANNUAL").unwrap_or_default(),
            creem_product_pro_annual: std::env::var("CREEM_PRODUCT_PRO_ANNUAL").unwrap_or_default(),
            creem_product_plus_annual: std::env::var("CREEM_PRODUCT_PLUS_ANNUAL")
                .unwrap_or_default(),

            // Alipay Config
            alipay_app_id: std::env::var("ALIPAY_APP_ID").unwrap_or_default(),
            alipay_private_key: std::env::var("ALIPAY_PRIVATE_KEY").unwrap_or_default(),
            alipay_public_key: std::env::var("ALIPAY_PUBLIC_KEY").unwrap_or_default(),
            alipay_gateway_url: std::env::var("ALIPAY_GATEWAY_URL").unwrap_or_else(|_| {
                "https://openapi-sandbox.dl.alipaydev.com/gateway.do".to_string()
            }),
            alipay_notify_url: std::env::var("ALIPAY_NOTIFY_URL")
                .ok()
                .filter(|s| !s.trim().is_empty()),
            alipay_price_pro: std::env::var("ALIPAY_PRICE_PRO")
                .unwrap_or_else(|_| "129.00".to_string()),
            alipay_price_plus: std::env::var("ALIPAY_PRICE_PLUS")
                .unwrap_or_else(|_| "49.00".to_string()),
            alipay_price_pro_annual: std::env::var("ALIPAY_PRICE_PRO_ANNUAL").unwrap_or_default(),
            alipay_price_plus_annual: std::env::var("ALIPAY_PRICE_PLUS_ANNUAL")
                .unwrap_or_default(),
            alipay_price_desktop_standard: std::env::var("ALIPAY_PRICE_DESKTOP_STANDARD")
                .unwrap_or_else(|_| "299.00".to_string()),
            alipay_price_desktop_pro: std::env::var("ALIPAY_PRICE_DESKTOP_PRO")
                .unwrap_or_else(|_| "699.00".to_string()),
        }
    }

    fn annual_from_monthly(monthly: &str) -> String {
        monthly
            .trim()
            .parse::<f64>()
            .map(|m| format!("{:.2}", m * ANNUAL_PRICE_MONTHS))
            .unwrap_or_else(|_| monthly.to_string())
    }

    pub fn alipay_price_plus_annual_effective(&self) -> String {
        if self.alipay_price_plus_annual.trim().is_empty() {
            Self::annual_from_monthly(&self.alipay_price_plus)
        } else {
            self.alipay_price_plus_annual.trim().to_string()
        }
    }

    pub fn alipay_price_pro_annual_effective(&self) -> String {
        if self.alipay_price_pro_annual.trim().is_empty() {
            Self::annual_from_monthly(&self.alipay_price_pro)
        } else {
            self.alipay_price_pro_annual.trim().to_string()
        }
    }

    pub fn creem_price_plus_annual_effective(&self) -> String {
        if self.creem_price_plus_annual.trim().is_empty() {
            Self::annual_from_monthly(&self.creem_price_plus)
        } else {
            self.creem_price_plus_annual.trim().to_string()
        }
    }

    pub fn creem_price_pro_annual_effective(&self) -> String {
        if self.creem_price_pro_annual.trim().is_empty() {
            Self::annual_from_monthly(&self.creem_price_pro)
        } else {
            self.creem_price_pro_annual.trim().to_string()
        }
    }

    /// Product payment providers: Creem + Alipay only (Stripe removed 2026-07-13).
    pub fn creem_enabled(&self) -> bool {
        !self.creem_api_key.trim().is_empty()
    }

    pub fn alipay_enabled(&self) -> bool {
        !self.alipay_app_id.trim().is_empty()
    }

    pub fn alipay_price_plus(&self) -> &str {
        &self.alipay_price_plus
    }

    pub fn alipay_price_pro(&self) -> &str {
        &self.alipay_price_pro
    }

    pub fn creem_checkout_price_for_plan(&self, plan_id: &str) -> Option<String> {
        match plan_id.trim() {
            PLAN_PRO if !self.creem_price_pro.trim().is_empty() => {
                Some(self.creem_price_pro.clone())
            }
            PLAN_PLUS if !self.creem_price_plus.trim().is_empty() => {
                Some(self.creem_price_plus.clone())
            }
            PLAN_PRO_ANNUAL => {
                let p = self.creem_price_pro_annual_effective();
                if p.is_empty() { None } else { Some(p) }
            }
            PLAN_PLUS_ANNUAL => {
                let p = self.creem_price_plus_annual_effective();
                if p.is_empty() { None } else { Some(p) }
            }
            _ => None,
        }
    }

    pub fn creem_checkout_product_for_plan(&self, plan_id: &str) -> Option<&str> {
        match plan_id.trim() {
            PLAN_PRO if !self.creem_product_pro.trim().is_empty() => {
                Some(self.creem_product_pro.as_str())
            }
            PLAN_PLUS if !self.creem_product_plus.trim().is_empty() => {
                Some(self.creem_product_plus.as_str())
            }
            PLAN_PRO_ANNUAL if !self.creem_product_pro_annual.trim().is_empty() => {
                Some(self.creem_product_pro_annual.as_str())
            }
            PLAN_PLUS_ANNUAL if !self.creem_product_plus_annual.trim().is_empty() => {
                Some(self.creem_product_plus_annual.as_str())
            }
            // ADR-0010 B6: desktop license SKUs no longer sold.
            PLAN_DESKTOP_STANDARD | PLAN_DESKTOP_PRO => None,
            _ => None,
        }
    }

    /// Creem product id for a wallet top-up pack (`topup_50` / `topup_100` / `topup_200`).
    pub fn creem_checkout_product_for_topup_pack(&self, pack_id: &str) -> Option<&str> {
        match pack_id.trim() {
            crate::wallet_domain::TOPUP_PACK_50 if !self.creem_product_topup_50.trim().is_empty() => {
                Some(self.creem_product_topup_50.as_str())
            }
            crate::wallet_domain::TOPUP_PACK_100
                if !self.creem_product_topup_100.trim().is_empty() =>
            {
                Some(self.creem_product_topup_100.as_str())
            }
            crate::wallet_domain::TOPUP_PACK_200
                if !self.creem_product_topup_200.trim().is_empty() =>
            {
                Some(self.creem_product_topup_200.as_str())
            }
            _ => None,
        }
    }

    pub fn alipay_checkout_price_for_plan(&self, plan_id: &str) -> Option<String> {
        match plan_id.trim() {
            PLAN_PRO if !self.alipay_price_pro.trim().is_empty() => {
                Some(self.alipay_price_pro.clone())
            }
            PLAN_PLUS if !self.alipay_price_plus.trim().is_empty() => {
                Some(self.alipay_price_plus.clone())
            }
            PLAN_PRO_ANNUAL => Some(self.alipay_price_pro_annual_effective()),
            PLAN_PLUS_ANNUAL => Some(self.alipay_price_plus_annual_effective()),
            // ADR-0010 B6: desktop license SKUs no longer sold.
            PLAN_DESKTOP_STANDARD | PLAN_DESKTOP_PRO => None,
            _ => None,
        }
    }

    pub fn checkout_available(&self, plan_id: &str) -> bool {
        if plan_id.trim() == PLAN_FREE || is_desktop_license_plan(plan_id) {
            return false;
        }
        (self.creem_enabled() && self.creem_checkout_product_for_plan(plan_id).is_some())
            || (self.alipay_enabled() && self.alipay_checkout_price_for_plan(plan_id).is_some())
    }

    pub fn default_checkout_provider(&self) -> BillingProvider {
        if self.creem_enabled() {
            BillingProvider::Creem
        } else if self.alipay_enabled() {
            BillingProvider::Alipay
        } else {
            BillingProvider::Creem
        }
    }

    pub fn price_label_for_plan(&self, plan_id: &str) -> String {
        match plan_id.trim() {
            PLAN_FREE => "Free".to_string(),
            PLAN_PLUS | PLAN_PRO | PLAN_PLUS_ANNUAL | PLAN_PRO_ANNUAL => format!(
                "{} · {}",
                self.price_label_cny_for_plan(plan_id),
                self.price_label_usd_for_plan(plan_id)
            ),
            _ => String::new(),
        }
    }

    /// CNY price label sourced from `ALIPAY_PRICE_*`.
    pub fn price_label_cny_for_plan(&self, plan_id: &str) -> String {
        match plan_id.trim() {
            PLAN_PLUS => format!("¥{} / 月", self.alipay_price_plus.trim()),
            PLAN_PRO => format!("¥{} / 月", self.alipay_price_pro.trim()),
            PLAN_PLUS_ANNUAL => format!("¥{} / 年", self.alipay_price_plus_annual_effective()),
            PLAN_PRO_ANNUAL => format!("¥{} / 年", self.alipay_price_pro_annual_effective()),
            _ => String::new(),
        }
    }

    /// USD price label sourced from `CREEM_PRICE_*`.
    pub fn price_label_usd_for_plan(&self, plan_id: &str) -> String {
        match plan_id.trim() {
            PLAN_PLUS => format!("${} / 月", self.creem_price_plus.trim()),
            PLAN_PRO => format!("${} / 月", self.creem_price_pro.trim()),
            PLAN_PLUS_ANNUAL => format!("${} / 年", self.creem_price_plus_annual_effective()),
            PLAN_PRO_ANNUAL => format!("${} / 年", self.creem_price_pro_annual_effective()),
            _ => String::new(),
        }
    }

    pub fn decimal_price_to_cents(price: &str) -> i64 {
        price
            .trim()
            .parse::<f64>()
            .map(|amount| (amount * 100.0).round() as i64)
            .unwrap_or(0)
    }

    /// Map provider price/product ids to plan (Creem product ids + Alipay not needed for id map).
    pub fn plan_id_by_price_id(&self, price_id: &str) -> Option<&'static str> {
        let price_id = price_id.trim();
        if price_id.is_empty() {
            return None;
        }
        if price_id == self.creem_product_pro.trim() || price_id == self.creem_price_pro.trim() {
            return Some(PLAN_PRO);
        }
        if price_id == self.creem_product_plus.trim() || price_id == self.creem_price_plus.trim() {
            return Some(PLAN_PLUS);
        }
        if price_id == self.creem_product_pro_annual.trim() {
            return Some(PLAN_PRO_ANNUAL);
        }
        if price_id == self.creem_product_plus_annual.trim() {
            return Some(PLAN_PLUS_ANNUAL);
        }
        None
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BillingPlanQuota {
    pub metric_type: String,
    pub soft_limit: Option<i64>,
    pub hard_limit: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UsageWindowBucket {
    /// Internal usage_units (ledger).
    pub used: i64,
    /// Internal rolling limit in usage_units.
    pub limit: i64,
    /// Product-facing approx tokens: used / M * 1000.
    #[serde(default)]
    pub used_tokens_approx: i64,
    /// Product-facing approx tokens: limit / M * 1000.
    #[serde(default)]
    pub limit_tokens_approx: i64,
    pub percentage: i32,
    pub reset_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct LimitHits {
    pub rolling_5h: bool,
    pub rolling_7d: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsageWindowResponse {
    pub plan_id: String,
    /// Plan margin multiplier M (transparent to users).
    #[serde(default = "default_margin_multiplier")]
    pub margin_multiplier: f64,
    pub rolling_5h: UsageWindowBucket,
    pub rolling_7d: UsageWindowBucket,
    pub soft_limit_hit: LimitHits,
    pub hard_limit_hit: LimitHits,
}

fn default_margin_multiplier() -> f64 {
    2.0
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DailyUsage {
    pub date: String,
    pub tokens: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsageHistoryResponse {
    pub daily: Vec<DailyUsage>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsageForecastResponse {
    pub current_plan: String,
    pub avg_30d_tokens: i64,
    pub projected_30d_tokens: i64,
    pub current_limit_7d: i64,
    pub upgrade_recommended: bool,
    pub suggestion_zh: String,
    pub suggestion_en: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BillingPlan {
    pub plan_id: String,
    pub name: String,
    pub description: String,
    pub price_label: String,
    pub price_label_cny: String,
    pub price_label_usd: String,
    pub interval: String,
    pub checkout_available: bool,
    pub current: bool,
    pub quotas: Vec<BillingPlanQuota>,
}

/// Active checkout/webhook providers: **Creem** + **Alipay** only.
///
/// `Stripe` remains only so legacy DB rows / historical webhook payloads can deserialize;
/// product code must not start new Stripe checkouts or process Stripe webhooks
/// (removed 2026-07-13 — see `docs/engineering/STRIPE_BILLING_REMOVAL_2026-07-13.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BillingProvider {
    /// Legacy residual only — not a product payment path.
    #[serde(alias = "stripe")]
    Stripe,
    Creem,
    Alipay,
}

impl std::fmt::Display for BillingProvider {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Stripe => write!(f, "stripe"),
            Self::Creem => write!(f, "creem"),
            Self::Alipay => write!(f, "alipay"),
        }
    }
}

impl std::str::FromStr for BillingProvider {
    type Err = anyhow::Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_lowercase().as_str() {
            // Accept parse for residual routing keys; handlers reject active Stripe ops.
            "stripe" => Ok(Self::Stripe),
            "creem" => Ok(Self::Creem),
            "alipay" => Ok(Self::Alipay),
            other => anyhow::bail!("invalid billing provider: {}", other),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SubscriptionStatus {
    Active,
    Canceled,
    PastDue,
    Unpaid,
    Expired,
}

impl std::fmt::Display for SubscriptionStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Active => write!(f, "active"),
            Self::Canceled => write!(f, "canceled"),
            Self::PastDue => write!(f, "past_due"),
            Self::Unpaid => write!(f, "unpaid"),
            Self::Expired => write!(f, "expired"),
        }
    }
}

impl std::str::FromStr for SubscriptionStatus {
    type Err = anyhow::Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_lowercase().as_str() {
            "active" => Ok(Self::Active),
            "canceled" | "cancelled" => Ok(Self::Canceled),
            "past_due" => Ok(Self::PastDue),
            "unpaid" => Ok(Self::Unpaid),
            "expired" => Ok(Self::Expired),
            other => anyhow::bail!("invalid subscription status: {}", other),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Subscription {
    pub id: String,
    pub user_id: String,
    pub stripe_subscription_id: Option<String>,
    pub stripe_price_id: Option<String>,
    pub billing_provider: BillingProvider,
    pub provider_subscription_id: Option<String>,
    pub provider_price_id: Option<String>,
    pub plan_id: String,
    pub status: SubscriptionStatus,
    pub current_period_start: Option<DateTime<Utc>>,
    pub current_period_end: Option<DateTime<Utc>>,
    pub cancel_at_period_end: bool,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone)]
pub struct WebhookClaim {
    pub event_id: String,
    pub duplicate_processed: bool,
}

/// Normalized webhook event produced by a payment provider adapter. Providers
/// parse their wire payloads into this typed shape; product code never reads
/// raw provider JSON (previously the second dispatcher in the PG adapter did).
#[derive(Debug, Clone)]
pub enum ProviderEvent {
    /// Creem `subscription.paid`.
    SubscriptionPaid {
        subscription_id: String,
        user_id: String,
        plan_id: String,
        price_id: String,
        amount_cents: i64,
        currency: String,
        current_period_start: Option<DateTime<Utc>>,
        current_period_end: Option<DateTime<Utc>>,
    },
    /// Creem `subscription.canceled`.
    SubscriptionCanceled {
        subscription_id: String,
    },
    /// Alipay F2F `TRADE_SUCCESS` / `TRADE_FINISHED` notify. The adapter
    /// computes `paid_cents` from `total_amount`; the store compares it against
    /// the pending order's amount (anti-forgery) before activating.
    AlipayOrderPaid {
        out_trade_no: String,
        paid_cents: i64,
    },
    /// One-time wallet top-up paid (Creem checkout with `purpose=wallet_topup`).
    /// Alipay top-ups still arrive as [`Self::AlipayOrderPaid`] and branch on
    /// `billing_orders.product_kind` in the store.
    WalletTopupPaid {
        user_id: String,
        pack_id: String,
        /// Credit amount in fen (分); must match pack catalog.
        amount_fen: i64,
        /// Provider order / checkout / subscription id for ledger + order rows.
        provider_order_id: String,
        /// Webhook delivery id used in `topup:{provider}:{event_id}` when set.
        event_id: String,
    },
    /// Provider event type with no product effect (e.g. other Creem event
    /// types, Alipay `TRADE_WAIT_BUYER_PAY`). Acked by the lease, no store
    /// writes — this is the explicit form of the previous silent no-op.
    Ignored,
}

#[derive(Debug, Clone)]
pub enum BillingEvent {
    InvoicePaid {
        new_period_end: Option<DateTime<Utc>>,
    },
    PaymentFailed,
    Cancel,
    Expire,
    Created,
    Updated {
        new_status: SubscriptionStatus,
    },
}

#[derive(Debug, Clone, thiserror::Error)]
pub enum TransitionError {
    #[error("Invalid transition from {from:?} via event {event}: {reason}")]
    InvalidTransition {
        from: SubscriptionStatus,
        event: String,
        reason: String,
    },
}

impl Subscription {
    pub fn apply_transition(
        &self,
        event: &BillingEvent,
    ) -> Result<SubscriptionStatus, TransitionError> {
        match event {
            BillingEvent::InvoicePaid { new_period_end } => {
                match self.status {
                    SubscriptionStatus::Active
                    | SubscriptionStatus::PastDue
                    | SubscriptionStatus::Expired
                    | SubscriptionStatus::Canceled
                    | SubscriptionStatus::Unpaid => {
                        match (new_period_end, self.current_period_end) {
                            (Some(new_dt), Some(old_dt)) => {
                                if new_dt < &old_dt {
                                    return Err(TransitionError::InvalidTransition {
                                        from: self.status,
                                        event: "InvoicePaid".to_string(),
                                        reason: "new_period_end cannot be earlier than current_period_end".to_string(),
                                    });
                                }
                            }
                            (None, Some(_)) => {
                                return Err(TransitionError::InvalidTransition {
                                    from: self.status,
                                    event: "InvoicePaid".to_string(),
                                    reason: "new_period_end cannot be None when current_period_end is set".to_string(),
                                });
                            }
                            _ => {}
                        }
                        Ok(SubscriptionStatus::Active)
                    }
                }
            }
            BillingEvent::PaymentFailed => match self.status {
                SubscriptionStatus::Active => Ok(SubscriptionStatus::PastDue),
                SubscriptionStatus::PastDue => Ok(SubscriptionStatus::Unpaid),
                _ => Ok(self.status),
            },
            BillingEvent::Cancel => match self.status {
                SubscriptionStatus::Active
                | SubscriptionStatus::PastDue
                | SubscriptionStatus::Unpaid => Ok(SubscriptionStatus::Canceled),
                _ => Ok(self.status),
            },
            BillingEvent::Expire => Ok(SubscriptionStatus::Expired),
            BillingEvent::Created => Ok(SubscriptionStatus::Active),
            BillingEvent::Updated { new_status } => Ok(*new_status),
        }
    }
}

/// ADR-0012 §6: exactly two billable surfaces — `jev` (TypeSafe System One:
/// facet compile, route, judge) and `llm` (everything else). Legacy feature
/// tags (summary/planner/answer/search/chat/graph_extraction/embedding) all
/// fold into `Llm` at `map_feature`; there is no third bucket.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BillableFeature {
    /// Jev (TypeSafe System One) judgments: facet compile, route, judge.
    Jev,
    /// All other model calls: chat answers, synthesis, write phases,
    /// embeddings, profile updates.
    Llm,
}

impl BillableFeature {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Jev => "jev",
            Self::Llm => "llm",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MeteringContext {
    pub user_id: Uuid,
    pub owner_user_id: Uuid,
    pub feature: BillableFeature,
    pub stage: String,
    /// Which credential paid for this call: `official` (platform) or `byok`.
    pub credential_source: String,
    pub session_id: Option<Uuid>,
    pub document_id: Option<Uuid>,
    /// Per-key attribution (spec §6.1): the contextlm api key that carried
    /// this call, for `llm_usage_events.api_key_id`. `None` on session traffic.
    #[serde(default)]
    pub api_key_id: Option<Uuid>,
    pub request_id: Option<String>,
    pub trace_id: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UsageSource {
    Actual,
    Estimated,
}

impl UsageSource {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Actual => "actual",
            Self::Estimated => "estimated",
        }
    }
}
