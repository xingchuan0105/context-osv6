use super::*;
impl DocumentRepository {
    pub async fn set_document_status(
        &self,
        context: &AuthContext,
        document_id: Uuid,
        status: DocumentStatus,
    ) -> Result<bool, PgStorageError> {
        if matches!(status, DocumentStatus::Deleting | DocumentStatus::Deleted) {
            return Ok(false);
        }
        let mut tx = self.pool.begin(context).await?;
        let result = sqlx::query(
            r#"
            update documents
            set status = $2, updated_at = now(),
                pipeline_stage = case when $2 = 'processing' then pipeline_stage else null end,
                pipeline_done = case when $2 = 'processing' then pipeline_done else null end,
                pipeline_total = case when $2 = 'processing' then pipeline_total else null end
            where id = $1
              and owner_user_id = $3
              and status not in ('deleting', 'deleted')
            "#,
        )
        .bind(document_id)
        .bind(document_status_str(&status))
        .bind(context.user_id().into_uuid())
        .execute(tx.inner())
        .await?;
        tx.commit().await?;
        Ok(result.rows_affected() > 0)
    }

    pub async fn document_upload_is_mutable(
        &self,
        context: &AuthContext,
        document_id: Uuid,
    ) -> Result<Option<DocumentStatus>, PgStorageError> {
        let mut tx = self.pool.begin(context).await?;
        let row = sqlx::query("select status from documents where id = $1 and owner_user_id = $2")
            .bind(document_id)
            .bind(context.user_id().into_uuid())
            .fetch_optional(tx.inner())
            .await?;
        tx.commit().await?;
        row.map(|row| {
            let status: String = row.try_get("status")?;
            Ok(parse_document_status(&status))
        })
        .transpose()
    }

    pub async fn record_document_upload_validation(
        &self,
        context: &AuthContext,
        document_id: Uuid,
        size_bytes: u64,
        sha256_hex: Option<&str>,
    ) -> Result<DocumentUploadMutationOutcome, PgStorageError> {
        let mut tx = self.pool.begin(context).await?;
        let row = sqlx::query("select status from documents where id = $1 and owner_user_id = $2 for update")
            .bind(document_id)
            .bind(context.user_id().into_uuid())
            .fetch_optional(tx.inner())
            .await?;
        let Some(row) = row else {
            tx.commit().await?;
            return Ok(DocumentUploadMutationOutcome::NotFound);
        };
        let status = parse_document_status(&row.try_get::<String, _>("status")?);
        if !document_upload_status_is_mutable(&status) {
            tx.commit().await?;
            return Ok(DocumentUploadMutationOutcome::StatusConflict(status));
        }

        sqlx::query(
            r#"
            update documents
            set upload_size_bytes = $2,
                upload_sha256 = $3,
                upload_validated_at = now(),
                upload_validation_error = null,
                updated_at = now()
            where id = $1
              and owner_user_id = $4
            "#,
        )
        .bind(document_id)
        .bind(i64::try_from(size_bytes).unwrap_or(i64::MAX))
        .bind(context.user_id().into_uuid())
        .bind(sha256_hex)
        .execute(tx.inner())
        .await?;
        tx.commit().await?;
        Ok(DocumentUploadMutationOutcome::Updated)
    }

    pub async fn set_document_upload_invalid(
        &self,
        context: &AuthContext,
        document_id: Uuid,
        validation_error: &str,
    ) -> Result<DocumentUploadMutationOutcome, PgStorageError> {
        let mut tx = self.pool.begin(context).await?;
        let row = sqlx::query("select status from documents where id = $1 for update")
            .bind(document_id)
            .fetch_optional(tx.inner())
            .await?;
        let Some(row) = row else {
            tx.commit().await?;
            return Ok(DocumentUploadMutationOutcome::NotFound);
        };
        let status = parse_document_status(&row.try_get::<String, _>("status")?);
        if !document_upload_status_is_mutable(&status) {
            tx.commit().await?;
            return Ok(DocumentUploadMutationOutcome::StatusConflict(status));
        }

        sqlx::query(
            r#"
            update documents
            set status = 'upload_invalid',
                upload_size_bytes = null,
                upload_sha256 = null,
                upload_validated_at = now(),
                upload_validation_error = $2,
                updated_at = now()
            where id = $1
              and owner_user_id = $3
            "#,
        )
        .bind(document_id)
        .bind(validation_error)
        .bind(context.user_id().into_uuid())
        .execute(tx.inner())
        .await?;
        tx.commit().await?;
        Ok(DocumentUploadMutationOutcome::Updated)
    }

