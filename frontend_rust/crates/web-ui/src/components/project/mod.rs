pub mod project_panel;

pub use project_panel::{ProjectPanel, ProjectStore};

/// 项目显示名：name 优先、title 兜底，全空显示占位文案。
/// rail 分区、搜索面板、顶栏共用同一规则。
pub(crate) fn project_display_name(i18n: &crate::i18n::I18n, ws: &contracts::workspaces::Workspace) -> String {
    let name = if ws.name.trim().is_empty() { ws.title.trim() } else { ws.name.trim() };
    if name.is_empty() {
        i18n.t("nav.untitledProject")
    } else {
        name.to_string()
    }
}
