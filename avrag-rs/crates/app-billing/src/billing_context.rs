use std::sync::Arc;

use app_core::{
    AnalyticsContext, CostEventRecord as AnalyticsCostRecord, ProviderSecretPurpose,
    ProviderSecretStorePort, WalletStorePort, util::non_empty_or_unknown,
};
use avrag_billing::usage_limit::BillableFeature;
use avrag_llm::{LlmUsage, UsageObserver};
use common::AppError;
use contracts::auth_runtime::AuthContext;
use uuid::Uuid;

#[derive(Clone)]
pub struct BillingContext {
    quota_manager: Option<Arc<avrag_billing::QuotaManager>>,
    usage_limit_phase: String,
    /// Exit-metering observer for LLM clients outside UnifiedAgent (e.g. write path).
    usage_observer: Option<Arc<dyn UsageObserver>>,
    /// Optional wallet for ADR-0010 protective preflight (no free platform key ride).
    wallet: Option<Arc<dyn WalletStorePort>>,
    /// Optional BYOK secrets for protective preflight.
    provider_secrets: Option<Arc<dyn ProviderSecretStorePort>>,
    /// Official Quick Chat route (provider, model) — threaded from the parsed
    /// app config at bootstrap; the single source for quick_chat hold pricing.
    quick_chat_official: Option<(String, String)>,
}

impl BillingContext {
    pub fn new(
        quota_manager: Option<Arc<avrag_billing::QuotaManager>>,
        usage_limit_phase: String,
    ) -> Self {
        Self {
            quota_manager,
            usage_limit_phase,
            usage_observer: None,
            wallet: None,
            provider_secrets: None,
            quick_chat_official: None,
        }
    }

    pub fn with_quick_chat_official(mut self, provider: String, model: String) -> Self {
        self.quick_chat_official = Some((provider, model));
        self
    }

    pub fn with_usage_observer(mut self, observer: Arc<dyn UsageObserver>) -> Self {
        self.usage_observer = Some(observer);
        self
    }

    pub fn with_wallet(mut self, wallet: Arc<dyn WalletStorePort>) -> Self {
        self.wallet = Some(wallet);
        self
    }

    pub fn with_provider_secrets(mut self, secrets: Arc<dyn ProviderSecretStorePort>) -> Self {
        self.provider_secrets = Some(secrets);
        self
    }

    /// ADR-0010 §1.1: allow **chat/LLM** when wallet balance > 0 **or** active BYOK LLM secret.
    ///
    /// BYOK is only a valid pass because chat/write **resolve** the secret into the request
    /// (`UnifiedAgent` / writer) and set per-request skip for chat debits. Junk keys fail at
    /// the provider, not as free env-key rides.
    ///
    /// For **indexing/upload** (platform embedding + worker LLM), use
    /// [`Self::ensure_payer_has_wallet_balance`] — never trust `has_active` alone.
    ///
    /// When wallet port is absent (unit tests / memory bootstrap), allow.
    /// Model-role aware spend gate (chat-first W3): a `quick_chat` session is
    /// exempt when the payer holds an active **Quick Chat** BYOK config — the
    /// generic `llm` purpose never substitutes for it, and vice versa.
    pub async fn ensure_payer_can_spend_for(
        &self,
        auth: &AuthContext,
        purpose: ProviderSecretPurpose,
    ) -> Result<(), AppError> {
        if self.wallet.is_none() && self.provider_secrets.is_none() {
            return Ok(());
        }
        let owner = auth.user_id().into_uuid();
        if owner.is_nil() {
            return Err(AppError::unauthorized("payer identity missing"));
        }
        if let Some(secrets) = &self.provider_secrets {
            if secrets.has_active(owner, purpose).await.unwrap_or(false) {
                return Ok(());
            }
        }
        self.ensure_payer_has_wallet_balance(auth).await
    }

    /// Platform-key spend only: positive wallet balance (lazy signup grant). No BYOK shortcut.
    pub async fn ensure_payer_has_wallet_balance(
        &self,
        auth: &AuthContext,
    ) -> Result<(), AppError> {
        let Some(wallet) = &self.wallet else {
            return Ok(());
        };
        let owner = auth.user_id().into_uuid();
        if owner.is_nil() {
            return Err(AppError::unauthorized("payer identity missing"));
        }
        let _ = avrag_billing::grant_signup_bonus(wallet.clone(), owner).await;
        match wallet.ensure_wallet(owner).await {
            Ok(w) if w.balance_fen > 0 => {
                // Soft check: configured platform model should be on the price whitelist.
                Self::warn_if_platform_model_not_whitelisted();
                Ok(())
            }
            Ok(_) => Err(AppError::validation(
                "payer_funds_required",
                "Wallet balance is empty. Top up before using platform models for indexing or chat.",
            )),
            Err(e) => Err(AppError::internal(format!("wallet preflight failed: {e}"))),
        }
    }

