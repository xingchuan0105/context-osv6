-- ADR-0015 §9 slice-2: directory→workspace bindings for readdir add/remove
-- detection. A mounted directory's files are tracked through ordinary
-- document_local_sources rows carrying `dir_path`; the dir row itself only
-- records that the mount exists.
-- UNIQUE(owner, path) makes "one file, one document" enforceable — a dir scan
-- and a manual add racing the same file converge on one binding instead of
-- two documents recompiling each other.

CREATE TABLE IF NOT EXISTS workspace_local_dirs (
    workspace_id UUID NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
    owner_user_id UUID NOT NULL,
    path TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (workspace_id, path)
);

ALTER TABLE workspace_local_dirs ENABLE ROW LEVEL SECURITY;
ALTER TABLE workspace_local_dirs FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_workspace_local_dirs
    ON workspace_local_dirs FOR ALL TO PUBLIC
    USING (
        owner_user_id = NULLIF(current_setting('app.current_user', true), '')::uuid
        OR current_setting('app.current_role', true) = ANY (ARRAY['super_admin'::text, 'admin'::text])
    );

ALTER TABLE document_local_sources ADD COLUMN IF NOT EXISTS dir_path TEXT;
CREATE INDEX IF NOT EXISTS document_local_sources_dir_path_idx
    ON document_local_sources (owner_user_id, dir_path)
    WHERE dir_path IS NOT NULL;
CREATE UNIQUE INDEX IF NOT EXISTS document_local_sources_owner_path_key
    ON document_local_sources (owner_user_id, path);
