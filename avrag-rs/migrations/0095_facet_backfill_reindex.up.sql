-- W7 stock migration (spec §10-2, 一次性 reindex): documents indexed before
-- the Jev facet plane (0091) have rag_text_chunks rows but no chunk_facet —
-- under the sole retrieval runtime they are invisible to route/facet/judge.
-- Enqueue one reindex_document task per affected completed document; the
-- worker re-runs the full §2 pipeline (convert→chunk→lexical index→facet
-- compile), which Phase-0-purges stale rows first.
--
-- Payload mirrors `build_reindex_task` (ingestion-types): tag "type" =
-- "reindex_document", reason "manual". Idempotency key shape matches
-- `{owner}:{doc}:reindex:{revision}` with a fixed marker revision so a
-- re-applied migration cannot double-enqueue.
--
-- documents / workspace_document_bindings / rag_text_chunks / chunk_facet all
-- carry FORCE RLS — elevate within this transaction so the backfill sees every
-- tenant's rows (same convention as 0083).

SELECT set_config('app.current_role', 'super_admin', true);

INSERT INTO ingestion_tasks (
    task_id, owner_user_id, workspace_id, document_id, kind, requested_by,
    idempotency_key, queue_group, payload, status, attempt_count, max_attempts,
    available_at, enqueued_at, updated_at
)
SELECT gen_random_uuid(),
       b.owner_user_id,
       b.workspace_id,
       d.id,
       'reindex_document',
       NULL,
       b.owner_user_id::text || ':' || d.id::text || ':reindex:w7_facet_backfill',
       'default',
       jsonb_build_object(
           'type', 'reindex_document',
           'reason', 'manual',
           'requested_revision', floor(random() * 2147483647)::int
       ),
       'queued', 0, 5, now(), now(), now()
FROM documents d
JOIN workspace_document_bindings b ON b.artifact_id = d.id
WHERE d.status = 'completed'
  AND EXISTS (
      SELECT 1 FROM rag_text_chunks c
      WHERE c.doc_id = d.id AND c.owner_user_id = b.owner_user_id
  )
  AND NOT EXISTS (
      SELECT 1 FROM chunk_facet cf
      JOIN rag_text_chunks c2 ON c2.chunk_id = cf.chunk_id
      WHERE c2.doc_id = d.id
  )
ON CONFLICT (idempotency_key) DO NOTHING;

-- Documents in the same state must surface as re-indexing, not stale-ready.
UPDATE documents d
SET status = 'queued', updated_at = now()
FROM workspace_document_bindings b
WHERE b.artifact_id = d.id
  AND d.status = 'completed'
  AND EXISTS (
      SELECT 1 FROM ingestion_tasks t
      WHERE t.document_id = d.id
        AND t.kind = 'reindex_document'
        AND t.status = 'queued'
        AND t.idempotency_key LIKE '%:reindex:w7_facet_backfill'
  );
