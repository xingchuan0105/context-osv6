-- W7 vector retirement (ADR-0012): Jev Wiki is the sole retrieval runtime —
-- dense embeddings, KG triplets, graph passages, and multimodal vectors are
-- dead storage. Drop the four dead rag_* tables and the vestigial text_dense
-- column on the live lexical table.
--
-- rag_text_chunks survives: BM25 (search_vector) + body spans + chunk_facet /
-- doc_facet are the live data plane.
--
-- NOTE: `DROP EXTENSION vector` is deliberately NOT here — the extension is
-- owned by the postgres superuser (created pre-RLS hardening), and the
-- migrator role cannot drop it. With every vector column gone the extension
-- is inert. Operator follow-up (one-time, superuser):
--   sudo -u postgres psql -d <db> -c "DROP EXTENSION vector"

DROP TABLE IF EXISTS rag_multimodal_chunks;
DROP TABLE IF EXISTS rag_kg_entities;
DROP TABLE IF EXISTS rag_kg_relations;
DROP TABLE IF EXISTS rag_graph_passages;

ALTER TABLE rag_text_chunks DROP COLUMN IF EXISTS text_dense;
