//! Wallet persistence boundary — SQL implementations live in bootstrap adapters.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use common::AppError;
use uuid::Uuid;

use crate::wallet_domain::{
    ApplyLedgerInput, ApplyLedgerResult, WALLET_KIND_USAGE_DEBIT, Wallet, WalletLedgerEntry,
};

#[async_trait]
pub trait WalletStorePort: Send + Sync {
    /// Load wallet row, or `None` when the user has never touched wallet state.
    async fn get_wallet(&self, user_id: Uuid) -> Result<Option<Wallet>, AppError>;

    /// Ensure a zero-balance wallet row exists and return it.
    async fn ensure_wallet(&self, user_id: Uuid) -> Result<Wallet, AppError>;

    /// Atomically apply a signed ledger entry with idempotency.
    ///
    /// - Same `idempotency_key` always returns the same ledger outcome (`applied = false` on replay).
    /// - Debits that would drive balance below zero fail with a domain validation error.
    async fn apply_ledger_entry(
        &self,
        input: &ApplyLedgerInput,
    ) -> Result<ApplyLedgerResult, AppError>;

    /// Recent ledger rows for audit (newest first).
    async fn list_ledger(
        &self,
        user_id: Uuid,
        limit: i64,
    ) -> Result<Vec<WalletLedgerEntry>, AppError>;

    /// Sum of absolute fen for `usage_debit` rows since `since`, **excluding
    /// indexing work** (`feature = jev`: facet compile, route, judge).
    ///
    /// This feeds the share owner daily fuse. Indexing is background cost the
    /// owner pays once per import; counting it would let a library import block
    /// guest questions for a full day even when no visitor asked anything.
    /// Default falls back to scanning recent ledger rows.
    async fn sum_share_budget_debit_fen_since(
        &self,
        user_id: Uuid,
        since: DateTime<Utc>,
    ) -> Result<i64, AppError> {
        let entries = self.list_ledger(user_id, 5_000).await?;
        Ok(entries
            .iter()
            .filter(|e| {
                e.created_at >= since
                    && e.kind == WALLET_KIND_USAGE_DEBIT
                    && e.amount_fen < 0
                    && !is_indexing_spend(&e.metadata)
            })
            .map(|e| -e.amount_fen)
            .sum())
    }
}


/// Whether a ledger row is indexing-class work, which the share fuse ignores.
pub fn is_indexing_spend(metadata: &serde_json::Value) -> bool {
    metadata.get("feature").and_then(|v| v.as_str()) == Some("jev")
}
