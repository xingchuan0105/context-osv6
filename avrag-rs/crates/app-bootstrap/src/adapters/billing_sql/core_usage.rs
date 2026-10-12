#[allow(dead_code)]
pub(super) fn build_plan_payloads(
    config: &BillingConfig,
    current_plan_id: &str,
    quotas: &HashMap<String, Vec<serde_json::Value>>,
) -> Vec<serde_json::Value> {
    vec![
        serde_json::json!({
            "plan_id": PLAN_FREE,
            "name": "Free",
            "description": "Starter plan for smaller personal workspaces and trial usage.",
            "price_label": config.price_label_for_plan(PLAN_FREE),
            "price_label_cny": config.price_label_cny_for_plan(PLAN_FREE),
            "price_label_usd": config.price_label_usd_for_plan(PLAN_FREE),
            "interval": "month",
            "checkout_available": false,
            "current": current_plan_id == PLAN_FREE,
            "quotas": quotas.get(PLAN_FREE).cloned().unwrap_or_default(),
        }),
        serde_json::json!({
            "plan_id": PLAN_PLUS,
            "name": "Plus",
            "description": "Daily quotas for active document ingestion and chat workflows.",
            "price_label": config.price_label_for_plan(PLAN_PLUS),
            "price_label_cny": config.price_label_cny_for_plan(PLAN_PLUS),
            "price_label_usd": config.price_label_usd_for_plan(PLAN_PLUS),
            "interval": "month",
            "checkout_available": config.checkout_available(PLAN_PLUS),
            "current": current_plan_id == PLAN_PLUS,
            "quotas": quotas.get(PLAN_PLUS).cloned().unwrap_or_default(),
        }),
        serde_json::json!({
            "plan_id": PLAN_PRO,
            "name": "Pro",
            "description": "Unlimited quota posture for heavier workloads.",
            "price_label": config.price_label_for_plan(PLAN_PRO),
            "price_label_cny": config.price_label_cny_for_plan(PLAN_PRO),
            "price_label_usd": config.price_label_usd_for_plan(PLAN_PRO),
            "interval": "month",
            "checkout_available": config.checkout_available(PLAN_PRO),
            "current": current_plan_id == PLAN_PRO,
            "quotas": quotas.get(PLAN_PRO).cloned().unwrap_or_default(),
        }),
    ]
}

pub(super) async fn get_current_subscription(
    repo: Arc<PgAppRepository>,
    user_id: UserId,
) -> Result<Subscription> {
    let mut tx = repo.raw().begin().await?;
    set_current_user(tx.as_mut(), &user_id.to_string()).await?;
    let row = sqlx::query(
        r#"
        select id, user_id, stripe_subscription_id, stripe_price_id, billing_provider,
               provider_subscription_id, provider_price_id, plan_id, status,
               current_period_start, current_period_end, cancel_at_period_end, created_at, updated_at
        from subscriptions
        where user_id = $1
        order by updated_at desc, created_at desc
        limit 1
        "#,
    )
    .bind(user_id.into_uuid())
    .fetch_optional(tx.as_mut())
    .await?;
    tx.commit().await?;

    if let Some(row) = row {
        return map_subscription(row);
    }

    Ok(Subscription {
        id: String::new(),
        user_id: user_id.to_string(),
        stripe_subscription_id: None,
        stripe_price_id: None,
        billing_provider: BillingProvider::Stripe,
        provider_subscription_id: None,
        provider_price_id: None,
        plan_id: PLAN_FREE.to_string(),
        status: SubscriptionStatus::Active,
        current_period_start: None,
        current_period_end: None,
        cancel_at_period_end: false,
        created_at: None,
        updated_at: None,
    })
}

