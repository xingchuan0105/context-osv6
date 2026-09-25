-- ADR-0012 §4: DAG stage documents are ordinary workspace documents
-- distinguished only by origin. 'upload' covers every pre-existing row;
-- 'dag_stage' marks conversation-DAG output (search -> synthesize -> stage).
ALTER TABLE documents
    ADD COLUMN IF NOT EXISTS origin TEXT NOT NULL DEFAULT 'upload';
