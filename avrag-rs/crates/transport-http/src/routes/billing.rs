use app_bootstrap::AppState;
use axum::{
    Extension, Json, Router,
    extract::{Path, Query, State},
    routing::{get, post},
};
use common::ApiResponse;
use serde::Deserialize;
use uuid::Uuid;

use crate::middleware::RequestState;

pub(crate) fn router() -> Router<AppState> {
    Router::new()
        .route("/billing/plans", get(get_plans))
        .route("/billing/subscription", get(get_subscription))
        .route("/billing/usage", get(get_usage))
        .route("/billing/usage/summary", get(get_usage_summary))
        .route("/billing/usage/export", post(create_usage_export))
        .route("/billing/usage/export/{export_id}", get(get_usage_export))
        .route(
            "/billing/checkout-session",
            axum::routing::post(create_checkout),
        )
        .route(
            "/billing/portal-session",
            axum::routing::post(create_portal),
        )
        .route("/billing/orders/{order_id}", get(get_order_status))
        // ADR-0010: balance in fen (分); 2000 fen = ¥20 signup grant.
        .route("/billing/wallet", get(get_wallet))
        // ADR-0010 PR5: fixed wallet top-up packs (¥50/¥100/¥200).
        .route("/billing/wallet/topup-packs", get(list_topup_packs))
        // ADR-0010 PR4: my referral code + quota stats.
        .route("/billing/referral", get(get_referral))
}

/// The plan catalog is public marketing data: anonymous visitors reach
/// `/pricing` before signup, so the session middleware lets this route through
/// without `RequestState`. Authed requests still get their current plan marked.
async fn get_plans(
    State(app): State<AppState>,
    request_state: Option<Extension<RequestState>>,
) -> Json<ApiResponse<serde_json::Value>> {
    match request_state {
        Some(Extension(RequestState(state))) => Json(state.billing_api().get_plans().await),
        None => Json(app.billing_api().get_plan_catalog().await),
    }
}

async fn get_subscription(
    Extension(RequestState(state)): Extension<RequestState>,
) -> Json<ApiResponse<avrag_billing::SubscriptionResponse>> {
    Json(state.billing_api().get_subscription().await)
}

async fn get_usage(
    Extension(RequestState(state)): Extension<RequestState>,
) -> Json<ApiResponse<avrag_billing::UsageResponse>> {
    Json(state.billing_api().get_usage().await)
}

async fn create_checkout(
    Extension(RequestState(state)): Extension<RequestState>,
    Json(body): Json<avrag_billing::CreateCheckoutRequest>,
) -> Json<ApiResponse<avrag_billing::CheckoutResponse>> {
    Json(state.billing_api().create_checkout(body).await)
}

async fn create_portal(
    Extension(RequestState(state)): Extension<RequestState>,
) -> Json<ApiResponse<avrag_billing::PortalResponse>> {
    Json(state.billing_api().create_portal().await)
}

async fn get_order_status(
    Extension(RequestState(state)): Extension<RequestState>,
    Path(order_id): Path<String>,
) -> Json<ApiResponse<avrag_billing::OrderStatusResponse>> {
    Json(state.billing_api().get_order_status(&order_id).await)
}

#[derive(Deserialize)]
struct SummaryParams {
    days: Option<i32>,
}

async fn get_usage_summary(
    Extension(RequestState(state)): Extension<RequestState>,
    Query(params): Query<SummaryParams>,
) -> Json<ApiResponse<avrag_billing::UsageSummaryResponse>> {
    Json(
        state
            .billing_api()
            .get_usage_summary(params.days.unwrap_or(30))
            .await,
    )
}

async fn create_usage_export(
    Extension(RequestState(state)): Extension<RequestState>,
    Json(body): Json<avrag_billing::CreateUsageExportRequest>,
) -> Json<ApiResponse<avrag_billing::UsageExportAccepted>> {
    Json(state.billing_api().create_usage_export(body).await)
}

async fn get_usage_export(
    Extension(RequestState(state)): Extension<RequestState>,
    Path(export_id): Path<Uuid>,
) -> Json<ApiResponse<avrag_billing::UsageExportStatusResponse>> {
    Json(state.billing_api().get_usage_export(export_id).await)
}

async fn get_wallet(
    Extension(RequestState(state)): Extension<RequestState>,
) -> Json<ApiResponse<avrag_billing::WalletBalanceResponse>> {
    Json(state.billing_api().get_wallet().await)
}

async fn list_topup_packs(
    Extension(RequestState(state)): Extension<RequestState>,
) -> Json<ApiResponse<Vec<avrag_billing::TopupPackResponse>>> {
    Json(state.billing_api().list_topup_packs().await)
}

async fn get_referral(
    Extension(RequestState(state)): Extension<RequestState>,
) -> Json<ApiResponse<avrag_billing::ReferralStatsResponse>> {
    Json(state.billing_api().get_referral().await)
}
