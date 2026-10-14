-- Persisted AI source grouping per workspace (Jev facet labels -> quick-chat
-- lane clustering). JSONB blob: {groups:[{label,doc_ids}],generated_at,model}.
-- Column sits on the workspace row so existing tenant RLS covers it; doc_ids
-- are filtered against live documents at read/render time, so deletes and
-- reindexes never need to touch this blob.
ALTER TABLE workspaces ADD COLUMN IF NOT EXISTS source_groups JSONB;
