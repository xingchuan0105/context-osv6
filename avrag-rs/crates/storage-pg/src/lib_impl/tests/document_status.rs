use super::support::*;

#[tokio::test]
async fn generic_status_update_rejects_deleting_and_deleted_when_database_available() {
    let Some(database_url) = env::var("DATABASE_URL").ok() else {
        return;
    };
    migration_role_context();
    let __bootstrap = BootstrapRepository::connect(&database_url).await.unwrap();
    __bootstrap.migrate().await.unwrap();
    let repo = PgAppRepository { pool: __bootstrap.pool.clone() };
    repo.bootstrap().migrate().await.unwrap();

    let owner_user_id = UserId::from(Uuid::new_v4());
    let user_id = Uuid::new_v4();
    let ctx = AuthContext::new(owner_user_id, contracts::auth_runtime::SubjectKind::User)
        .with_actor_id(ActorId::new(user_id));

    let notebook = repo
        .bootstrap().create_workspace(&ctx, "status guard test notebook", "status guard test")
        .await
        .unwrap();
    let document = repo
        .bootstrap().create_document(
            &ctx,
            Uuid::parse_str(&notebook.id).unwrap(),
            "status-guard.txt",
            42,
            "text/plain", "upload")
        .await
        .unwrap();
    let document_id = Uuid::parse_str(&document.id).unwrap();

    assert!(
        !repo
            .documents().update_document(
                &ctx,
                document_id,
                None,
                Some(DocumentStatus::Deleting)
            )
            .await
            .unwrap()
    );
    assert!(
        !repo
            .documents().set_document_status(&ctx, document_id, DocumentStatus::Deleted)
            .await
            .unwrap()
    );
    assert_eq!(
        repo.documents().get_document_status(&ctx, document_id).await.unwrap(),
        Some(DocumentStatus::Pending)
    );
    assert_eq!(
        repo.chunks().count_document_cleanup_tasks_for_document(&ctx, document_id)
            .await
            .unwrap(),
        0
    );
}

#[tokio::test]
async fn update_document_summary_overwrites_existing_summary_when_database_available() {
    let Some(database_url) = env::var("DATABASE_URL").ok() else {
        return;
    };
    let __bootstrap = BootstrapRepository::connect(&database_url).await.unwrap();
    __bootstrap.migrate().await.unwrap();
    let repo = PgAppRepository { pool: __bootstrap.pool.clone() };
    repo.bootstrap().migrate().await.unwrap();

    let owner_user_id = UserId::from(Uuid::new_v4());
    let user_id = Uuid::new_v4();
    let ctx = AuthContext::new(owner_user_id, contracts::auth_runtime::SubjectKind::User)
        .with_actor_id(ActorId::new(user_id));

    let notebook = repo
        .bootstrap().create_workspace(&ctx, "summary test notebook", "summary test")
        .await
        .unwrap();
    let document = repo
        .bootstrap().create_document(
            &ctx,
            Uuid::parse_str(&notebook.id).unwrap(),
            "summary-test.txt",
            42,
            "text/plain", "upload")
        .await
        .unwrap();
    let document_id = Uuid::parse_str(&document.id).unwrap();

    repo.bootstrap().store_document_body(&ctx, document_id, "First line. Second line. Third line.")
        .await
        .unwrap();
    let summary_output = common::SummaryOutput {
        summary_text: "LLM upgraded summary".to_string(),
        summary_metadata: common::SummaryMetadata {
            doc_id: document_id.to_string(),
            filename: "summary-test.txt".to_string(),
            docname: "summary test".to_string(),
            language: "en".to_string(),
            domain: common::Domain::Unknown,
            genre: common::Genre::Unknown,
            era: common::Era::Contemporary,
            author: None,
            publication_date: None,
        },
    };
    repo.documents().update_document_summary(&ctx, document_id, &summary_output, None, None)
        .await
        .unwrap();

    let preview = repo
        .chunks().get_parsed_preview(&ctx, document_id, 0, 10)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(preview.summary.as_deref(), Some("LLM upgraded summary"));
}


