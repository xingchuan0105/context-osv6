DROP INDEX IF EXISTS idx_llm_usage_api_key;
ALTER TABLE llm_usage_events DROP COLUMN IF EXISTS api_key_id;
