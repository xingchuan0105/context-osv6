-- D2: document status push channel. Any UPDATE touching status or the
-- pipeline_* progress columns emits a doc_status notification carrying the
-- fields the SSE endpoint forwards — the trigger covers every write path
-- (stage reports, terminal transitions, reindex) without per-callsite code.
create or replace function notify_document_status() returns trigger as $$
begin
    perform pg_notify('doc_status', json_build_object(
        'document_id', new.id,
        'owner_user_id', new.owner_user_id,
        'status', new.status,
        'pipeline_stage', new.pipeline_stage,
        'pipeline_done', new.pipeline_done,
        'pipeline_total', new.pipeline_total
    )::text);
    return new;
end;
$$ language plpgsql;

create trigger documents_status_notify
    after update of status, pipeline_stage, pipeline_done, pipeline_total
    on documents
    for each row execute function notify_document_status();