pub(super) async fn load_plan_quotas(
    repo: Arc<PgAppRepository>,
) -> Result<HashMap<String, Vec<serde_json::Value>>> {
    let rows = sqlx::query(
        "select plan_id, metric_type, soft_limit, hard_limit from quota_limits order by plan_id, metric_type",
    )
    .fetch_all(repo.raw())
    .await?;
    let mut quotas = HashMap::<String, Vec<serde_json::Value>>::new();
    for row in rows {
        quotas
            .entry(row.try_get::<String, _>("plan_id")?)
            .or_default()
            .push(serde_json::json!({
                "metric_type": row.try_get::<String, _>("metric_type")?,
                "soft_limit": row.try_get::<Option<i64>, _>("soft_limit")?,
                "hard_limit": row.try_get::<Option<i64>, _>("hard_limit")?,
            }));
    }
    Ok(quotas)
}

pub(super) async fn load_usage(
    repo: Arc<PgAppRepository>,
    user_id: UserId,
) -> Result<HashMap<String, i64>> {
    let mut tx = repo.raw().begin().await?;
    set_current_user(tx.as_mut(), &user_id.to_string()).await?;
    let since = month_start();
    let rows = sqlx::query(
        r#"
        select metric_type, coalesce(sum(quantity), 0)::bigint as quantity
        from usage_events
        where user_id = $1 and created_at >= $2
        group by metric_type
        "#,
    )
    .bind(user_id.into_uuid())
    .bind(since)
    .fetch_all(tx.as_mut())
    .await?;

    let mut usage = HashMap::from([
        ("pages_processed".to_string(), 0),
        ("embedding_tokens".to_string(), 0),
        ("llm_input_tokens".to_string(), 0),
        ("llm_output_tokens".to_string(), 0),
        ("storage_bytes".to_string(), 0),
        ("retained_content_bytes".to_string(), 0),
        ("chunk_count".to_string(), 0),
    ]);
    for row in rows {
        usage.insert(
            row.try_get::<String, _>("metric_type")?,
            row.try_get::<i64, _>("quantity")?,
        );
    }
    let storage_bytes = sqlx::query(
        r#"
        select coalesce(sum(file_size), 0)::bigint as storage_bytes
        from documents
        where user_id = $1
        "#,
    )
    .bind(user_id.into_uuid())
    .fetch_one(tx.as_mut())
    .await?
    .try_get::<i64, _>("storage_bytes")?;
    let retained = sqlx::query(
        r#"
        select coalesce(sum(octet_length(c.content)), 0)::bigint as retained_content_bytes
        from chunks c
        join documents d on d.id = c.document_id
        where d.user_id = $1
          and d.status not in ('deleting', 'deleted')
          and c.chunk_type = 'body'
        "#,
    )
    .bind(user_id.into_uuid())
    .fetch_one(tx.as_mut())
    .await?
    .try_get::<i64, _>("retained_content_bytes")?;
    let chunks = sqlx::query(
        r#"
        select coalesce(sum(chunk_count), 0)::bigint as chunk_count
        from documents
        where user_id = $1
          and status not in ('deleting', 'deleted')
        "#,
    )
    .bind(user_id.into_uuid())
    .fetch_one(tx.as_mut())
    .await?
    .try_get::<i64, _>("chunk_count")?;
    tx.commit().await?;
    usage.insert("storage_bytes".to_string(), storage_bytes);
    usage.insert("retained_content_bytes".to_string(), retained);
    usage.insert("chunk_count".to_string(), chunks);
    Ok(usage)
}

