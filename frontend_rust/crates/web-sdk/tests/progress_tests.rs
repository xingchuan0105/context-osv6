use web_sdk::{
    ActivityEntry, ChatTurnState, TurnStatus, activities_for_display, progress_folded,
    progress_summary_label,
};

fn entry(phase: &str, title: &str, detail: Option<&str>, hits: Option<usize>) -> ActivityEntry {
    ActivityEntry {
        phase: phase.to_string(),
        title: title.to_string(),
        detail: detail.map(str::to_string),
        hits,
    }
}

fn turn(status: TurnStatus, answer_started: bool) -> ChatTurnState {
    ChatTurnState {
        status,
        answer_started,
        ..ChatTurnState::default()
    }
}

#[test]
fn live_is_not_folded_terminal_is() {
    assert!(!progress_folded(&turn(TurnStatus::Streaming, false)));
    assert!(!progress_folded(&turn(TurnStatus::Idle, false)));
    assert!(progress_folded(&turn(TurnStatus::Done, true)));
    assert!(progress_folded(&turn(TurnStatus::Cancelled, false)));
    assert!(progress_folded(&turn(
        TurnStatus::Error {
            code: "x".into(),
            message: "y".into(),
        },
        false
    )));
}

#[test]
fn answer_started_folds_progress_while_streaming() {
    // 答案开始渲染后推理/活动区折叠；post-answer 推理增量不再抢占展开区
    assert!(progress_folded(&turn(TurnStatus::Streaming, true)));
}

#[test]
fn summary_labels_match_terminal_state() {
    assert_eq!(progress_summary_label(&TurnStatus::Done), "chat.progressDone");
    assert_eq!(
        progress_summary_label(&TurnStatus::Cancelled),
        "chat.progressCancelled"
    );
    assert_eq!(
        progress_summary_label(&TurnStatus::Error {
            code: "x".into(),
            message: "y".into(),
        }),
        "chat.progressError"
    );
}

#[test]
fn non_contract_titles_are_dropped() {
    // tee 只放行 progress.* 键；落到客户端的自由文本（budget_exhausted 等
    // 内部诊断）不进用户面。
    let entries = [
        entry("budget_exhausted", "iteration budget exhausted", None, None),
        entry("accept:understand", "progress.understand", Some("问题"), None),
    ];
    let shown = activities_for_display(&entries);
    assert_eq!(shown.len(), 1);
    assert_eq!(shown[0].title, "progress.understand");
}

#[test]
fn same_phase_run_pairs_merge_into_one_row() {
    // 一次调用的 running/done 变体是同一动作的两个状态，不占两行。
    let entries = [
        entry(
            "act:retrieve_keyword",
            "progress.retrieve_keyword.running",
            Some("数字化转型"),
            None,
        ),
        entry(
            "act:retrieve_keyword",
            "progress.retrieve_keyword.done",
            Some("数字化转型"),
            Some(12),
        ),
    ];
    let shown = activities_for_display(&entries);
    assert_eq!(shown.len(), 1);
    assert_eq!(shown[0].title, "progress.retrieve_keyword.done");
    assert_eq!(shown[0].hits, Some(12));
    assert_eq!(shown[0].repeat, 1);
}

#[test]
fn repeated_calls_of_same_kind_show_repeat_count() {
    // 三次检索各发 running/done 对 → 合并为一行 ×3，取最新 detail/hits。
    let mut entries = Vec::new();
    for (q, hits) in [("q1", 3usize), ("q2", 5), ("q3", 8)] {
        entries.push(entry(
            "act:retrieve_semantic",
            "progress.retrieve_semantic.running",
            Some(q),
            None,
        ));
        entries.push(entry(
            "act:retrieve_semantic",
            "progress.retrieve_semantic.done",
            Some(q),
            Some(hits),
        ));
    }
    let shown = activities_for_display(&entries);
    assert_eq!(shown.len(), 1);
    assert_eq!(shown[0].repeat, 3);
    assert_eq!(shown[0].detail.as_deref(), Some("q3"));
    assert_eq!(shown[0].hits, Some(8));
}

#[test]
fn different_phases_stay_separate() {
    let entries = [
        entry("accept:understand", "progress.understand", Some("q"), None),
        entry("act:delegate_rag", "progress.delegate_rag", Some("目标"), None),
        entry("compose:compose_answer", "progress.compose_answer", None, None),
    ];
    let shown = activities_for_display(&entries);
    assert_eq!(shown.len(), 3);
}
