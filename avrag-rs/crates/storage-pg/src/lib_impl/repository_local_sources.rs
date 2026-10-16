use super::*;

/// ADR-0015 §2: persistence for `document_local_sources` (local-path bindings).
/// Owner-scoped like every document surface; the join through
/// `workspace_document_bindings` mirrors the current scope-truth model (0086).
impl LocalSourcesRepository {
    /// Bindings of the workspace's live documents — the reconcile scan set.
    /// Tombstoned documents are excluded so a deleting artifact is never
    /// stat-checked back into the surface.
    pub async fn list_bindings(
        &self,
        context: &AuthContext,
        workspace_id: Uuid,
    ) -> Result<Vec<LocalSourceBindingRow>, PgStorageError> {
        let mut tx = self.pool.begin(context).await?;
        let rows = sqlx::query(
            r#"
            select dls.document_id, dls.owner_user_id, dls.path, dls.dir_path,
                   dls.mtime_ns, dls.size_bytes, dls.sha256_hex, dls.last_scan_ns
            from document_local_sources dls
            join workspace_document_bindings wb on wb.artifact_id = dls.document_id
            join documents d on d.id = dls.document_id
            where wb.workspace_id = $1
              and dls.owner_user_id = $2
              and d.status not in ('deleting', 'deleted')
            "#,
        )
        .bind(workspace_id)
        .bind(context.user_id().into_uuid())
        .fetch_all(tx.inner())
        .await?;
        tx.commit().await?;
        rows.iter().map(map_local_source_binding_row).collect()
    }

    pub async fn upsert_binding(
        &self,
        context: &AuthContext,
        binding: &LocalSourceBindingRow,
    ) -> Result<(), PgStorageError> {
        let mut tx = self.pool.begin(context).await?;
        // Self-heal: a binding row pointing at a tombstoned document is
        // residue (its cascade cleanup ran late or the drop failed) — it must
        // not hold the UNIQUE(owner, path) slot hostage.
        sqlx::query(
            r#"
            delete from document_local_sources
            where owner_user_id = $1 and path = $2
              and document_id <> $3
              and document_id in (
                  select id from documents where status in ('deleting', 'deleted')
              )
            "#,
        )
        .bind(Uuid::parse_str(&binding.owner_user_id).map_err(|_| {
            PgStorageError::Validation("local_source_binding", "invalid owner_user_id".to_string())
        })?)
        .bind(&binding.path)
        .bind(Uuid::parse_str(&binding.document_id).map_err(|_| {
            PgStorageError::Validation("local_source_binding", "invalid document_id".to_string())
        })?)
        .execute(tx.inner())
        .await?;
        sqlx::query(
            r#"
            insert into document_local_sources
                (document_id, owner_user_id, path, dir_path, mtime_ns, size_bytes, sha256_hex, last_scan_ns)
            values ($1, $2, $3, $4, $5, $6, $7, $8)
            on conflict (document_id) do update
            set path = excluded.path,
                dir_path = excluded.dir_path,
                mtime_ns = excluded.mtime_ns,
                size_bytes = excluded.size_bytes,
                sha256_hex = excluded.sha256_hex,
                last_scan_ns = excluded.last_scan_ns,
                updated_at = now()
            "#,
        )
        .bind(Uuid::parse_str(&binding.document_id).map_err(|_| {
            PgStorageError::Validation("local_source_binding", "invalid document_id".to_string())
        })?)
        .bind(Uuid::parse_str(&binding.owner_user_id).map_err(|_| {
            PgStorageError::Validation("local_source_binding", "invalid owner_user_id".to_string())
        })?)
        .bind(&binding.path)
        .bind(&binding.dir_path)
        .bind(binding.mtime_ns)
        .bind(binding.size_bytes)
        .bind(&binding.sha256_hex)
        .bind(binding.last_scan_ns)
        .execute(tx.inner())
        .await?;
        tx.commit().await?;
        Ok(())
    }

    /// (owner, path) UNIQUE lookup — add flows consult this before creating a
    /// document so a re-add of an already-bound path is idempotent. Bindings
    /// on tombstoned documents don't count: their path must stay re-bindable
    /// (the cascade deletes them eventually; don't let residue pin the path).
    pub async fn find_binding_by_path(
        &self,
        context: &AuthContext,
        path: &str,
    ) -> Result<Option<LocalSourceBindingRow>, PgStorageError> {
        let mut tx = self.pool.begin(context).await?;
        let row = sqlx::query(
            r#"
            select dls.document_id, dls.owner_user_id, dls.path, dls.dir_path,
                   dls.mtime_ns, dls.size_bytes, dls.sha256_hex, dls.last_scan_ns
            from document_local_sources dls
            join documents d on d.id = dls.document_id
            where dls.owner_user_id = $2 and dls.path = $1
              and d.status not in ('deleting', 'deleted')
            "#,
        )
        .bind(path)
        .bind(context.user_id().into_uuid())
        .fetch_optional(tx.inner())
        .await?;
        tx.commit().await?;
        row.as_ref().map(map_local_source_binding_row).transpose()
    }

