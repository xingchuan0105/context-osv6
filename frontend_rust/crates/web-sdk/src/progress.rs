use crate::reducer::{ActivityEntry, ChatTurnState, TurnStatus};

/// 单条用户面进度行。`phase`（内部 stage id）只作合并键不外显；
/// `repeat` 记录同相动作连续执行的次数（检索 ×3 这类概述）。
#[derive(Debug, Clone, PartialEq)]
pub struct DisplayActivity {
    pub title: String,
    pub detail: Option<String>,
    pub hits: Option<usize>,
    pub repeat: u16,
}

/// 活动事件 → 展示行：
/// - 只放行 `progress.*` 契约键（tee 也按此过滤）；自由文本属诊断噪声。
/// - 连续同 phase 合并为一行，取最新 title/detail/hits；
///   一次调用的 running/done 变体对只算一次 repeat。
pub fn activities_for_display(entries: &[ActivityEntry]) -> Vec<DisplayActivity> {
    let mut out: Vec<DisplayActivity> = Vec::new();
    let mut last_phase = String::new();
    let mut starts_in_group = 0u16;
    for entry in entries {
        if !entry.title.starts_with("progress.") {
            continue;
        }
        if entry.phase == last_phase {
            if is_start_title(&entry.title) {
                starts_in_group += 1;
            }
            let row = out.last_mut().expect("group row");
            row.title = entry.title.clone();
            if entry.detail.is_some() {
                row.detail = entry.detail.clone();
            }
            if entry.hits.is_some() {
                row.hits = entry.hits;
            }
            row.repeat = starts_in_group.max(1);
            continue;
        }
        last_phase = entry.phase.clone();
        starts_in_group = if is_start_title(&entry.title) { 1 } else { 0 };
        out.push(DisplayActivity {
            title: entry.title.clone(),
            detail: entry.detail.clone(),
            hits: entry.hits,
            repeat: starts_in_group.max(1),
        });
    }
    out
}

/// running 态或无终态变体的键视为一次动作起点；done/empty 是同动作的终态。
fn is_start_title(title: &str) -> bool {
    !(title.ends_with(".done") || title.ends_with(".empty"))
}

/// 终态默认折叠进度/推理区；答案开始渲染后也折叠——post-answer 的推理增量
/// 不再抢占主气泡上方的展开区。`answer_text` 兜底覆盖「只发 Token 不发
/// AnswerStart」的流式序列。
pub fn progress_folded(turn: &ChatTurnState) -> bool {
    turn.status.is_terminal() || turn.answer_started || !turn.answer_text.is_empty()
}

pub fn progress_summary_label(status: &TurnStatus) -> &'static str {
    match status {
        TurnStatus::Done => "chat.progressDone",
        TurnStatus::Cancelled => "chat.progressCancelled",
        TurnStatus::Error { .. } => "chat.progressError",
        TurnStatus::Streaming => "chat.progressStreaming",
        TurnStatus::Idle => "",
    }
}