pub(super) async fn current_metric_usage(
    repo: Arc<PgAppRepository>,
    user_id: UserId,
    metric_type: &str,
) -> Result<i64> {
    if metric_type == "storage_bytes" {
        let mut tx = repo.raw().begin().await?;
        set_current_user(tx.as_mut(), &user_id.to_string()).await?;
        let row = sqlx::query(
            r#"
            select coalesce(sum(file_size), 0)::bigint as quantity
            from documents
            where user_id = $1
            "#,
        )
        .bind(user_id.into_uuid())
        .fetch_one(tx.as_mut())
        .await?;
        tx.commit().await?;
        return Ok(row.try_get::<i64, _>("quantity")?);
    }
    // ADR-0010 §2.2: retained index volume proxy (sum of document.chunk_count).
    if metric_type == "chunk_count" {
        let mut tx = repo.raw().begin().await?;
        set_current_user(tx.as_mut(), &user_id.to_string()).await?;
        let row = sqlx::query(
            r#"
            select coalesce(sum(chunk_count), 0)::bigint as quantity
            from documents
            where user_id = $1
              and status not in ('deleting', 'deleted')
            "#,
        )
        .bind(user_id.into_uuid())
        .fetch_one(tx.as_mut())
        .await?;
        tx.commit().await?;
        return Ok(row.try_get::<i64, _>("quantity")?);
    }
    // ADR-0010 §2.2: retained markdown/text volume = sum of stored chunk body bytes.
    if metric_type == "retained_content_bytes" {
        let mut tx = repo.raw().begin().await?;
        set_current_user(tx.as_mut(), &user_id.to_string()).await?;
        let row = sqlx::query(
            r#"
            select coalesce(sum(octet_length(c.content)), 0)::bigint as quantity
            from chunks c
            join documents d on d.id = c.document_id
            where d.user_id = $1
              and d.status not in ('deleting', 'deleted')
              and c.chunk_type = 'body'
            "#,
        )
        .bind(user_id.into_uuid())
        .fetch_one(tx.as_mut())
        .await?;
        tx.commit().await?;
        return Ok(row.try_get::<i64, _>("quantity")?);
    }

    let mut tx = repo.raw().begin().await?;
    set_current_user(tx.as_mut(), &user_id.to_string()).await?;
    let since = month_start();
    let row = sqlx::query(
        r#"
        select coalesce(sum(quantity), 0)::bigint as quantity
        from usage_events
        where user_id = $1
          and metric_type = $2
          and created_at >= $3
        "#,
    )
    .bind(user_id.into_uuid())
    .bind(metric_type)
    .bind(since)
    .fetch_one(tx.as_mut())
    .await?;
    tx.commit().await?;
    Ok(row.try_get::<i64, _>("quantity")?)
}

pub(super) async fn load_quota_limit(
    repo: Arc<PgAppRepository>,
    plan_id: &str,
    metric_type: &str,
) -> Result<Option<(Option<i64>, Option<i64>)>> {
    let row = sqlx::query(
        r#"
        select soft_limit, hard_limit
        from quota_limits
        where plan_id = $1 and metric_type = $2
        limit 1
        "#,
    )
    .bind(plan_id)
    .bind(metric_type)
    .fetch_optional(repo.raw())
    .await?;
    Ok(row.map(|row| {
        (
            row.try_get::<Option<i64>, _>("soft_limit").ok().flatten(),
            row.try_get::<Option<i64>, _>("hard_limit").ok().flatten(),
        )
    }))
}

pub(super) async fn load_customer_id(
    repo: Arc<PgAppRepository>,
    user_id: UserId,
) -> Result<Option<String>> {
    let row = sqlx::query("select stripe_customer_id from users where id = $1")
        .bind(user_id.into_uuid())
        .fetch_optional(repo.raw())
        .await?;
    Ok(row.and_then(|row| {
        row.try_get::<Option<String>, _>("stripe_customer_id")
            .ok()
            .flatten()
    }))
}


