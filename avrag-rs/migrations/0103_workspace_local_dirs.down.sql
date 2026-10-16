DROP INDEX IF EXISTS document_local_sources_owner_path_key;
DROP INDEX IF EXISTS document_local_sources_dir_path_idx;
ALTER TABLE document_local_sources DROP COLUMN IF EXISTS dir_path;
DROP TABLE IF EXISTS workspace_local_dirs;
