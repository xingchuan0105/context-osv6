use super::*;
impl AuthRepository {
    pub async fn list_api_keys(
        &self,
        context: &AuthContext,
        workspace_id: Option<Uuid>,
    ) -> Result<Vec<ApiKeyRow>, PgStorageError> {
        let mut tx = self.pool.begin(context).await?;
        let rows = sqlx::query(
            r#"
            select id, owner_user_id, workspace_id, key_prefix, name, permissions, rate_limit_rpm,
                   expires_at, last_used_at, is_active, created_by, created_at, updated_at
            from api_keys
            where is_active = true
              and (
                ($1::uuid is not null and workspace_id = $1)
                or ($1::uuid is null and workspace_id is null)
              )
            order by created_at desc
            "#,
        )
        .bind(workspace_id)
        .fetch_all(tx.inner())
        .await?;
        tx.commit().await?;
        rows.into_iter().map(map_api_key).collect()
    }

    pub async fn create_api_key(
        &self,
        context: &AuthContext,
        workspace_id: Option<Uuid>,
        name: &str,
        permissions: &[String],
        rate_limit_rpm: u32,
        expires_at: Option<DateTime<Utc>>,
    ) -> Result<(ApiKeyRow, String), PgStorageError> {
        let mut tx = self.pool.begin(context).await?;
        ensure_org_and_actor(tx.inner(), context).await?;
        if let Some(workspace_id) = workspace_id {
            let exists = sqlx::query("select 1 from workspaces where id = $1")
                .bind(workspace_id)
                .fetch_optional(tx.inner())
                .await?;
            if exists.is_none() {
                tx.rollback().await?;
                return Err(PgStorageError::NotFound("workspace not found".to_string()));
            }
        }

        let plaintext_key = generate_plaintext_api_key();
        let key_hash = hash_api_key(&plaintext_key);
        let key_prefix = plaintext_key.chars().take(12).collect::<String>();
        let row = sqlx::query(
            r#"
            insert into api_keys (
                owner_user_id, workspace_id, key_hash, key_prefix, name, permissions, rate_limit_rpm, expires_at, created_by
            )
            values ($1, $2, $3, $4, $5, $6, $7, $8, $9)
            returning id, owner_user_id, workspace_id, key_prefix, name, permissions, rate_limit_rpm,
                      expires_at, last_used_at, is_active, created_by, created_at, updated_at
            "#,
        )
        .bind(context.user_id().into_uuid())
        .bind(workspace_id)
        .bind(key_hash)
        .bind(key_prefix)
        .bind(name)
        .bind(contracts::normalize_api_key_permissions(permissions, workspace_id))
        .bind(i32::try_from(rate_limit_rpm).unwrap_or(i32::MAX))
        .bind(expires_at)
        .bind(context.actor_id().map(ActorId::into_uuid))
        .fetch_one(tx.inner())
        .await?;
        tx.commit().await?;
        Ok((map_api_key(row)?, plaintext_key))
    }

    pub async fn revoke_api_key(
        &self,
        context: &AuthContext,
        workspace_id: Option<Uuid>,
        key_id: Uuid,
    ) -> Result<bool, PgStorageError> {
        let mut tx = self.pool.begin(context).await?;
        let result = sqlx::query(
            r#"
            update api_keys
            set is_active = false, updated_at = now()
            where id = $1
              and ($2::uuid is null or workspace_id = $2)
            "#,
        )
        .bind(key_id)
        .bind(workspace_id)
        .execute(tx.inner())
        .await?;
        tx.commit().await?;
        Ok(result.rows_affected() > 0)
    }

    pub async fn list_notifications(
        &self,
        context: &AuthContext,
        user_id: Uuid,
        limit: usize,
        offset: usize,
    ) -> Result<Vec<NotificationRow>, PgStorageError> {
        let mut tx = self.pool.begin(context).await?;
        let rows = sqlx::query(
            r#"
            select id, owner_user_id, user_id, event_type, title, body, data, read_at, created_at, updated_at
            from notifications
            where user_id = $1
            order by created_at desc
            limit $2 offset $3
            "#,
        )
        .bind(user_id)
        .bind(i64::try_from(limit.max(1)).unwrap_or(i64::MAX))
        .bind(i64::try_from(offset).unwrap_or_default())
        .fetch_all(tx.inner())
        .await?;
        tx.commit().await?;
        rows.into_iter().map(map_notification).collect()
    }