    /// Atomic pre-debit: place a wallet **hold** for estimated list price.
    ///
    /// Returns `(hold_id, hold_fen)` when a hold was applied. Caller **must**
    /// [`Self::release_usage_hold`] after the turn (success or failure); actual
    /// usage is still charged via the usage observer's `usage_debit`.
    ///
    /// BYOK LLM path: no hold (returns `None`).
    /// Model-role aware hold placement (chat-first W3): quick_chat BYOK exempts
    /// the hold exactly when the resolver will route BYOK (§8.2). Generic `llm`
    /// BYOK never exempts a quick_chat session's hold.
    pub async fn place_usage_hold_for_estimate_for(
        &self,
        auth: &AuthContext,
        purpose: ProviderSecretPurpose,
        estimated_input_tokens: i64,
        estimated_output_tokens: i64,
    ) -> Result<Option<(Uuid, i64)>, AppError> {
        let Some(wallet) = &self.wallet else {
            return Ok(None);
        };
        if let Some(secrets) = &self.provider_secrets {
            let owner = auth.user_id().into_uuid();
            if secrets.has_active(owner, purpose).await.unwrap_or(false) {
                return Ok(None);
            }
        }
        // Price the hold against the model the official route will actually
        // call. QuickChat pricing comes from the parsed app config threaded at
        // bootstrap — never re-derived from env (review P0-1: single truth).
        let (provider, model, quick_chat) = if purpose == ProviderSecretPurpose::QuickChat {
            let (provider, model) = self.quick_chat_official.clone().ok_or_else(|| {
                AppError::validation(
                    "quick_chat_pricing_unconfigured",
                    "Official Quick Chat pricing is not configured; refusing to run without a price (design §8.5).",
                )
            })?;
            (provider, model, true)
        } else {
            (
                std::env::var("AGENT_LLM_PROVIDER")
                    .or_else(|_| std::env::var("LLM_PROVIDER"))
                    .unwrap_or_else(|_| "deepseek".into()),
                std::env::var("AGENT_LLM_MODEL")
                    .or_else(|_| std::env::var("LLM_MODEL"))
                    .unwrap_or_else(|_| "deepseek-v4-flash".into()),
                false,
            )
        };
        let Some(need_fen) = avrag_billing::list_price_fen(
            &provider,
            &model,
            estimated_input_tokens.max(0) as u32,
            estimated_output_tokens.max(0) as u32,
            0,
        ) else {
            // Review P0-1: a missing price row must not silently free-ride the
            // official route. The startup gate refuses to boot without the row;
            // this per-turn branch is the second line of defense.
            if quick_chat {
                return Err(AppError::validation(
                    "quick_chat_price_unavailable",
                    format!(
                        "No official price row for {provider}/{model}; Quick Chat is unavailable until PLATFORM_OFFICIAL_RATES_JSON covers it."
                    ),
                ));
            }
            return Ok(None);
        };
        if need_fen <= 0 {
            // Review round-4 P0: a zero/negative computed price means the rate
            // row is non-billable — same failure as a missing row. (A literal
            // 0-token estimate returns Some(0) before consulting rows, so this
            // branch is a pricing defect, not a free call.)
            if quick_chat {
                return Err(AppError::validation(
                    "quick_chat_price_unavailable",
                    format!(
                        "Official price row for {provider}/{model} is non-billable (price ≤ 0); Quick Chat is unavailable until PLATFORM_OFFICIAL_RATES_JSON is corrected."
                    ),
                ));
            }
            return Ok(None);
        }
        let owner = auth.user_id().into_uuid();
        let hold_id = Uuid::new_v4();
        avrag_billing::place_usage_hold(
            wallet.clone(),
            owner,
            hold_id,
            need_fen,
            serde_json::json!({
                "provider": provider,
                "model": model,
                "estimated_input_tokens": estimated_input_tokens,
                "estimated_output_tokens": estimated_output_tokens,
                "list_fen": need_fen,
            }),
        )
        .await
        .map_err(|e| {
            if e.code() == "wallet_insufficient_balance" {
                AppError::validation(
                    "payer_funds_required",
                    format!(
                        "Wallet balance is below estimated turn cost {need_fen} fen. Top up before continuing."
                    ),
                )
            } else {
                e
            }
        })?;
        Ok(Some((hold_id, need_fen)))
    }

