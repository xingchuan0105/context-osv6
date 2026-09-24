use ingestion::SourceLocator;
use ingestion::parser::{ParsePlan, ParseRoute, ParseRouteDecision, RouteReason};

use crate::ParseRunOutputs;
use crate::pipeline::helpers::{
    build_parse_backend_summary, enrich_multimodal_source_locator, validate_mirror_source_path,
};
use crate::runtime_support::{fetch_url_content, safe_relative_object_key, url_to_filename};

#[test]
fn cleanup_asset_object_key_safety_rejects_remote_and_path_traversal_values() {
    assert!(safe_relative_object_key(
        "org/notebook/doc/assets/image.png"
    ));
    assert!(!safe_relative_object_key(
        "https://bucket.s3/key?sig=secret"
    ));
    assert!(!safe_relative_object_key("s3://bucket/key"));
    assert!(!safe_relative_object_key("object://bucket/key"));
    assert!(!safe_relative_object_key("/absolute/key"));
    assert!(!safe_relative_object_key("org/../secret"));
    assert!(!safe_relative_object_key(""));
}

#[test]
fn enrich_multimodal_source_locator_includes_page_range_metadata() {
    let mut metadata = std::collections::BTreeMap::new();
    metadata.insert("page_range_start".to_string(), "5".to_string());
    metadata.insert("page_range_end".to_string(), "8".to_string());
    let locator = SourceLocator {
        page: Some(5),
        ..Default::default()
    };
    let value = enrich_multimodal_source_locator(&locator, &metadata);
    assert_eq!(value["page"], 5);
    assert_eq!(value["page_range_start"], "5");
    assert_eq!(value["page_range_end"], "8");
}

#[test]
fn build_parse_backend_summary_uses_fixed_contract_fields() {
    let route_decision = ParseRouteDecision {
        route: ParseRoute::Local,
        reason: RouteReason::OfficeDocument,
        plan: ParsePlan::Local(ingestion::parser::LocalParsePlan {
            kind: ingestion::parser::LocalParseKind::Markitdown,
        }),
    };

    let summary = build_parse_backend_summary(
        &route_decision,
        None,
        &ParseRunOutputs {
            block_count: 3,
            asset_count: 1,
            text_chunk_count: 2,
            multimodal_chunk_count: 1,
            mirrored_asset_count: 1,
            indexed_text_chunk_count: 2,
        },
    );

    assert!(summary.get("route").is_some());
    assert!(summary.get("reason").is_some());
    assert!(summary.get("plan").is_some());
    assert!(summary.get("page_backends").is_some());
    assert_eq!(summary["outputs"]["text_chunk_count"], 2);
    assert_eq!(summary["outputs"]["indexed_text_chunk_count"], 2);
}

#[test]
fn url_to_filename_extracts_last_path_segment_with_extension() {
    assert_eq!(
        url_to_filename("https://example.com/article.html"),
        "article.html"
    );
    assert_eq!(
        url_to_filename("https://example.com/path/page.htm"),
        "page.htm"
    );
}

#[test]
fn url_to_filename_falls_back_to_page_html() {
    assert_eq!(url_to_filename("https://example.com/article"), "page.html");
    assert_eq!(url_to_filename("https://example.com/"), "page.html");
}

#[test]
fn mirror_source_path_rejects_absolute_local_paths() {
    let error = validate_mirror_source_path("/etc/passwd")
        .expect_err("absolute local mirror paths must be rejected");
    assert!(error.to_string().contains("rejected"));
}

#[test]
fn mirror_source_path_rejects_temporary_paths_outside_worker_temp_dir() {
    let error = validate_mirror_source_path("temporary:///etc/passwd")
        .expect_err("temporary mirror paths outside temp dir must be rejected");
    assert!(error.to_string().contains("temp dir"));
}

#[tokio::test]
async fn fetch_url_content_blocks_metadata_ip_before_request() {
    let error = fetch_url_content("http://169.254.169.254/latest/meta-data/")
        .await
        .expect_err("metadata ip must be blocked before http request");
    assert!(error.to_string().contains("blocked"));
}
