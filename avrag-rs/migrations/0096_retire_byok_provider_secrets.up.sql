-- Retire cloud BYOK (design 2026-09-27 platform voice + MCP customization):
-- user-managed provider secrets are gone; platform billing is the only path.
-- Historical migration files stay immutable; this migration removes the live
-- tables and the dead attribution column.

SELECT set_config('app.current_role', 'super_admin', true);

DROP TABLE IF EXISTS provider_secret_audit;
DROP TABLE IF EXISTS user_provider_secrets;

ALTER TABLE llm_usage_events
    DROP COLUMN IF EXISTS credential_source;