    /// Release a prior usage hold (idempotent). Best-effort on failure (logged).
    pub async fn release_usage_hold(
        &self,
        auth: &AuthContext,
        hold_id: Uuid,
        hold_fen: i64,
    ) {
        let Some(wallet) = &self.wallet else {
            return;
        };
        let owner = auth.user_id().into_uuid();
        if let Err(e) =
            avrag_billing::release_usage_hold(wallet.clone(), owner, hold_id, hold_fen).await
        {
            tracing::error!(
                error = %e,
                hold_id = %hold_id,
                hold_fen,
                "failed to release wallet usage hold"
            );
        }
    }

    fn warn_if_platform_model_not_whitelisted() {
        let provider = std::env::var("AGENT_LLM_PROVIDER")
            .or_else(|_| std::env::var("LLM_PROVIDER"))
            .unwrap_or_default();
        let model = std::env::var("AGENT_LLM_MODEL")
            .or_else(|_| std::env::var("LLM_MODEL"))
            .unwrap_or_default();
        if provider.is_empty() || model.is_empty() {
            return;
        }
        if avrag_billing::official_rates_for(&provider, &model).is_none() {
            tracing::error!(
                provider = %provider,
                model = %model,
                error_code = "wallet_model_not_whitelisted",
                "platform LLM model is not on the wallet price whitelist; usage will fail-open unpaid (configure PLATFORM_OFFICIAL_RATES_JSON or change model)"
            );
        }
    }

    /// Resolve cloud BYOK LLM secret for owner (+ optional workspace scope).
    pub async fn resolve_llm_secret(
        &self,
        owner: uuid::Uuid,
        workspace_id: Option<uuid::Uuid>,
    ) -> Option<app_core::ResolvedProviderSecret> {
        let secrets = self.provider_secrets.as_ref()?;
        match secrets
            .resolve(owner, workspace_id, ProviderSecretPurpose::Llm)
            .await
        {
            Ok(Some(s)) => Some(s),
            Ok(None) => None,
            Err(e) => {
                tracing::warn!(error = %e, owner = %owner, "BYOK resolve failed");
                None
            }
        }
    }

    /// ADR-0010 §4/§9: Owner daily platform-spend fuse for share chat (fen).
    ///
    /// `SHARE_OWNER_DAILY_BUDGET_FEN` — default 5000 (¥50). Set `0` to disable.
    /// Sums wallet `usage_debit` fen in the last 24h (SQL aggregate; not ledger page sample).
    /// Note: includes private platform spend for the same owner (strict fuse).
    pub async fn ensure_share_owner_daily_budget(
        &self,
        auth: &AuthContext,
    ) -> Result<(), AppError> {
        let cap_fen: i64 = std::env::var("SHARE_OWNER_DAILY_BUDGET_FEN")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(5000);
        if cap_fen <= 0 {
            return Ok(());
        }
        let Some(wallet) = &self.wallet else {
            return Ok(());
        };
        let owner = auth.user_id().into_uuid();
        if owner.is_nil() {
            return Ok(());
        }
        let cutoff = chrono::Utc::now() - chrono::Duration::hours(24);
        let spent_fen = wallet
            .sum_usage_debit_fen_since(owner, cutoff)
            .await
            .map_err(|e| {
                AppError::internal(format!("share daily budget ledger read failed: {e}"))
            })?;
        if spent_fen >= cap_fen {
            return Err(AppError::rate_limited(
                "share_owner_daily_budget_exceeded",
                format!(
                    "Share owner platform spend in the last 24h is {spent_fen} fen, at or above cap {cap_fen} fen. Raise SHARE_OWNER_DAILY_BUDGET_FEN, top up later, or use cloud BYOK."
                ),
                3600,
            ));
        }
        Ok(())
    }

    pub fn is_available(&self) -> bool {
        self.quota_manager.is_some()
    }

    pub fn usage_limit_phase(&self) -> &str {
        &self.usage_limit_phase
    }

    pub fn quota_manager(&self) -> Option<&Arc<avrag_billing::QuotaManager>> {
        self.quota_manager.as_ref()
    }

    pub fn usage_observer(&self) -> Option<&Arc<dyn UsageObserver>> {
        self.usage_observer.as_ref()
    }

