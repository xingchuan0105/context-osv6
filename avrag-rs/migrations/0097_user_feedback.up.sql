-- D-FB (design 2026-09-28 design-fusion): in-app feedback inbox.
-- User-scoped writes; admin reads through role bypass. Attachments deferred —
-- the first slice collects kind + message + page context only.

SELECT set_config('app.current_role', 'super_admin', true);

CREATE TABLE IF NOT EXISTS user_feedback (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    owner_user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    kind TEXT NOT NULL
        CONSTRAINT user_feedback_kind_check
        CHECK (kind IN ('general', 'bug')),
    message TEXT NOT NULL
        CONSTRAINT user_feedback_message_nonempty
        CHECK (btrim(message) <> ''),
    page_url TEXT NOT NULL DEFAULT '',
    locale TEXT NOT NULL DEFAULT '',
    app_version TEXT NOT NULL DEFAULT '',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_user_feedback_created
    ON user_feedback (created_at DESC);
CREATE INDEX IF NOT EXISTS idx_user_feedback_owner
    ON user_feedback (owner_user_id, created_at DESC);

ALTER TABLE user_feedback ENABLE ROW LEVEL SECURITY;
ALTER TABLE user_feedback FORCE ROW LEVEL SECURITY;

CREATE POLICY tenant_isolation_user_feedback ON user_feedback FOR ALL TO PUBLIC
    USING (
        owner_user_id = NULLIF(current_setting('app.current_user', true), '')::uuid
        OR current_setting('app.current_role', true) = ANY (ARRAY['super_admin'::text, 'admin'::text])
    );