    pub async fn get_document_upload_validation(
        &self,
        context: &AuthContext,
        document_id: Uuid,
    ) -> Result<Option<DocumentUploadValidation>, PgStorageError> {
        let mut tx = self.pool.begin(context).await?;
        let row = sqlx::query(
            r#"
            select upload_size_bytes, upload_sha256, upload_validated_at, upload_validation_error
            from documents
            where id = $1 and owner_user_id = $2
            "#,
        )
        .bind(document_id)
        .bind(context.user_id().into_uuid())
        .fetch_optional(tx.inner())
        .await?;
        tx.commit().await?;
        row.map(map_document_upload_validation).transpose()
    }

    pub async fn update_document(
        &self,
        context: &AuthContext,
        document_id: Uuid,
        filename: Option<&str>,
        status: Option<DocumentStatus>,
    ) -> Result<bool, PgStorageError> {
        if matches!(
            status,
            Some(DocumentStatus::Deleting | DocumentStatus::Deleted)
        ) {
            return Ok(false);
        }
        let mut tx = self.pool.begin(context).await?;
        let status_text = status.as_ref().map(document_status_str);
        let result = sqlx::query(
            r#"
            update documents
            set file_name = coalesce($2, file_name),
                status = coalesce($3, status),
                updated_at = now()
            where id = $1
              and owner_user_id = $4
              and status not in ('deleting', 'deleted')
            "#,
        )
        .bind(document_id)
        .bind(filename)
        .bind(status_text)
        .bind(context.user_id().into_uuid())
        .execute(tx.inner())
        .await?;
        tx.commit().await?;
        Ok(result.rows_affected() > 0)
    }

    pub async fn delete_document(
        &self,
        context: &AuthContext,
        document_id: Uuid,
    ) -> Result<DocumentDeletionOutcome, PgStorageError> {
        let mut tx = self.pool.begin(context).await?;
        ensure_org_and_actor(tx.inner(), context).await?;
        let row = sqlx::query(
            r#"
            select id, owner_user_id, file_name, mime_type, file_size, status, object_path
            from documents
            where id = $1 and owner_user_id = $2
            for update
            "#,
        )
        .bind(document_id)
        .bind(context.user_id().into_uuid())
        .fetch_optional(tx.inner())
        .await?;

        let Some(row) = row else {
            tx.commit().await?;
            return Ok(DocumentDeletionOutcome::NotFound);
        };

        let owner_user_id: Uuid = row.try_get("owner_user_id")?;
        let status_text: String = row.try_get("status")?;
        let status = parse_document_status(&status_text);

        if matches!(status, DocumentStatus::Deleted) {
            tx.commit().await?;
            return Ok(DocumentDeletionOutcome::AlreadyDeleted);
        }

        let task_inserted = insert_document_cleanup_task(
            tx.inner(),
            owner_user_id,
            document_id,
            context.actor_id().map(ActorId::into_uuid),
            &row,
        )
        .await?;

        if matches!(status, DocumentStatus::Deleting) {
            tx.commit().await?;
            return Ok(DocumentDeletionOutcome::AlreadyDeleting { task_inserted });
        }

        sqlx::query(
            r#"
            update documents
            set status = 'deleting',
                deletion_requested_at = coalesce(deletion_requested_at, now()),
                deletion_error = null,
                updated_at = now()
            where id = $1 and owner_user_id = $2
            "#,
        )
        .bind(document_id)
        .bind(context.user_id().into_uuid())
        .execute(tx.inner())
        .await?;

        sqlx::query(
            r#"
            update ingestion_tasks
            set status = 'dead_letter',
                dead_lettered_at = coalesce(dead_lettered_at, now()),
                last_failed_at = coalesce(last_failed_at, now()),
                last_error = coalesce(last_error, 'document deletion requested'),
                locked_at = null,
                locked_by = null,
                lock_token = null,
                updated_at = now()
            where owner_user_id = $1
              and document_id = $2
              and status in ('queued', 'processing')
              and dead_lettered_at is null
            "#,
        )
        .bind(owner_user_id)
        .bind(document_id)
        .execute(tx.inner())
        .await?;

        tx.commit().await?;
        Ok(DocumentDeletionOutcome::Queued { task_inserted })
    }

