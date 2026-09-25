-- Undo the W7 facet-backfill enqueue: drop still-queued marker tasks and
-- return their documents to 'completed'. Tasks already claimed by a worker
-- are left to finish.

SELECT set_config('app.current_role', 'super_admin', true);

UPDATE documents d
SET status = 'completed', updated_at = now()
FROM ingestion_tasks t
WHERE t.document_id = d.id
  AND t.idempotency_key LIKE '%:reindex:w7_facet_backfill'
  AND t.status = 'queued'
  AND d.status = 'queued';

DELETE FROM ingestion_tasks
WHERE idempotency_key LIKE '%:reindex:w7_facet_backfill'
  AND status = 'queued';