/// D1: `update_document_pipeline_stage` is lease-guarded — lands only while
/// the document is `processing` under the task's live lease; terminal status
/// transitions clear the columns; a stale lease cannot write.
#[tokio::test]
async fn pipeline_stage_report_requires_live_lease_and_clears_on_terminal() {
    let Some(database_url) = env::var("DATABASE_URL").ok() else {
        return;
    };
    migration_role_context();
    let __bootstrap = BootstrapRepository::connect(&database_url).await.unwrap();
    __bootstrap.migrate().await.unwrap();
    let repo = PgAppRepository { pool: __bootstrap.pool.clone() };
    repo.bootstrap().migrate().await.unwrap();

    let owner_uuid = Uuid::new_v4();
    let owner_user_id = UserId::from(owner_uuid);
    let ctx = AuthContext::new(owner_user_id, contracts::auth_runtime::SubjectKind::User)
        .with_actor_id(ActorId::new(owner_uuid));

    let workspace = repo
        .bootstrap()
        .create_workspace(&ctx, "pipeline stage test notebook", "pipeline stage test")
        .await
        .unwrap();
    let workspace_id = Uuid::parse_str(&workspace.id).unwrap();
    let document = repo
        .bootstrap()
        .create_document(
            &ctx,
            workspace_id,
            "pipeline-stage.txt",
            42,
            "text/plain", "upload")
        .await
        .unwrap();
    let document_id = Uuid::parse_str(&document.id).unwrap();

    // New upload: progress columns start absent.
    let listed = repo
        .list_documents(&ctx, Some(workspace_id), Some(document_id))
        .await
        .unwrap();
    assert_eq!(listed.len(), 1);
    assert!(listed[0].pipeline_stage.is_none());
    assert!(listed[0].pipeline_done.is_none());
    assert!(listed[0].pipeline_total.is_none());

    let task = ingestion::build_ingest_task(
        owner_user_id.to_string(),
        Some(workspace.id.clone()),
        document.id.clone(),
        Some(owner_uuid.to_string()),
        ingestion::IngestDocumentPayload {
            source_uri: "s3://bucket/org/notebook/doc/pipeline-stage.txt".to_string(),
            object_path: "org/notebook/doc/pipeline-stage.txt".to_string(),
            mime_type: "text/plain".to_string(),
            filename: "pipeline-stage.txt".to_string(),
            file_size: 42,
        },
    );
    assert!(
        repo.ingestion_queue()
            .enqueue_ingestion_task(&task)
            .await
            .unwrap()
    );

    let queue_group = std::env::var("AVRAG_INGESTION_QUEUE_GROUP")
        .unwrap_or_else(|_| "default".to_string());
    let mut claimed = None;
    for _ in 0..10 {
        let next = repo
            .ingestion_queue()
            .claim_next_ingestion_task("pipeline-stage-test-worker", &queue_group)
            .await
            .unwrap();
        let Some(next) = next else { break };
        if next.task_id == task.task_id {
            claimed = Some(next);
            break;
        }
        if let Some(lock) = next.lock_token.as_deref() {
            let _ = repo
                .ingestion_queue()
                .complete_ingestion_task(&next.task_id, Some(lock))
                .await;
        }
    }
    let claimed = claimed.expect("claim must return our task");
    let lock = claimed.lock_token.clone().expect("claimed task has lock");

    // Before status=processing the stage write is a no-op.
    assert!(
        !repo
            .documents()
            .update_document_pipeline_stage(
                &ctx, document_id, &task.task_id, Some(&lock),
                "parse_validate", None, None,
            )
            .await
            .unwrap()
    );

    assert!(
        repo.documents()
            .set_document_status_for_ingestion_task(
                &ctx,
                document_id,
                DocumentStatus::Processing,
                &task.task_id,
                Some(&lock),
            )
            .await
            .unwrap()
    );

    // Stage write lands under the live lease.
    assert!(
        repo.documents()
            .update_document_pipeline_stage(
                &ctx, document_id, &task.task_id, Some(&lock),
                "facet_compile", Some(7), Some(10),
            )
            .await
            .unwrap()
    );
    let listed = repo
        .list_documents(&ctx, Some(workspace_id), Some(document_id))
        .await
        .unwrap();
    assert_eq!(listed[0].pipeline_stage.as_deref(), Some("facet_compile"));
    assert_eq!(listed[0].pipeline_done, Some(7));
    assert_eq!(listed[0].pipeline_total, Some(10));

    // Wrong lock cannot move progress.
    let bogus_lock = Uuid::new_v4().to_string();
    assert!(
        !repo
            .documents()
            .update_document_pipeline_stage(
                &ctx, document_id, &task.task_id, Some(&bogus_lock),
                "index", None, None,
            )
            .await
            .unwrap()
    );

    // Terminal transition clears the columns.
    assert!(
        repo.documents()
            .set_document_status_for_ingestion_task(
                &ctx,
                document_id,
                DocumentStatus::Completed,
                &task.task_id,
                Some(&lock),
            )
            .await
            .unwrap()
    );
    let listed = repo
        .list_documents(&ctx, Some(workspace_id), Some(document_id))
        .await
        .unwrap();
    assert!(listed[0].pipeline_stage.is_none());
    assert!(listed[0].pipeline_done.is_none());
    assert!(listed[0].pipeline_total.is_none());

    // Stale lease cannot resurrect progress after terminal.
    assert!(
        !repo
            .documents()
            .update_document_pipeline_stage(
                &ctx, document_id, &task.task_id, Some(&lock),
                "facet_compile", Some(10), Some(10),
            )
            .await
            .unwrap()
    );
}
