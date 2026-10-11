SELECT set_config('app.current_role', 'super_admin', true);

ALTER TABLE documents
    DROP COLUMN IF EXISTS pipeline_stage,
    DROP COLUMN IF EXISTS pipeline_done,
    DROP COLUMN IF EXISTS pipeline_total;
