use web_sdk::{
    ActivityEntry, ChatTurnState, TurnStatus, activities_for_display, progress_folded,
    progress_summary_label,
};

fn entry(title: &str, detail: Option<&str>) -> ActivityEntry {
    ActivityEntry {
        phase: "compose".to_string(),
        title: title.to_string(),
        detail: detail.map(str::to_string),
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
fn consecutive_duplicate_steps_collapse() {
    let entries = [
        entry("检索", Some("q1")),
        entry("检索", Some("q1")),
        entry("检索", Some("q2")),
        entry("撰写", None),
        entry("撰写", None),
    ];
    let shown = activities_for_display(&entries);
    assert_eq!(shown.len(), 3);
    assert_eq!(shown[0].detail.as_deref(), Some("q1"));
    assert_eq!(shown[1].detail.as_deref(), Some("q2"));
    assert_eq!(shown[2].title, "撰写");
}
