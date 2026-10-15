-- ADR-0015 §2/§6: local-path source bindings for file-level freshness.
-- One row per locally-bound document; the fingerprint tuple is the
-- authoritative drift verdict (stat coarse filter, sha256 confirm).
-- Cloud-uploaded documents have no row and never enter the mechanism.

CREATE TABLE IF NOT EXISTS document_local_sources (
    document_id UUID PRIMARY KEY REFERENCES documents(id) ON DELETE CASCADE,
    owner_user_id UUID NOT NULL,
    path TEXT NOT NULL,
    mtime_ns BIGINT NOT NULL,
    size_bytes BIGINT NOT NULL,
    sha256_hex TEXT,
    last_scan_ns BIGINT NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

ALTER TABLE document_local_sources ENABLE ROW LEVEL SECURITY;
ALTER TABLE document_local_sources FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_document_local_sources
    ON document_local_sources FOR ALL TO PUBLIC
    USING (
        owner_user_id = NULLIF(current_setting('app.current_user', true), '')::uuid
        OR current_setting('app.current_role', true) = ANY (ARRAY['super_admin'::text, 'admin'::text])
    );
