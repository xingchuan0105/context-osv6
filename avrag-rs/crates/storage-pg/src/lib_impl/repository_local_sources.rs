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
            select dls.document_id, dls.owner_user_id, dls.path, dls.mtime_ns,
                   dls.size_bytes, dls.sha256_hex, dls.last_scan_ns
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
        sqlx::query(
            r#"
            insert into document_local_sources
                (document_id, owner_user_id, path, mtime_ns, size_bytes, sha256_hex, last_scan_ns)
            values ($1, $2, $3, $4, $5, $6, $7)
            on conflict (document_id) do update
            set path = excluded.path,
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
        .bind(binding.mtime_ns)
        .bind(binding.size_bytes)
        .bind(&binding.sha256_hex)
        .bind(binding.last_scan_ns)
        .execute(tx.inner())
        .await?;
        tx.commit().await?;
        Ok(())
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
}

/// Storage-level row; app-bootstrap converts to `app_core::LocalSourceBinding`
/// (same split as `DocumentTaskSeed`, per adapter layering).
#[derive(Debug, Clone)]
pub struct LocalSourceBindingRow {
    pub document_id: String,
    pub owner_user_id: String,
    pub path: String,
    pub mtime_ns: i64,
    pub size_bytes: i64,
    pub sha256_hex: Option<String>,
    pub last_scan_ns: i64,
}

fn map_local_source_binding_row(
    row: &sqlx::postgres::PgRow,
) -> Result<LocalSourceBindingRow, PgStorageError> {
    Ok(LocalSourceBindingRow {
        document_id: row.try_get::<Uuid, _>("document_id")?.to_string(),
        owner_user_id: row.try_get::<Uuid, _>("owner_user_id")?.to_string(),
        path: row.try_get("path")?,
        mtime_ns: row.try_get("mtime_ns")?,
        size_bytes: row.try_get("size_bytes")?,
        sha256_hex: row.try_get("sha256_hex")?,
        last_scan_ns: row.try_get("last_scan_ns")?,
    })
}