pub(super) async fn load_usage_summary(
    repo: Arc<PgAppRepository>,
    user_id: UserId,
    days: i32,
) -> Result<UsageSummaryResponse> {
    // PAYG summary: token/request rollup from llm_usage_events (owner-pays,
    // billable only), billed cost from wallet_ledger usage_debit rows — the
    // ledger is the source of truth for money (rate tables drift over time).
    // Both tables are FORCE-RLS → one tx under the caller's user context.
    let days = days.clamp(1, 90);
    let since = Utc::now() - Duration::days(days as i64);

    let mut tx = repo.raw().begin().await?;
    set_current_user(tx.as_mut(), &user_id.to_string()).await?;

    let event_rows = sqlx::query(
        r#"
        select provider,
               model,
               count(*)::bigint as requests,
               coalesce(sum(prompt_tokens), 0)::bigint as prompt_tokens,
               coalesce(sum(completion_tokens), 0)::bigint as completion_tokens,
               coalesce(sum(cached_tokens), 0)::bigint as cached_tokens,
               coalesce(sum(total_tokens), 0)::bigint as total_tokens
        from llm_usage_events
        where owner_user_id = $1 and created_at >= $2 and billable = true
        group by provider, model
        order by total_tokens desc
        "#,
    )
    .bind(user_id.into_uuid())
    .bind(since)
    .fetch_all(tx.as_mut())
    .await?;

    let cost_rows = sqlx::query(
        r#"
        select metadata->>'model' as model,
               coalesce(sum(-amount_fen), 0)::bigint as cost_fen
        from wallet_ledger
        where user_id = $1 and kind = 'usage_debit' and created_at >= $2
        group by 1
        "#,
    )
    .bind(user_id.into_uuid())
    .bind(since)
    .fetch_all(tx.as_mut())
    .await?;

    let daily_rows = sqlx::query(
        r#"
        select day, model,
               coalesce(sum(tokens), 0)::bigint as tokens,
               coalesce(sum(cost_fen), 0)::bigint as cost_fen
        from (
            select date_trunc('day', created_at)::date as day,
                   model,
                   total_tokens::bigint as tokens,
                   0::bigint as cost_fen
            from llm_usage_events
            where owner_user_id = $1 and created_at >= $2 and billable = true
            union all
            select date_trunc('day', created_at)::date as day,
                   metadata->>'model' as model,
                   0::bigint,
                   (-amount_fen)::bigint
            from wallet_ledger
            where user_id = $1 and kind = 'usage_debit' and created_at >= $2
        ) parts
        where model is not null and model <> ''
        group by day, model
        order by day asc
        "#,
    )
    .bind(user_id.into_uuid())
    .bind(since)
    .fetch_all(tx.as_mut())
    .await?;

    tx.commit().await?;

    let mut cost_by_model: HashMap<String, i64> = HashMap::new();
    for row in cost_rows {
        let model: Option<String> = row.try_get("model")?;
        let cost: i64 = row.try_get("cost_fen")?;
        if let Some(model) = model.filter(|m| !m.is_empty()) {
            *cost_by_model.entry(model).or_default() += cost;
        }
    }

    let mut by_model: Vec<ModelUsageRow> = Vec::with_capacity(event_rows.len());
    let mut total_tokens: i64 = 0;
    for row in event_rows {
        let model: String = row.try_get("model")?;
        let row_tokens: i64 = row.try_get("total_tokens")?;
        total_tokens += row_tokens;
        by_model.push(ModelUsageRow {
            provider: row.try_get("provider")?,
            cost_fen: cost_by_model.remove(&model).unwrap_or(0),
            requests: row.try_get("requests")?,
            prompt_tokens: row.try_get("prompt_tokens")?,
            completion_tokens: row.try_get("completion_tokens")?,
            cached_tokens: row.try_get("cached_tokens")?,
            total_tokens: row_tokens,
            model,
        });
    }
    // Ledger debits whose events fell outside billable scope (or model renamed)
    // still surface — money must never silently disappear.
    for (model, cost_fen) in cost_by_model {
        by_model.push(ModelUsageRow {
            provider: String::new(),
            model,
            requests: 0,
            prompt_tokens: 0,
            completion_tokens: 0,
            cached_tokens: 0,
            total_tokens: 0,
            cost_fen,
        });
    }

    let total_cost_fen: i64 = by_model.iter().map(|row| row.cost_fen).sum();

    let daily = daily_rows
        .into_iter()
        .map(|row| {
            let day: chrono::NaiveDate = row.try_get("day")?;
            Ok::<_, anyhow::Error>(DailyModelUsage {
                date: day.format("%Y-%m-%d").to_string(),
                model: row.try_get("model")?,
                tokens: row.try_get("tokens")?,
                cost_fen: row.try_get("cost_fen")?,
            })
        })
        .collect::<Result<Vec<_>>>()?;

    Ok(UsageSummaryResponse {
        days,
        total_tokens,
        total_cost_fen,
        by_model,
        daily,
    })
}