    /// W2e: soft-delete + enqueue cleanup only when no binding of either kind
    /// remains. The zero-binding check and the status flip run in one locked
    /// transaction, so concurrent binding deletes cannot double-enqueue.
    pub async fn delete_document_if_unbound(
        &self,
        context: &AuthContext,
        document_id: Uuid,
    ) -> Result<bool, PgStorageError> {
        let mut tx = self.pool.begin(context).await?;
        let row = sqlx::query(
            r#"
            select id
            from documents
            where id = $1
              and owner_user_id = $2
              and status not in ('deleting', 'deleted')
              and not exists (
                  select 1 from conversation_document_bindings b where b.artifact_id = documents.id
              )
              and not exists (
                  select 1 from workspace_document_bindings b where b.artifact_id = documents.id
              )
            for update
            "#,
        )
        .bind(document_id)
        .bind(context.user_id().into_uuid())
        .fetch_optional(tx.inner())
        .await?;
        tx.commit().await?;
        if row.is_none() {
            return Ok(false);
        }
        // Reuses the full document deletion flow: soft delete + cleanup task +
        // ingestion dead-letter (worker claims and cleans every store).
        let outcome = self.delete_document(context, document_id).await?;
        Ok(matches!(
            outcome,
            DocumentDeletionOutcome::Queued { .. }
                | DocumentDeletionOutcome::AlreadyDeleting { .. }
        ))
    }

    pub async fn get_document_status(
        &self,
        context: &AuthContext,
        document_id: Uuid,
    ) -> Result<Option<DocumentStatus>, PgStorageError> {
        let mut tx = self.pool.begin(context).await?;
        let row = sqlx::query("select status from documents where id = $1 and owner_user_id = $2")
            .bind(document_id)
            .bind(context.user_id().into_uuid())
            .fetch_optional(tx.inner())
            .await?;
        tx.commit().await?;
        row.map(|row| {
            let status: String = row.try_get("status")?;
            Ok(parse_document_status(&status))
        })
        .transpose()
    }

    pub async fn set_document_status_for_ingestion_task(
        &self,
        context: &AuthContext,
        document_id: Uuid,
        status: DocumentStatus,
        task_id: &str,
        lock_token: Option<&str>,
    ) -> Result<bool, PgStorageError> {
        if matches!(status, DocumentStatus::Deleting | DocumentStatus::Deleted) {
            return Ok(false);
        }
        let Some(lock_token) = lock_token else {
            return Ok(false);
        };
        let task_id = match Uuid::parse_str(task_id) {
            Ok(value) => value,
            Err(_) => return Ok(false),
        };
        let lock_token = match Uuid::parse_str(lock_token) {
            Ok(value) => value,
            Err(_) => return Ok(false),
        };

        let mut tx = self.pool.begin(context).await?;
        let result = sqlx::query(
            r#"
            update documents d
            set status = $2, updated_at = now(),
                pipeline_stage = case when $2 = 'processing' then d.pipeline_stage else null end,
                pipeline_done = case when $2 = 'processing' then d.pipeline_done else null end,
                pipeline_total = case when $2 = 'processing' then d.pipeline_total else null end
            where d.id = $1
              and d.owner_user_id = $3
              and d.status not in ('deleting', 'deleted')
              and exists (
                  select 1
                  from ingestion_tasks it
                  where it.owner_user_id = d.owner_user_id
                    and it.document_id = d.id
                    and it.task_id = $4
                    and it.lock_token = $5
                    and it.status = 'processing'
                    and it.dead_lettered_at is null
              )
            "#,
        )
        .bind(document_id)
        .bind(document_status_str(&status))
        .bind(context.user_id().into_uuid())
        .bind(task_id)
        .bind(lock_token)
        .execute(tx.inner())
        .await?;
        tx.commit().await?;
        Ok(result.rows_affected() > 0)
    }

