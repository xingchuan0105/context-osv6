# ADR 0013: Web 前端下线桌面客户端公开面

## Status

**Accepted** — 2026-09-29 业主拍板（评审 U4：「下线并清理相关文案」）。

关联：ADR-0011 已于 2026-09-24 取消桌面产品线（GPUI 线终止，前端未交付）。本 ADR 只裁决 **Web 公开面**的下线，不重开桌面产品决策。

## Context

桌面产品线取消后，Web 前端仍保留一套指向它的公开面：

- 路由：`/desktop`（「安装包暂未发布」死路页）、`/en/desktop`、`/desktop/buy`、`/activate`、`/setup`
- 入口：营销页头「客户端」、页脚、帮助中心卡、产品地图
- 文案：FAQ「可本地部署」、MCP 页本机 `127.0.0.1:18080`、BYOK/自带 Key 叙事、定价页「客户端免费」
- SEO：`sitemap` 条目、`llms.txt` 两条

这造成「界面承诺了一个不存在的产品」——未付费即可见的死路与无法兑现的声明。

注意区分：`/integrations/claude-desktop` 指 Anthropic 的 Claude Desktop 应用集成页，与我们的桌面客户端无关，**保留**。

## Decision

1. **路由处理**
   - `/desktop`、`/en/desktop`：301 → `/`、`/en`（已被搜索引擎收录，属外部契约）。
   - `/desktop/buy`、`/activate`、`/setup`：直接删除，返回 404（无收录价值，不留重定向）。
   - 移除组件 `desktop_page.rs`、`desktop_buy_page.rs` 及其样式与 i18n 键；`routes.rs` 中 `DESKTOP` 常量与 route family 一并删除。

2. **入口与文案**
   - 营销页头/页脚/帮助中心/产品地图中的「客户端」入口全部删除。
   - FAQ、对比页、MCP 页、定价页中「本地部署」「本机 `127.0.0.1`」「自带 Key」「客户端免费」叙事删除或改写为云端事实。
   - `llms.txt` 与 sitemap 同步移除。

3. **不做的事**
   - 后端桌面激活/授权接口保留待另立任务清理（前端不再可达）。
   - `desktop/`、`desktop_gpui/` 子树不动（已取消产品的存档）。
   - `/integrations/claude-desktop` 保留。

## Consequences

- 公开面不再承诺不存在的客户端；FAQ/MCP 页只陈述云端 MCP 接入事实。
- `/desktop` 301 属临时契约：**移除条件**为搜索引擎收录清零（Search Console 验证后删除重定向）。
- 未来若恢复桌面产品，需新建介绍页，不可复用被删除的组件（它们内嵌了已失效的 BYOK/本机叙事）。
