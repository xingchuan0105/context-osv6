-- D1 (docs/plans/2026-10-11): ingestion pipeline stage + progress on
-- documents so the sources panel can show which stage a processing document
-- is in instead of a bare "处理中". Worker writes per-stage transitions;
-- `pipeline_done`/`pipeline_total` carry counters for paced stages
-- (facet_compile N/130). NULL outside status='processing'.

SELECT set_config('app.current_role', 'super_admin', true);

ALTER TABLE documents
    ADD COLUMN IF NOT EXISTS pipeline_stage VARCHAR(32),
    ADD COLUMN IF NOT EXISTS pipeline_done INTEGER,
    ADD COLUMN IF NOT EXISTS pipeline_total INTEGER;