    /// D1 pipeline progress write (lease-guarded): the worker reports which
    /// ingestion stage a processing document sits in. Only lands while the
    /// document is `processing` under this task's live lease — a stale or
    /// finished run cannot resurrect progress onto a terminal row.
    #[allow(clippy::too_many_arguments)]
    pub async fn update_document_pipeline_stage(
        &self,
        context: &AuthContext,
        document_id: Uuid,
        task_id: &str,
        lock_token: Option<&str>,
        stage: &str,
        done: Option<i32>,
        total: Option<i32>,
    ) -> Result<bool, PgStorageError> {
        let Some(lock_token) = lock_token else {
            return Ok(false);
        };
        let (task_id, lock_token) = match (Uuid::parse_str(task_id), Uuid::parse_str(lock_token)) {
            (Ok(t), Ok(l)) => (t, l),
            _ => return Ok(false),
        };
        let mut tx = self.pool.begin(context).await?;
        let result = sqlx::query(
            r#"
            update documents d
            set pipeline_stage = $2,
                pipeline_done = $3,
                pipeline_total = $4,
                updated_at = now()
            where d.id = $1
              and d.owner_user_id = $5
              and d.status = 'processing'
              and exists (
                  select 1
                  from ingestion_tasks it
                  where it.owner_user_id = d.owner_user_id
                    and it.document_id = d.id
                    and it.task_id = $6
                    and it.lock_token = $7
                    and it.status = 'processing'
                    and it.dead_lettered_at is null
              )
            "#,
        )
        .bind(document_id)
        .bind(stage)
        .bind(done)
        .bind(total)
        .bind(context.user_id().into_uuid())
        .bind(task_id)
        .bind(lock_token)
        .execute(tx.inner())
        .await?;
        tx.commit().await?;
        Ok(result.rows_affected() > 0)
    }

    pub async fn document_allows_ingestion_side_effects(
        &self,
        context: &AuthContext,
        document_id: Uuid,
        task_id: &str,
        lock_token: Option<&str>,
    ) -> Result<bool, PgStorageError> {
        let Some(lock_token) = lock_token else {
            return Ok(false);
        };
        let task_id = match Uuid::parse_str(task_id) {
            Ok(value) => value,
            Err(_) => return Ok(false),
        };
        let lock_token = match Uuid::parse_str(lock_token) {
            Ok(value) => value,
            Err(_) => return Ok(false),
        };

        let mut tx = self.pool.begin(context).await?;
        let row = sqlx::query(
            r#"
            select exists(
                select 1
                from documents d
                join ingestion_tasks it
                  on it.owner_user_id = d.owner_user_id
                 and it.document_id = d.id
                where d.owner_user_id = $1
                  and d.id = $2
                  and d.status not in ('deleting', 'deleted')
                  and it.task_id = $3
                  and it.lock_token = $4
                  and it.status = 'processing'
                  and it.dead_lettered_at is null
            ) as allowed
            "#,
        )
        .bind(context.user_id().into_uuid())
        .bind(document_id)
        .bind(task_id)
        .bind(lock_token)
        .fetch_one(tx.inner())
        .await?;
        tx.commit().await?;
        Ok(row.try_get("allowed")?)
    }