    /// Refresh the fingerprint after a scan verdict and stamp `last_scan_ns`.
    /// Returns false when the binding row is gone (concurrent unbind/delete).
    pub async fn update_fingerprint(
        &self,
        context: &AuthContext,
        document_id: Uuid,
        mtime_ns: i64,
        size_bytes: i64,
        sha256_hex: Option<&str>,
        scanned_at_ns: i64,
    ) -> Result<bool, PgStorageError> {
        let mut tx = self.pool.begin(context).await?;
        let result = sqlx::query(
            r#"
            update document_local_sources
            set mtime_ns = $2,
                size_bytes = $3,
                sha256_hex = $4,
                last_scan_ns = $5,
                updated_at = now()
            where document_id = $1 and owner_user_id = $6
            "#,
        )
        .bind(document_id)
        .bind(mtime_ns)
        .bind(size_bytes)
        .bind(sha256_hex)
        .bind(scanned_at_ns)
        .bind(context.user_id().into_uuid())
        .execute(tx.inner())
        .await?;
        tx.commit().await?;
        Ok(result.rows_affected() > 0)
    }

    pub async fn delete_binding(
        &self,
        context: &AuthContext,
        document_id: Uuid,
    ) -> Result<(), PgStorageError> {
        let mut tx = self.pool.begin(context).await?;
        sqlx::query(
            r#"
            delete from document_local_sources
            where document_id = $1 and owner_user_id = $2
            "#,
        )
        .bind(document_id)
        .bind(context.user_id().into_uuid())
        .execute(tx.inner())
        .await?;
        tx.commit().await?;
        Ok(())
    }

    /// ADR-0015 §9: directory mounts of a workspace.
    pub async fn list_dir_bindings(
        &self,
        context: &AuthContext,
        workspace_id: Uuid,
    ) -> Result<Vec<LocalDirBindingRow>, PgStorageError> {
        let mut tx = self.pool.begin(context).await?;
        let rows = sqlx::query(
            r#"
            select workspace_id, owner_user_id, path
            from workspace_local_dirs
            where workspace_id = $1 and owner_user_id = $2
            "#,
        )
        .bind(workspace_id)
        .bind(context.user_id().into_uuid())
        .fetch_all(tx.inner())
        .await?;
        tx.commit().await?;
        rows.iter()
            .map(|row| {
                Ok(LocalDirBindingRow {
                    workspace_id: row.try_get::<Uuid, _>("workspace_id")?.to_string(),
                    owner_user_id: row.try_get::<Uuid, _>("owner_user_id")?.to_string(),
                    path: row.try_get("path")?,
                })
            })
            .collect()
    }

    pub async fn upsert_dir_binding(
        &self,
        context: &AuthContext,
        binding: &LocalDirBindingRow,
    ) -> Result<(), PgStorageError> {
        let mut tx = self.pool.begin(context).await?;
        sqlx::query(
            r#"
            insert into workspace_local_dirs (workspace_id, owner_user_id, path)
            values ($1, $2, $3)
            on conflict (workspace_id, path) do update
            set updated_at = now()
            "#,
        )
        .bind(Uuid::parse_str(&binding.workspace_id).map_err(|_| {
            PgStorageError::Validation("local_dir_binding", "invalid workspace_id".to_string())
        })?)
        .bind(Uuid::parse_str(&binding.owner_user_id).map_err(|_| {
            PgStorageError::Validation("local_dir_binding", "invalid owner_user_id".to_string())
        })?)
        .bind(&binding.path)
        .execute(tx.inner())
        .await?;
        tx.commit().await?;
        Ok(())
    }
}

/// Storage-level row; app-bootstrap converts to `app_core::LocalSourceBinding`
/// (same split as `DocumentTaskSeed`, per adapter layering).
#[derive(Debug, Clone)]
pub struct LocalSourceBindingRow {
    pub document_id: String,
    pub owner_user_id: String,
    pub path: String,
    pub dir_path: Option<String>,
    pub mtime_ns: i64,
    pub size_bytes: i64,
    pub sha256_hex: Option<String>,
    pub last_scan_ns: i64,
}

/// Storage-level row for `workspace_local_dirs`.
#[derive(Debug, Clone)]
pub struct LocalDirBindingRow {
    pub workspace_id: String,
    pub owner_user_id: String,
    pub path: String,
}

fn map_local_source_binding_row(
    row: &sqlx::postgres::PgRow,
) -> Result<LocalSourceBindingRow, PgStorageError> {
    Ok(LocalSourceBindingRow {
        document_id: row.try_get::<Uuid, _>("document_id")?.to_string(),
        owner_user_id: row.try_get::<Uuid, _>("owner_user_id")?.to_string(),
        path: row.try_get("path")?,
        dir_path: row.try_get("dir_path")?,
        mtime_ns: row.try_get("mtime_ns")?,
        size_bytes: row.try_get("size_bytes")?,
        sha256_hex: row.try_get("sha256_hex")?,
        last_scan_ns: row.try_get("last_scan_ns")?,
    })
}