    pub async fn get_user_usage_limit(
        &self,
        auth: &AuthContext,
    ) -> Result<avrag_billing::usage_limit::UsageLimitResponse, AppError> {
        let Some(ref qm) = self.quota_manager else {
            return Err(AppError::internal("quota service not configured"));
        };
        let user_id = auth
            .actor_id()
            .map(|a| a.into_uuid())
            .ok_or_else(|| AppError::internal("no authenticated user"))?;
        let owner_user_id = auth.user_id().into_uuid();
        qm.rolling_service()
            .get_user_usage(owner_user_id, user_id)
            .await
            .map_err(|e| AppError::internal(format!("failed to get usage limit: {}", e)))
    }

    pub async fn check_user_quota(
        &self,
        auth: &AuthContext,
    ) -> Result<avrag_billing::usage_limit::QuotaCheckResult, AppError> {
        let Some(ref qm) = self.quota_manager else {
            return Err(AppError::internal("quota service not configured"));
        };
        let user_id = auth
            .actor_id()
            .map(|a| a.into_uuid())
            .unwrap_or_else(Uuid::nil);
        let owner_user_id = auth.user_id().into_uuid();
        qm.rolling_service()
            .check_quota(owner_user_id, user_id)
            .await
            .map_err(|e| AppError::internal(format!("usage limit check failed: {}", e)))
    }

    pub async fn ensure_metric_quota(
        &self,
        auth: &AuthContext,
        metric_type: &str,
        requested: i64,
    ) -> Result<(), AppError> {
        if requested <= 0 {
            return Ok(());
        }
        let Some(ref qm) = self.quota_manager else {
            return Ok(());
        };
        let user_uuid = auth
            .actor_id()
            .map(|v| v.into_uuid())
            .unwrap_or_else(Uuid::nil);
        let decision = qm
            .check_quota(
                auth.user_id().into_uuid(),
                user_uuid,
                metric_type,
                requested,
            )
            .await
            .map_err(|error| AppError::internal(error.to_string()))?;

        if decision.allowed {
            return Ok(());
        }

        let error_message = decision
            .reason
            .as_ref()
            .map(|reason| reason.to_string())
            .unwrap_or_else(|| format!("quota exceeded for {}", metric_type));

        Err(AppError::rate_limited(
            "quota_exceeded",
            error_message,
            decision.retry_after_secs,
        ))
    }

    pub async fn record_llm_usage(
        &self,
        auth: &AuthContext,
        analytics: &AnalyticsContext,
        feature: BillableFeature,
        stage: &str,
        usage: &LlmUsage,
        source: &str,
    ) {
        if let Some(ref qm) = self.quota_manager {
            let user_id = auth
                .actor_id()
                .map(|a| a.into_uuid())
                .unwrap_or_else(Uuid::nil);
            let owner_user_id = auth.user_id().into_uuid();
            let ctx = avrag_billing::usage_limit::MeteringContext {
                user_id,
                owner_user_id,
                feature,
                stage: stage.to_string(),
                credential_source: "official".to_string(),
                session_id: None,
                document_id: None,
                // Per-key attribution (spec §6.1): workspace api-key calls carry
                // actor_id = key id; session JWTs leave the column NULL.
                api_key_id: match auth.subject_kind() {
                    contracts::auth_runtime::SubjectKind::ApiKey => {
                        auth.actor_id().map(|a| a.into_uuid())
                    }
                    _ => None,
                },
                request_id: auth.request_id().map(|s| s.to_string()),
                trace_id: None,
            };
            let _ = qm
                .rolling_service()
                .record_usage(
                    &ctx,
                    avrag_billing::usage_limit::UsageRecord {
                        provider: &non_empty_or_unknown(&usage.provider),
                        model: &non_empty_or_unknown(&usage.model),
                        prompt_tokens: usage.prompt_tokens,
                        completion_tokens: usage.completion_tokens,
                        total_tokens: usage.total_tokens,
                        usage_source: avrag_billing::usage_limit::UsageSource::Actual,
                    },
                )
                .await;
        }
        analytics
            .record_cost_event(AnalyticsCostRecord {
                event_name: analytics::CostEventName::LlmUsageMetered,
                feature: feature.as_str(),
                session_id: None,
                workspace_id: None,
                usage,
                source,
                metadata: serde_json::json!({
                    "stage": stage,
                    "feature": feature.as_str(),
                }),
            })
            .await;
    }
}

