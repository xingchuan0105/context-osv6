-- W6: per-key usage attribution for the platform Jev endpoint (spec §6.1 A9).
-- actor dimension: the contextlm api key that carried the call; NULL for
-- session/JWT traffic. Wallet stays owner-level — this is the per-key split.
ALTER TABLE llm_usage_events
  ADD COLUMN IF NOT EXISTS api_key_id UUID REFERENCES api_keys(id) ON DELETE SET NULL;

CREATE INDEX IF NOT EXISTS idx_llm_usage_api_key
  ON llm_usage_events (api_key_id, created_at DESC);