    /// Body + multimodal index counts for a document (owner-scoped).
    /// Used for terminal integrity: refuse empty completed and dual-check vs materialize.
    pub async fn document_ingest_content_counts(
        &self,
        context: &AuthContext,
        document_id: Uuid,
    ) -> Result<(i64, i64), PgStorageError> {
        let mut tx = self.pool.begin(context).await?;
        let row = sqlx::query(
            r#"
            select
              (
                select count(*)::bigint
                from chunks c
                where c.document_id = $1
                  and c.owner_user_id = $2
                  and c.chunk_type = 'body'
              ) as body_chunks,
              (
                select count(*)::bigint
                from document_multimodal_chunks m
                where m.document_id = $1
                  and m.owner_user_id = $2
              ) as multimodal_chunks
            "#,
        )
        .bind(document_id)
        .bind(context.user_id().into_uuid())
        .fetch_one(tx.inner())
        .await?;
        tx.commit().await?;
        Ok((
            row.try_get::<i64, _>("body_chunks")?,
            row.try_get::<i64, _>("multimodal_chunks")?,
        ))
    }

    /// True when the document has body chunks and/or multimodal chunks suitable
    /// for retrieval. Used to refuse `completed` with empty index content.
    pub async fn document_has_ingest_content(
        &self,
        context: &AuthContext,
        document_id: Uuid,
    ) -> Result<bool, PgStorageError> {
        let (body, multimodal) = self
            .document_ingest_content_counts(context, document_id)
            .await?;
        Ok(body > 0 || multimodal > 0)
    }

    pub async fn update_document_summary(
        &self,
        context: &AuthContext,
        document_id: Uuid,
        summary: &common::SummaryOutput,
        task_id: Option<&str>,
        lock_token: Option<&str>,
    ) -> Result<(), PgStorageError> {
        let task_id = task_id
            .map(Uuid::parse_str)
            .transpose()
            .map_err(|_| PgStorageError::NotFound("ingestion task not found".to_string()))?;
        let lock_token = lock_token
            .map(Uuid::parse_str)
            .transpose()
            .map_err(|_| PgStorageError::NotFound("ingestion task lease not found".to_string()))?;
        if task_id.is_some() && lock_token.is_none() {
            return Err(PgStorageError::NotFound(
                "ingestion task lease not found".to_string(),
            ));
        }

        let mut tx = self.pool.begin(context).await?;
        let metadata = serde_json::json!({});
        let owner_user_id = context.user_id().into_uuid();
        let result = sqlx::query(
            r#"
            update chunks c
            set content = $2, metadata = $3
            where c.document_id = $1
              and c.chunk_type = 'summary'
              and c.owner_user_id = $4
              and exists (
                  select 1
                  from documents d
                  where d.id = c.document_id
                    and d.owner_user_id = c.owner_user_id
                    and d.status not in ('deleting', 'deleted')
                  for update
              )
              and (
                  $5::uuid is null
                  or exists (
                      select 1
                      from ingestion_tasks it
                      where it.owner_user_id = c.owner_user_id
                        and it.document_id = c.document_id
                        and it.task_id = $5
                        and it.lock_token = $6
                        and it.status = 'processing'
                        and it.dead_lettered_at is null
                  )
              )
            "#,
        )
        .bind(document_id)
        .bind(&summary.summary_text)
        .bind(&metadata)
        .bind(owner_user_id)
        .bind(task_id)
        .bind(lock_token)
        .execute(tx.inner())
        .await?;

        if result.rows_affected() == 0 {
            let result = sqlx::query(
                r#"
                insert into chunks (id, owner_user_id, document_id, chunk_type, content, metadata)
                select gen_random_uuid(), $4, $1, 'summary', $2, $3
                where exists (
                    select 1
                    from documents d
                    where d.id = $1
                      and d.owner_user_id = $4
                      and d.status not in ('deleting', 'deleted')
                    for update
                )
                  and (
                      $5::uuid is null
                      or exists (
                          select 1
                          from ingestion_tasks it
                          where it.owner_user_id = $4
                            and it.document_id = $1
                            and it.task_id = $5
                            and it.lock_token = $6
                            and it.status = 'processing'
                            and it.dead_lettered_at is null
                      )
                  )
                "#,
            )
            .bind(document_id)
            .bind(&summary.summary_text)
            .bind(&metadata)
            .bind(owner_user_id)
            .bind(task_id)
            .bind(lock_token)
            .execute(tx.inner())
            .await?;
            if result.rows_affected() == 0 {
                tx.rollback().await?;
                return Err(PgStorageError::NotFound("document not found".to_string()));
            }
        }
        tx.commit().await?;
        Ok(())
    }

