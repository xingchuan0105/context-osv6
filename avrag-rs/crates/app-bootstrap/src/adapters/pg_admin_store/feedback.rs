    async fn submit_feedback(
        &self,
        auth: &AuthContext,
        user_id: Uuid,
        kind: &str,
        message: &str,
        page_url: &str,
        locale: &str,
        app_version: &str,
    ) -> Result<FeedbackRow, AppError> {
        let _ = user_id;
        self.repo
            .auth()
            .insert_feedback(auth, kind, message, page_url, locale, app_version)
            .await
            .map_err(map_pg_error)
    }

    async fn list_feedback(
        &self,
        auth: &AuthContext,
        limit: usize,
        offset: usize,
    ) -> Result<Vec<FeedbackRow>, AppError> {
        // Role gate first (same shape as broadcast_notification), then the
        // inbox read runs elevated so RLS exposes all users' rows.
        let mut gate = self.begin_admin_tx(auth).await?;
        gate.rollback()
            .await
            .map_err(|e| AppError::internal(e.to_string()))?;
        self.repo
            .auth()
            .list_feedback_admin(limit, offset)
            .await
            .map_err(map_pg_error)
    }
