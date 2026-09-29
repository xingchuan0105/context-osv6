# Rust 前端现状盘点（对照生产基准）

**日期**: 2026-09-28
**状态**: 审计快照（Audit Snapshot）
**对照基准**: [2026-09-28-prod-next-baseline-recon.md](./2026-09-28-prod-next-baseline-recon.md)
**代码源**: `frontend_rust/crates/web-ui/src/app.rs` 路由表 + `components/` 实际渲染

## 1. 路由盘点

| 面 | Rust 路由 | 生产对照 | 状态 |
|----|-----------|----------|------|
| 聊天壳 | `/chat`、`/chat/p/:wid/:sid?` | `/chat` | ✅ 结构对齐（rail 两段式：项目/聊天） |
| 工作区总览 | `/dashboard` → 重定向 `/chat` | `/dashboard` 是**活页**（工作区网格） | ⚠️ 有意分叉：IA 2026-09-27 决议 dashboard 并入 chat 壳——以 Rust 为准 |
| 分享中心 | `/dashboard/:wid/share`（单页：开关/有效期/链接/成员/概览/趋势/活动） | 生产同款单页 | ✅ 本轮已对齐；`/share/analytics`、`/share/access-logs` 重定向收回 |
| 公开分享 | `/shared/kb/:token`、`/shared/u/:uid` | 同款 | ✅ 无私有 chrome、`?panel` 泄漏已堵 |
| 邀请落地 | `/invite/:wid/:mid` | 同款 | ✅ |
| 认证 | `/login`、`/register`、`/reset-password*`、`/activate` | 同款 | ✅ 卡片式 |
| 设置 | `/settings`、`/settings/usage` | 左导航+右内容两栏 | ✅ 结构对齐；BYOK 项见融合文档 D-BYOK |
| 帮助/文档 | `/help`、`/help/faq`、`/help/api-access*`、`/help/compare`、`/help/write` | 生产 `/help` 系列 | ✅ 覆盖且更全 |
| 集成 | `/integrations`、`/integrations/{mcp,cursor,claude-desktop}` | 同款 | ✅ |
| 定价/支付 | `/pricing`、`/upgrade/paywall`、`/upgrade/success`、`/desktop/buy` | 同款 | ✅ |
| 法务 | `/legal*`、`/legal/licenses*` | 同款 | ✅ |
| 国际化 | `/en/*` 镜像 | 生产有中英文档 | ✅ |
| 公开首页 | `/` → 登录门（SSR 输出营销 hero + 结构化数据） | `/` → `/login` | ⚠️ 行为不同：Rust SSR 有营销内容 |
| 客户端 | `/desktop`、`/setup` | 生产导航有「客户端」 | ✅ |
| **管理后台** | `/admin`、`/admin/{accounts,users,usage,billing,audit-logs,broadcast,feature-flags,health,rag-health,system/*}` | 生产同款（用户不可见） | ⚠️ 路由在但**必须零产品连线**——见融合文档 D-ADMIN |
| 发行说明 | **无** | Grok 有 release notes 页 | ❌ 缺失——融合文档 D-REL |
| 反馈入口 | **无** | Grok 有反馈弹窗 | ❌ 缺失——融合文档 D-FB |
| 数据管理 | 设置内无独立分区 | Grok 有「数据管理」分区 | ❌ 缺失——融合文档 D-DATA |
| MCP 顶层入口 | 埋在 `/integrations` 子页 | 用户要求：与文档同级的独立入口 | ⚠️ 需提升——融合文档 D-MCP |

## 2. 壳层差异

| 项 | Rust 现状 | 生产基准 |
|----|-----------|----------|
| 顶栏 | `app-context-bar`：rail 切换 + 标题 + 动作区 + 通知铃 | logo+wordmark 左、分享▾/上手/铃/账户右 |
| rail | 项目/聊天两段 + 底账户菜单 + 顶搜索图标 | 新对话 pill + 最近/工作区两段 |
| 对象页（分享/设置） | 独立页 + 简化顶栏（本轮补） | 同款对象页，无 rail |

## 3. 已验证的系统级不变量（勿回退）

- **水合一致**：SSR 从 `avrag.ui.locale` cookie 取语言（i18n.rs 非 wasm 分支读 `http::request::Parts`），不再出现「SSR zh + 客户端 en 冻结」
- **宽弹窗**：`.app-dialog-wide[open]` 才有 `display:flex`，关闭态不拦截指针
- **编辑器 Escape**：AppDialog capture 阶段 keydown 兜底 tiptap 吞键
- **SidePanel 关闭**：仅 modal 态 backdrop 命中才关，dock 态不误关；`?panel=closed` 单向写入
- **分享页**：独立壳、无 rail、真实后端契约（含成员管理/有效期/分析/日志）
- **样式守卫**：font-weight ≤400、无内联 style、无裸 hex、无悬空 CSS 变量（`--cos-warning` 已补进 design-tokens）

## 4. 已知视觉欠账（相对 Grok 要素）

- 欢迎语/hero 字号与留白密度偏薄（Grok 更大字距、更松弛）
- rail 与会话区的颜色分界弱（Grok rail 有独立底色）
- 账户菜单底部缺少「帮助▸」flyout（反馈/FAQ/发行说明/社区/已分享链接）
- 无设置弹窗形态（Grok 设置是 modal 而非整页——融合决策待定）
- 升级横幅/促销条（SuperGrok banner 形态）未实现
