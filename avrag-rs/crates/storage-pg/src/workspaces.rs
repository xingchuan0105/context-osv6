use std::sync::Arc;

use contracts::auth_runtime::AuthContext;
use contracts::workspaces::Workspace;

#[derive(Clone)]
pub struct PgWorkspaceQueries {
    repo: Arc<crate::PgAppRepository>,
}

impl PgWorkspaceQueries {
    pub fn new(repo: Arc<crate::PgAppRepository>) -> Self {
        Self { repo }
    }

    pub async fn list(&self, auth: &AuthContext) -> Result<Vec<Workspace>, crate::PgStorageError> {
        self.repo.list_workspaces(auth).await
    }
}

impl crate::PgAppRepository {
    pub async fn list_workspaces(
        &self,
        context: &AuthContext,
    ) -> Result<Vec<Workspace>, crate::PgStorageError> {
        let mut tx = self.pool.begin(context).await?;
        let rows = sqlx::query(
            r#"
            select
                n.id, n.owner_user_id, n.owner_id, n.title, n.description, n.created_at, n.updated_at,
                greatest(
                    n.updated_at,
                    coalesce(sess.last_touched, n.updated_at),
                    coalesce(docs.last_uploaded, n.updated_at)
                ) as last_active_at,
                coalesce(doc_stats.document_count, 0) as document_count,
                coalesce(doc_stats.status_summary, '{}'::jsonb) as status_summary,
                exists(select 1 from share_tokens st where st.workspace_id = n.id and st.revoked_at is null) as shared
            from workspaces n
            left join lateral (
                select coalesce(sum(cnt), 0)::bigint as document_count,
                    jsonb_object_agg(status, cnt) as status_summary
                from (
                    select d.status, count(*) as cnt
                    from documents d
                    join workspace_document_bindings b on b.artifact_id = d.id
                    where b.workspace_id = n.id
                      and b.owner_user_id = n.owner_user_id
                      and d.owner_user_id = n.owner_user_id
                      and d.status not in ('deleting', 'deleted')
                    group by d.status
                ) sub
            ) doc_stats on true
            left join lateral (
                select max(s.updated_at) as last_touched
                from chat_sessions s
                where s.workspace_id = n.id and s.owner_user_id = n.owner_user_id
            ) sess on true
            left join lateral (
                select max(d.created_at) as last_uploaded
                from documents d
                join workspace_document_bindings b on b.artifact_id = d.id
                where b.workspace_id = n.id
                  and b.owner_user_id = n.owner_user_id
                  and d.owner_user_id = n.owner_user_id
                  and d.status not in ('deleting', 'deleted')
            ) docs on true
            where n.owner_user_id = $1
            order by last_active_at desc, n.created_at desc
            "#,
        )
        .bind(context.user_id().into_uuid())
        .fetch_all(tx.inner())
        .await?;
        tx.commit().await?;
        rows.into_iter().map(crate::map_notebook).collect()
    }
}