    pub async fn update_document_profile(
        &self,
        context: &AuthContext,
        document_id: Uuid,
        profile: &common::SummaryMetadata,
        task_id: Option<&str>,
        lock_token: Option<&str>,
    ) -> Result<(), PgStorageError> {
        let task_id = task_id
            .map(Uuid::parse_str)
            .transpose()
            .map_err(|_| PgStorageError::NotFound("ingestion task not found".to_string()))?;
        let lock_token = lock_token
            .map(Uuid::parse_str)
            .transpose()
            .map_err(|_| PgStorageError::NotFound("ingestion task lease not found".to_string()))?;
        if task_id.is_some() && lock_token.is_none() {
            return Err(PgStorageError::NotFound(
                "ingestion task lease not found".to_string(),
            ));
        }

        let mut tx = self.pool.begin(context).await?;
        let metadata = serde_json::to_value(profile).unwrap_or_default();
        let owner_user_id = context.user_id().into_uuid();
        let result = sqlx::query(
            r#"
            update chunks c
            set metadata = $2
            where c.document_id = $1
              and c.chunk_type = 'profile'
              and c.owner_user_id = $3
              and exists (
                  select 1
                  from documents d
                  where d.id = c.document_id
                    and d.owner_user_id = c.owner_user_id
                    and d.status not in ('deleting', 'deleted')
                  for update
              )
              and (
                  $4::uuid is null
                  or exists (
                      select 1
                      from ingestion_tasks it
                      where it.owner_user_id = c.owner_user_id
                        and it.document_id = c.document_id
                        and it.task_id = $4
                        and it.lock_token = $5
                        and it.status = 'processing'
                        and it.dead_lettered_at is null
                  )
              )
            "#,
        )
        .bind(document_id)
        .bind(&metadata)
        .bind(owner_user_id)
        .bind(task_id)
        .bind(lock_token)
        .execute(tx.inner())
        .await?;

        if result.rows_affected() == 0 {
            let result = sqlx::query(
                r#"
                insert into chunks (id, owner_user_id, document_id, chunk_type, content, metadata)
                select gen_random_uuid(), $3, $1, 'profile', '', $2
                where exists (
                    select 1
                    from documents d
                    where d.id = $1
                      and d.owner_user_id = $3
                      and d.status not in ('deleting', 'deleted')
                    for update
                )
                  and (
                      $4::uuid is null
                      or exists (
                          select 1
                          from ingestion_tasks it
                          where it.owner_user_id = $3
                            and it.document_id = $1
                            and it.task_id = $4
                            and it.lock_token = $5
                            and it.status = 'processing'
                            and it.dead_lettered_at is null
                      )
                  )
                "#,
            )
            .bind(document_id)
            .bind(&metadata)
            .bind(owner_user_id)
            .bind(task_id)
            .bind(lock_token)
            .execute(tx.inner())
            .await?;
            if result.rows_affected() == 0 {
                tx.rollback().await?;
                return Err(PgStorageError::NotFound("document not found".to_string()));
            }
        }
        tx.commit().await?;
        Ok(())
    }

}
