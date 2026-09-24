-- Jev Wiki facet plane (ADR-0012): lexical chunks carry canonical body
-- coordinates; chunk-level noul judgments land in chunk_facet; doc_facet is a
-- derived MAX aggregate; facet_labels is the closed six-axis dictionary.
--
-- text_dense NOT NULL predates the lexical-only write path (W1): the vector
-- column is retired in the W7 vector teardown; until then it stays nullable
-- so lexical inserts can omit it.
ALTER TABLE rag_text_chunks
    ALTER COLUMN text_dense DROP NOT NULL,
    ADD COLUMN IF NOT EXISTS body_offset BIGINT,
    ADD COLUMN IF NOT EXISTS body_len BIGINT;

-- chunk_facet references rag_text_chunks(chunk_id): requires a unique
-- constraint. chunk_id is generated per chunk and id == chunk_id::text, so
-- uniqueness holds by construction; the DO block keeps the migration
-- idempotent.
DO $$
BEGIN
    IF NOT EXISTS (
        SELECT 1 FROM pg_constraint WHERE conname = 'rag_text_chunks_chunk_id_key'
    ) THEN
        ALTER TABLE rag_text_chunks
            ADD CONSTRAINT rag_text_chunks_chunk_id_key UNIQUE (chunk_id);
    END IF;
END $$;

CREATE TABLE IF NOT EXISTS facet_labels (
    axis        TEXT NOT NULL,
    label       TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    PRIMARY KEY (axis, label)
);

INSERT INTO facet_labels (axis, label, description) VALUES
    ('subject',   'person',        'a specific individual person'),
    ('subject',   'organization',  'a team, company, institution, or group'),
    ('subject',   'place',         'a location or geographic entity'),
    ('subject',   'work',          'a creative work (book, film, album, game)'),
    ('subject',   'event',         'a specific named event or competition'),
    ('domain',    'politics',      'government, law, policy, international affairs'),
    ('domain',    'sports',        'sports, games, competitions, athletes'),
    ('domain',    'arts',          'arts, entertainment, culture'),
    ('domain',    'science',       'science, technology, nature'),
    ('domain',    'history',       'historical events, periods, figures'),
    ('domain',    'business',      'economy, commerce, companies, finance'),
    ('domain',    'health',        'medicine, health, living things'),
    ('domain',    'media',         'news media, journalism, publishing'),
    ('domain',    'religion',      'religion, belief, mythology'),
    ('form',      'narrative',     'a story or account of events told in prose'),
    ('form',      'record',        'structured data: results table, roster, stats, list'),
    ('form',      'commentary',    'opinion, analysis, or evaluation'),
    ('form',      'news',          'a news report of a recent event'),
    ('form',      'reference',     'an encyclopedia-style reference entry'),
    ('form',      'guide',         'instructions, how-to, or curated overview'),
    ('time',      'point',         'centers on a single dated event'),
    ('time',      'span',          'covers a delimited period or era'),
    ('time',      'series',        'one installment in a recurring series'),
    ('time',      'lifespan',      'follows a person or entity across a lifetime'),
    ('space',     'local',         'a city or small area'),
    ('space',     'regional',      'a region or province within a country'),
    ('space',     'national',      'one country'),
    ('space',     'international', 'several countries or a defined international circuit'),
    ('space',     'global',        'worldwide scope'),
    ('relation',  'enumeration',   'lists members, results, or ranked entries'),
    ('relation',  'comparison',    'contrasts two or more things'),
    ('relation',  'lineage',       'succession, descent, or membership-in-a-line'),
    ('relation',  'transaction',   'exchanges, deals, or interactions'),
    ('relation',  'contest',       'competition, rivalry, or opposition')
ON CONFLICT (axis, label) DO NOTHING;

-- Raw noul distribution per chunk; unthresholded. One row per
-- (chunk, axis, label) judgment. Facet reuse across re-ingest matches on
-- (body_offset, body_len, text_sha256).
CREATE TABLE IF NOT EXISTS chunk_facet (
    chunk_id      UUID NOT NULL REFERENCES rag_text_chunks (chunk_id) ON DELETE CASCADE,
    owner_user_id UUID NOT NULL,
    workspace_id  UUID,
    doc_id        UUID NOT NULL,
    parse_run_id  UUID NOT NULL,
    axis          TEXT NOT NULL,
    label         TEXT NOT NULL,
    p             REAL NOT NULL,
    body_offset   BIGINT,
    body_len      BIGINT,
    text_sha256   TEXT,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (chunk_id, axis, label),
    FOREIGN KEY (axis, label) REFERENCES facet_labels (axis, label)
);

-- Posting list: scoped (owner, workspace) + (axis, label) ordered by p.
CREATE INDEX IF NOT EXISTS chunk_facet_posting
    ON chunk_facet (owner_user_id, workspace_id, axis, label, p DESC);
CREATE INDEX IF NOT EXISTS chunk_facet_doc
    ON chunk_facet (doc_id, parse_run_id);

-- Document-level facet distribution, derived as MAX(p) over chunk_facet rows.
-- Rebuilt wholesale whenever a document's facets are recompiled.
CREATE TABLE IF NOT EXISTS doc_facet (
    doc_id        UUID NOT NULL,
    owner_user_id UUID NOT NULL,
    workspace_id  UUID,
    axis          TEXT NOT NULL,
    label         TEXT NOT NULL,
    p             REAL NOT NULL,
    updated_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (doc_id, axis, label),
    FOREIGN KEY (axis, label) REFERENCES facet_labels (axis, label)
);

CREATE INDEX IF NOT EXISTS doc_facet_posting
    ON doc_facet (owner_user_id, workspace_id, axis, label, p DESC);

-- Deny-by-default tenant policies, same owner/admin GUC contract as the
-- other owner_user_id tables (mirrors _mig0083_tenant_policy; facet_labels
-- is a shared dictionary and stays unforced).
DO $mig0091_targets$
DECLARE
    target RECORD;
BEGIN
    FOR target IN SELECT * FROM (VALUES
        ('chunk_facet'),
        ('doc_facet')
    ) AS t(tbl)
    LOOP
        IF EXISTS (
            SELECT 1 FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
            WHERE n.nspname = 'public' AND c.relname = target.tbl AND c.relkind = 'r'
        ) AND NOT EXISTS (
            SELECT 1 FROM pg_policy WHERE polrelid = target.tbl::regclass
        ) THEN
            EXECUTE format(
                'CREATE POLICY tenant_isolation_%I ON %I FOR ALL TO PUBLIC USING ('
                ' owner_user_id = NULLIF(current_setting(''app.current_user'', true), '''')::uuid'
                ' OR current_setting(''app.current_role'', true) = ANY (ARRAY[''super_admin''::text, ''admin''::text]))',
                target.tbl, target.tbl);
        END IF;
    END LOOP;
END $mig0091_targets$;

ALTER TABLE chunk_facet ENABLE ROW LEVEL SECURITY;
ALTER TABLE chunk_facet FORCE ROW LEVEL SECURITY;
ALTER TABLE doc_facet ENABLE ROW LEVEL SECURITY;
ALTER TABLE doc_facet FORCE ROW LEVEL SECURITY;