    pub async fn mark_notification_read(
        &self,
        context: &AuthContext,
        user_id: Uuid,
        notification_id: Uuid,
    ) -> Result<bool, PgStorageError> {
        let mut tx = self.pool.begin(context).await?;
        let result = sqlx::query(
            r#"
            update notifications
            set read_at = coalesce(read_at, now()),
                updated_at = now()
            where id = $1 and user_id = $2
            "#,
        )
        .bind(notification_id)
        .bind(user_id)
        .execute(tx.inner())
        .await?;
        tx.commit().await?;
        Ok(result.rows_affected() > 0)
    }

    /// 该用户全部未读一次置读；已读行不动（幂等）。
    pub async fn mark_all_notifications_read(
        &self,
        context: &AuthContext,
        user_id: Uuid,
    ) -> Result<usize, PgStorageError> {
        let mut tx = self.pool.begin(context).await?;
        let result = sqlx::query(
            r#"
            update notifications
            set read_at = coalesce(read_at, now()),
                updated_at = now()
            where user_id = $1 and read_at is null
            "#,
        )
        .bind(user_id)
        .execute(tx.inner())
        .await?;
        tx.commit().await?;
        Ok(result.rows_affected() as usize)
    }

    pub async fn create_notification(
        &self,
        context: &AuthContext,
        params: NotificationCreateParams,
    ) -> Result<NotificationRow, PgStorageError> {
        let mut tx = self.pool.begin(context).await?;
        ensure_org_and_actor(tx.inner(), context).await?;
        let row = insert_notification_row(tx.inner(), context.user_id().into_uuid(), params).await?;
        tx.commit().await?;
        map_notification(row)
    }

    /// Admin broadcast: one in-app row per active user (owner_user_id = user_id for B2C).
    pub async fn create_notifications_for_all_users(
        &self,
        _actor_user_id: UserId,
        event_type: &str,
        title: &str,
        body: &str,
        data: serde_json::Value,
    ) -> Result<usize, PgStorageError> {
        let mut tx = self.pool.raw().begin().await?;
        set_current_role(tx.as_mut(), "super_admin").await?;
        let user_ids: Vec<Uuid> = sqlx::query_scalar(
            r#"
            select id from users
            order by created_at asc
            limit 50000
            "#,
        )
        .fetch_all(tx.as_mut())
        .await?;
        let mut created = 0usize;
        for user_id in user_ids {
            let params = NotificationCreateParams {
                user_id,
                event_type: event_type.to_string(),
                title: title.to_string(),
                body: body.to_string(),
                data: data.clone(),
                channels: vec!["in_app".to_string()],
            };
            // B2C: owner scope == user
            insert_notification_row(tx.as_mut(), user_id, params).await?;
            created += 1;
        }
        tx.commit().await?;
        Ok(created)
    }

    pub async fn validate_api_key(
        &self,
        plaintext_key: &str,
    ) -> Result<Option<ValidatedApiKey>, PgStorageError> {
        let mut tx = self.pool.raw().begin().await?;
        set_current_role(tx.as_mut(), "super_admin").await?;
        let row = sqlx::query(
            r#"
            select id, owner_user_id, workspace_id, permissions, created_by, expires_at, is_active, rate_limit_rpm
            from api_keys
            where key_hash = $1
            limit 1
            "#,
        )
        .bind(hash_api_key(plaintext_key))
        .fetch_optional(tx.as_mut())
        .await?;

        let Some(row) = row else {
            tx.commit().await?;
            return Ok(None);
        };

        let is_active: bool = row.try_get("is_active")?;
        let expires_at: Option<DateTime<Utc>> = row.try_get("expires_at").ok().flatten();
        if !is_active || expires_at.is_some_and(|value| value < Utc::now()) {
            tx.commit().await?;
            return Ok(None);
        }

        let id: Uuid = row.try_get("id")?;
        let owner_user_id: Uuid = row.try_get("owner_user_id")?;
        let workspace_id: Option<Uuid> = row.try_get("workspace_id").ok().flatten();
        let permissions = contracts::normalize_api_key_permissions(
            &row
                .try_get::<Vec<String>, _>("permissions")
                .unwrap_or_else(|_| vec![contracts::PERM_QUERY.to_string()]),
            workspace_id,
        );
        let created_by: Option<Uuid> = row.try_get("created_by").ok().flatten();
        let rate_limit_rpm = u32::try_from(row.try_get::<i32, _>("rate_limit_rpm")?).unwrap_or(60);

        sqlx::query(
            r#"
            update api_keys
            set last_used_at = now(),
                updated_at = now()
            where id = $1
            "#,
        )
        .bind(id)
        .execute(tx.as_mut())
        .await?;

        tx.commit().await?;
        Ok(Some(ValidatedApiKey {
            id,
            owner_user_id: UserId::from(owner_user_id),
            workspace_id,
            permissions,
            created_by,
            rate_limit_rpm,
        }))
    }