#[cfg(test)]
mod hold_pricing_tests {
    use super::BillingContext;
    use app_core::{
        ApplyLedgerInput, ApplyLedgerResult, ProviderSecretPurpose, ProviderSecretStorePort,
        ProviderSecretView, ResolvedProviderSecret, UpsertProviderSecretInput, Wallet,
        WalletLedgerEntry, WalletStorePort,
    };
    use async_trait::async_trait;
    use common::AppError;
    use std::sync::{Arc, Mutex};
    use uuid::Uuid;


    struct StubWallet {
        holds: Mutex<Vec<i64>>,
    }

    impl StubWallet {
        fn new() -> Self {
            Self { holds: Mutex::new(Vec::new()) }
        }
    }

    #[async_trait]
    impl WalletStorePort for StubWallet {
        async fn get_wallet(&self, user_id: Uuid) -> Result<Option<Wallet>, AppError> {
            Ok(Some(Wallet {
                user_id,
                balance_fen: 1_000_000,
                lifetime_paid_topup_fen: 0,
                created_at: chrono::Utc::now(),
                updated_at: chrono::Utc::now(),
            }))
        }

        async fn ensure_wallet(&self, user_id: Uuid) -> Result<Wallet, AppError> {
            self.get_wallet(user_id).await.map(|w| w.unwrap())
        }

        async fn apply_ledger_entry(
            &self,
            input: &ApplyLedgerInput,
        ) -> Result<ApplyLedgerResult, AppError> {
            self.holds.lock().unwrap().push(input.amount_fen);
            Ok(ApplyLedgerResult {
                wallet: Wallet {
                    user_id: input.user_id,
                    balance_fen: 1_000_000 - input.amount_fen,
                    lifetime_paid_topup_fen: 0,
                    created_at: chrono::Utc::now(),
                    updated_at: chrono::Utc::now(),
                },
                applied: true,
                ledger_id: Uuid::new_v4(),
            })
        }

        async fn list_ledger(
            &self,
            _user_id: Uuid,
            _limit: i64,
        ) -> Result<Vec<WalletLedgerEntry>, AppError> {
            Ok(Vec::new())
        }
    }

    struct NoSecrets;

    #[async_trait]
    impl ProviderSecretStorePort for NoSecrets {
        async fn upsert(
            &self,
            _input: &UpsertProviderSecretInput,
        ) -> Result<ProviderSecretView, AppError> {
            unimplemented!("not exercised by hold tests")
        }

        async fn list(
            &self,
            _owner: Uuid,
            _active_only: bool,
        ) -> Result<Vec<ProviderSecretView>, AppError> {
            Ok(Vec::new())
        }

        async fn revoke(&self, _owner: Uuid, _id: Uuid) -> Result<ProviderSecretView, AppError> {
            unimplemented!("not exercised by hold tests")
        }

        async fn resolve(
            &self,
            _owner: Uuid,
            _workspace_id: Option<Uuid>,
            _purpose: ProviderSecretPurpose,
        ) -> Result<Option<ResolvedProviderSecret>, AppError> {
            Ok(None)
        }

        async fn has_active(
            &self,
            _owner: Uuid,
            _purpose: ProviderSecretPurpose,
        ) -> Result<bool, AppError> {
            Ok(false)
        }
    }

    fn auth() -> contracts::auth_runtime::AuthContext {
        use contracts::auth_runtime::{ActorId, SubjectKind, UserId};
        let id = Uuid::new_v4();
        contracts::auth_runtime::AuthContext::new(UserId::from(id), SubjectKind::User)
            .with_actor_id(ActorId::new(id))
    }

    fn hold_context(provider: &str, model: &str) -> BillingContext {
        BillingContext::new(None, "off".to_string())
            .with_quick_chat_official(provider.to_string(), model.to_string())
            .with_wallet(Arc::new(StubWallet::new()))
            .with_provider_secrets(Arc::new(NoSecrets))
    }

