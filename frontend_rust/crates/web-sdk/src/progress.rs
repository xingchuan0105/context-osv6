use crate::reducer::{ActivityEntry, ChatTurnState, TurnStatus};

/// 相邻且 title+detail 相同的进度条合并为一条（host 可能重发同一步）。
pub fn activities_for_display(entries: &[ActivityEntry]) -> Vec<ActivityEntry> {
    let mut out: Vec<ActivityEntry> = Vec::new();
    for entry in entries {
        if let Some(prev) = out.last() {
            if prev.title == entry.title && prev.detail == entry.detail {
                continue;
            }
        }
        out.push(entry.clone());
    }
    out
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
