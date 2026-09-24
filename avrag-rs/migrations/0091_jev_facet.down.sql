DROP POLICY IF EXISTS tenant_isolation_chunk_facet ON chunk_facet;
DROP POLICY IF EXISTS tenant_isolation_doc_facet ON doc_facet;
DROP TABLE IF EXISTS doc_facet;
DROP TABLE IF EXISTS chunk_facet;
DROP TABLE IF EXISTS facet_labels;
ALTER TABLE rag_text_chunks
    DROP CONSTRAINT IF EXISTS rag_text_chunks_chunk_id_key,
    DROP COLUMN IF EXISTS body_offset,
    DROP COLUMN IF EXISTS body_len;
-- Restore the pre-0091 contract only when the column still exists; callers on
-- the lexical write path no longer bind text_dense either way.
DO $$
BEGIN
    IF EXISTS (
        SELECT 1 FROM information_schema.columns
        WHERE table_name = 'rag_text_chunks' AND column_name = 'text_dense'
    ) THEN
        ALTER TABLE rag_text_chunks ALTER COLUMN text_dense SET NOT NULL;
    END IF;
END $$;
