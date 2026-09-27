-- Restore BYOK storage shape (structure only — ciphertext data is unrecoverable
-- once the up migration ran).

SELECT set_config('app.current_role', 'super_admin', true);

ALTER TABLE llm_usage_events
    ADD COLUMN IF NOT EXISTS credential_source TEXT NOT NULL DEFAULT 'official';

CREATE TABLE IF NOT EXISTS user_provider_secrets (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    owner_user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    workspace_id UUID NULL REFERENCES workspaces(id) ON DELETE CASCADE,
    purpose TEXT NOT NULL
        CONSTRAINT user_provider_secrets_purpose_check
        CHECK (purpose IN ('llm', 'embedding', 'rerank', 'quick_chat')),
    provider TEXT NOT NULL,
    base_url TEXT NULL,
    model_hint TEXT NULL,
    ciphertext BYTEA NOT NULL,
    nonce BYTEA NOT NULL,
    key_fingerprint TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    revoked_at TIMESTAMPTZ NULL
);

CREATE UNIQUE INDEX IF NOT EXISTS uq_user_provider_secrets_account_active
    ON user_provider_secrets (owner_user_id, purpose)
    WHERE revoked_at IS NULL AND workspace_id IS NULL;

CREATE UNIQUE INDEX IF NOT EXISTS uq_user_provider_secrets_workspace_active
    ON user_provider_secrets (owner_user_id, workspace_id, purpose)
    WHERE revoked_at IS NULL AND workspace_id IS NOT NULL;

CREATE UNIQUE INDEX IF NOT EXISTS uq_user_provider_secrets_quick_chat_active
    ON user_provider_secrets (owner_user_id)
    WHERE revoked_at IS NULL AND purpose = 'quick_chat';

CREATE INDEX IF NOT EXISTS idx_user_provider_secrets_owner
    ON user_provider_secrets (owner_user_id)
    WHERE revoked_at IS NULL;

CREATE TABLE IF NOT EXISTS provider_secret_audit (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    owner_user_id UUID NOT NULL,
    secret_id UUID,
    purpose TEXT NOT NULL,
    provider TEXT NOT NULL,
    action TEXT NOT NULL,
    workspace_id UUID,
    request_id TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_provider_secret_audit_owner_created
    ON provider_secret_audit (owner_user_id, created_at DESC);