    pub async fn get_user_profile(
        &self,
        context: &AuthContext,
        user_id: Uuid,
    ) -> Result<Option<UserProfileRow>, PgStorageError> {
        let mut tx = self.pool.begin(context).await?;
        let row = sqlx::query(
            r#"
            select user_id, owner_user_id, expertise_domains, preferred_answer_style, frequently_asked_topics,
                   custom_preferences, structured_profile, inferred_at, inference_version
            from user_profiles
            where user_id = $1
            "#,
        )
        .bind(user_id)
        .fetch_optional(tx.inner())
        .await?;
        tx.commit().await?;
        row.map(map_user_profile).transpose()
    }

    pub async fn upsert_user_profile(
        &self,
        context: &AuthContext,
        profile: &UserProfileRow,
    ) -> Result<(), PgStorageError> {
        let mut tx = self.pool.begin(context).await?;
        ensure_org_and_actor(tx.inner(), context).await?;
        sqlx::query(
            r#"
            insert into user_profiles (
                user_id, owner_user_id, expertise_domains, preferred_answer_style, frequently_asked_topics,
                custom_preferences, structured_profile, inferred_at, inference_version
            )
            values ($1, $2, $3, $4, $5, $6, $7, $8, $9)
            on conflict (user_id) do update
            set expertise_domains = excluded.expertise_domains,
                preferred_answer_style = excluded.preferred_answer_style,
                frequently_asked_topics = excluded.frequently_asked_topics,
                custom_preferences = excluded.custom_preferences,
                structured_profile = excluded.structured_profile,
                inferred_at = excluded.inferred_at,
                inference_version = excluded.inference_version,
                updated_at = now()
            "#,
        )
        .bind(profile.user_id)
        .bind(profile.owner_user_id.into_uuid())
        .bind(serde_json::to_value(&profile.expertise_domains)?)
        .bind(&profile.preferred_answer_style)
        .bind(serde_json::to_value(&profile.frequently_asked_topics)?)
        .bind(&profile.custom_preferences)
        .bind(&profile.structured_profile)
        .bind(profile.inferred_at)
        .bind(&profile.inference_version)
        .execute(tx.inner())
        .await?;
        tx.commit().await?;
        Ok(())
    }

    /// D-FB feedback inbox: submitter-owned insert (RLS scopes to the user).
    pub async fn insert_feedback(
        &self,
        context: &AuthContext,
        kind: &str,
        message: &str,
        page_url: &str,
        locale: &str,
        app_version: &str,
    ) -> Result<FeedbackRow, PgStorageError> {
        let mut tx = self.pool.begin(context).await?;
        let row = sqlx::query(
            r#"
            insert into user_feedback (owner_user_id, kind, message, page_url, locale, app_version)
            values ($1, $2, $3, $4, $5, $6)
            returning id, owner_user_id, kind, message, page_url, locale, app_version, created_at
            "#,
        )
        .bind(context.user_id().into_uuid())
        .bind(kind)
        .bind(message)
        .bind(page_url)
        .bind(locale)
        .bind(app_version)
        .fetch_one(tx.inner())
        .await?;
        tx.commit().await?;
        map_feedback(row)
    }

    /// Admin inbox listing: caller must have passed the admin gate; the query
    /// runs as super_admin so RLS exposes all users' rows.
    pub async fn list_feedback_admin(
        &self,
        limit: usize,
        offset: usize,
    ) -> Result<Vec<FeedbackRow>, PgStorageError> {
        let mut tx = self.pool.raw().begin().await?;
        set_current_role(tx.as_mut(), "super_admin").await?;
        let rows = sqlx::query(
            r#"
            select id, owner_user_id, kind, message, page_url, locale, app_version, created_at
            from user_feedback
            order by created_at desc
            limit $1 offset $2
            "#,
        )
        .bind(i64::try_from(limit.max(1)).unwrap_or(i64::MAX))
        .bind(i64::try_from(offset).unwrap_or_default())
        .fetch_all(tx.as_mut())
        .await?;
        tx.commit().await?;
        rows.into_iter().map(map_feedback).collect()
    }

    pub async fn delete_user_cascade(
        &self,
        _context: &AuthContext,
        user_id: Uuid,
    ) -> Result<bool, PgStorageError> {
        let mut tx = self.pool.raw().begin().await?;
        let row = sqlx::query("select delete_user_cascade($1) as deleted")
            .bind(user_id)
            .fetch_one(tx.as_mut())
            .await?;
        let deleted: i64 = row.try_get("deleted")?;
        tx.commit().await?;
        Ok(deleted > 0)
    }

}
