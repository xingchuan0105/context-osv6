-- Restore the 0060-era vector surfaces (schema only — dropped rows are gone).
CREATE EXTENSION IF NOT EXISTS vector;

ALTER TABLE rag_text_chunks
    ADD COLUMN IF NOT EXISTS text_dense vector(1024);

CREATE TABLE IF NOT EXISTS rag_multimodal_chunks (
    id                TEXT PRIMARY KEY,
    owner_user_id     UUID NOT NULL,
    workspace_id      UUID,
    doc_id            UUID NOT NULL,
    chunk_id          UUID NOT NULL,
    asset_id          UUID NOT NULL,
    parse_run_id      UUID NOT NULL,
    doc_version       INT NOT NULL DEFAULT 0,
    page              BIGINT,
    context_text      TEXT NOT NULL DEFAULT '',
    caption           TEXT,
    image_path        TEXT,
    multimodal_dense  vector(1024) NOT NULL,
    chunk_type        TEXT NOT NULL DEFAULT 'multimodal',
    parser_backend    TEXT,
    retrieval_weight  REAL,
    source_locator    JSONB
);
CREATE INDEX IF NOT EXISTS rag_multimodal_chunks_owner_doc
    ON rag_multimodal_chunks (owner_user_id, doc_id);
CREATE INDEX IF NOT EXISTS rag_multimodal_chunks_parse_run
    ON rag_multimodal_chunks (parse_run_id);

CREATE TABLE IF NOT EXISTS rag_kg_entities (
    id                    TEXT PRIMARY KEY,
    owner_user_id         UUID NOT NULL,
    workspace_id          UUID,
    doc_id                UUID NOT NULL,
    entity_id             UUID NOT NULL,
    parse_run_id          UUID NOT NULL,
    doc_version           INT NOT NULL DEFAULT 0,
    name                  TEXT NOT NULL,
    normalized_name       TEXT NOT NULL,
    entity_type           TEXT,
    entity_dense          vector(1024) NOT NULL,
    supporting_chunk_ids  UUID[] NOT NULL DEFAULT '{}',
    metadata              JSONB
);
CREATE INDEX IF NOT EXISTS rag_kg_entities_owner_doc
    ON rag_kg_entities (owner_user_id, doc_id);
CREATE INDEX IF NOT EXISTS rag_kg_entities_parse_run
    ON rag_kg_entities (parse_run_id);
CREATE INDEX IF NOT EXISTS rag_kg_entities_norm_name
    ON rag_kg_entities (owner_user_id, lower(normalized_name));

CREATE TABLE IF NOT EXISTS rag_kg_relations (
    id                    TEXT PRIMARY KEY,
    owner_user_id         UUID NOT NULL,
    workspace_id          UUID,
    doc_id                UUID NOT NULL,
    relation_id           UUID NOT NULL,
    parse_run_id          UUID NOT NULL,
    doc_version           INT NOT NULL DEFAULT 0,
    subject               TEXT NOT NULL,
    predicate             TEXT NOT NULL,
    object                TEXT NOT NULL,
    relation_text         TEXT NOT NULL DEFAULT '',
    relation_dense        vector(1024) NOT NULL,
    supporting_chunk_ids  UUID[] NOT NULL DEFAULT '{}',
    metadata              JSONB
);
CREATE INDEX IF NOT EXISTS rag_kg_relations_owner_doc
    ON rag_kg_relations (owner_user_id, doc_id);
CREATE INDEX IF NOT EXISTS rag_kg_relations_parse_run
    ON rag_kg_relations (parse_run_id);
CREATE INDEX IF NOT EXISTS rag_kg_relations_subject
    ON rag_kg_relations (owner_user_id, subject);
CREATE INDEX IF NOT EXISTS rag_kg_relations_object
    ON rag_kg_relations (owner_user_id, object);

CREATE TABLE IF NOT EXISTS rag_graph_passages (
    id             TEXT PRIMARY KEY,
    owner_user_id  UUID NOT NULL,
    workspace_id   UUID,
    doc_id         UUID NOT NULL,
    chunk_id       UUID,
    passage_id     UUID NOT NULL,
    parse_run_id   UUID NOT NULL,
    doc_version    INT NOT NULL DEFAULT 0,
    text           TEXT NOT NULL DEFAULT '',
    passage_dense  vector(1024) NOT NULL,
    relation_ids   UUID[] NOT NULL DEFAULT '{}',
    metadata       JSONB
);
CREATE INDEX IF NOT EXISTS rag_graph_passages_owner_doc
    ON rag_graph_passages (owner_user_id, doc_id);
CREATE INDEX IF NOT EXISTS rag_graph_passages_parse_run
    ON rag_graph_passages (parse_run_id);