    /// Review round-4 P0 (fail-closed QuickChat hold): missing, zero, and
    /// negative price rows all REFUSE the turn — none may pass a free hold.
    #[tokio::test(flavor = "current_thread")]
    async fn quick_chat_hold_refuses_missing_zero_and_negative_prices() {
        let owner = auth().user_id().into_uuid();
        let ctx = hold_context("dashscope", "qwen3.8-flash");

        // Each step scopes its own env guard: set → await → drop before the
        // next step, so the guard never spans unrelated awaits.
        {
            let _rates = super::rates_env_guard::set_rates_env(None);
            let err = ctx
                .place_usage_hold_for_estimate_for(&auth(), ProviderSecretPurpose::QuickChat, 10_000, 1_000)
                .await
                .unwrap_err();
            assert_eq!(err.code(), "quick_chat_price_unavailable", "{err}");
        }

        // All-zero row: the computed price is 0 → the old path skipped the
        // hold silently (the free-ride the gate must close).
        {
            let _rates = super::rates_env_guard::set_rates_env(Some(
                r#"[{"model_contains":"qwen3.8-flash","input":0,"output":0}]"#,
            ));
            let err = ctx
                .place_usage_hold_for_estimate_for(&auth(), ProviderSecretPurpose::QuickChat, 10_000, 1_000)
                .await
                .unwrap_err();
            assert_eq!(err.code(), "quick_chat_price_unavailable", "{err}");
        }

        {
            let _rates = super::rates_env_guard::set_rates_env(Some(
                r#"[{"model_contains":"qwen3.8-flash","input":-20,"output":80}]"#,
            ));
            let err = ctx
                .place_usage_hold_for_estimate_for(&auth(), ProviderSecretPurpose::QuickChat, 10_000, 1_000)
                .await
                .unwrap_err();
            assert_eq!(err.code(), "quick_chat_price_unavailable", "{err}");
        }

        {
            let _rates = super::rates_env_guard::set_rates_env(Some(
                r#"[{"model_contains":"qwen3.8-flash","input":20,"output":80}]"#,
            ));
            let hold = ctx
                .place_usage_hold_for_estimate_for(&auth(), ProviderSecretPurpose::QuickChat, 10_000, 1_000)
                .await
                .unwrap();
            assert!(hold.is_some(), "a billable row must place a real hold");
        }
        let _ = owner;
    }

    /// Unconfigured quick_chat_official pricing context refuses too — the
    /// preflight never guesses from env (review round-2 P0 regression guard).
    #[tokio::test]
    async fn quick_chat_hold_refuses_unthreaded_pricing() {
        let ctx = BillingContext::new(None, "off".to_string())
            .with_wallet(Arc::new(StubWallet::new()))
            .with_provider_secrets(Arc::new(NoSecrets));
        let err = ctx
            .place_usage_hold_for_estimate_for(&auth(), ProviderSecretPurpose::QuickChat, 10_000, 1_000)
            .await
            .unwrap_err();
        assert_eq!(err.code(), "quick_chat_pricing_unconfigured", "{err}");
    }
}

/// Test-only shared RAII guard for `PLATFORM_OFFICIAL_RATES_JSON`.
///
/// Every app-billing test module that mutates this process-global env var
/// must go through [`with_rates_env`] — module-private Mutexes do not
/// synchronize with each other (review round-5 S4), and the previous value is
/// restored so parallel tests never observe a stale row.
#[cfg(test)]
pub(crate) mod rates_env_guard {
    use std::sync::{Mutex, MutexGuard};

    static RATES_ENV_LOCK: Mutex<()> = Mutex::new(());

    /// Acquire the shared app-billing rates-env lock and set
    /// `PLATFORM_OFFICIAL_RATES_JSON` (None = removed). The returned guard
    /// restores the prior value on drop — await async code while holding it.
    pub fn set_rates_env(raw: Option<&str>) -> RatesEnvGuard {
        let guard = RATES_ENV_LOCK.lock().unwrap();
        let prev = std::env::var_os("PLATFORM_OFFICIAL_RATES_JSON");
        // SAFETY: all app-billing tests mutate the var behind RATES_ENV_LOCK.
        unsafe {
            match raw {
                Some(value) => std::env::set_var("PLATFORM_OFFICIAL_RATES_JSON", value),
                None => std::env::remove_var("PLATFORM_OFFICIAL_RATES_JSON"),
            }
        }
        RatesEnvGuard { prev, _lock: guard }
    }

    /// RAII restore: drops the set value back to what it was before
    /// [`set_rates_env`].
    pub struct RatesEnvGuard {
        prev: Option<std::ffi::OsString>,
        _lock: MutexGuard<'static, ()>,
    }

    impl Drop for RatesEnvGuard {
        fn drop(&mut self) {
            // SAFETY: the shared lock is still held by `_lock`.
            unsafe {
                match self.prev.take() {
                    Some(value) => std::env::set_var("PLATFORM_OFFICIAL_RATES_JSON", value),
                    None => std::env::remove_var("PLATFORM_OFFICIAL_RATES_JSON"),
                }
            }
        }
    }
}
