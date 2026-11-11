# 应用端 White AI Workspace 落地计划

**日期**：2026-11-11
**范围**：`app.contextlm.top`（`frontend_rust/` Leptos）——令牌基座、认证页、聊天空态、产品站首页 `/`
**规范**：`docs/design/STYLE_BASELINE.md`（Canonical）、`docs/design/2026-11-10-white-ai-workspace-visual-direction.md`
**不做**：暗色主题色值、`avrag-rs`、卫星站（landing / whyiamright / theme / cchess）、新依赖。

## 0. 事实基座

| 事实 | 位置 |
|---|---|
| 令牌仍是 Cream × Void（背景 `60 18% 96%`、CTA 墨黑、`--radius-button: 999px`、无 `--shadow-raised`） | `packages/cos-tokens/tokens.css` |
| App 副本已漂移并领先：AA 修正（muted 40%/42%）、按钮几何 `--cos-btn-*`、`--cos-warning`、CJK 字体栈 | `frontend_rust/style/design-tokens.css` |
| 硬守卫：禁裸 hex / 内联 style / 非令牌 font-size·radius·z-index / 字重 ≥600 / 断点越界 | `crates/web-ui/tests/style_baseline_guard.rs` |
| 对比度基线已清零，新增违例即红 | `tests/fixtures/a11y-known.json` |
| 全部样式在 `assets/style/*.css`（17 文件 7200 行），组件零内联样式 | `assets/style/app.css` |
| 只有 Inter 400 自托管，`font-synthesis: none` ⇒ 500 字重当前不可渲染 | `assets/fonts/`、`base.css` |
| 认证页 8 处复用 `.auth-page-container` + 居中 400px `.auth-card` | `auth.css`、6 个页面组件 |
| 聊天空态仅一句 hero 标题 + composer，无项目/范围/模式与示例问题 | `chat_page.rs`、`chat.css` |
| `home.css`（1143 行）为完整 Evidence Studio：`--home-paper*` OKLCH、Hedvig 宋体、3px 圆角、裁切角、点阵、纸片硬投影，并经 `.public-layout:has(.home-page)` 覆盖全局令牌 | `home.css`、`home_page.rs` |

## P0 令牌与排版基座

**动作**

1. `packages/cos-tokens/tokens.css` light `:root` 改为规范值：`--background: 0 0% 100%`、`--foreground: 222 10% 12%`、`--surface-muted/soft/sunken: 220 9% 98% / 8% 96% / 8% 93%`、`--border: 220 9% 90%`、`--border-strong: 220 7% 76%`、`--border-whisper: 220 10% 95%`、`--primary: 222 10% 12%`、`--primary-foreground: 0 0% 100%`。
2. 对比度取值（硬门优先于字面值）：`--muted-foreground: 220 5% 38%`（白底 6.34:1）、`--subtle-foreground: 220 5% 46%`（4.74:1；规范写 48%，实测 4.43:1 低于 AA，按 46% 落库并注释）；`--badge-foreground` 跟 muted。
3. CTA：`--cta-background: var(--accent-strong)`（#d04200，白字 4.71:1）、`--cta-background-hover: 19 100% 37%`、`--cta-background-active: 19 100% 33%`。规范表写 `= --accent`，但 #f54e00 白字仅 3.52:1，会击穿 axe 硬门；品牌橙仍由 `--accent` 承担 logo/焦点/引用关系。
4. 派生：`--secondary`/`--muted` → `220 8% 96%`、`--sidebar` → `220 9% 98%`、`--app-citation-bg: 19 100% 48% / 0.1`、`--app-history-hover: 220 8% 96%`、`--app-history-active: 220 8% 93%`、`--accent-soft: 19 100% 48% / 0.1`、`--body: 220 5% 38%`、`--dashboard-primary-hover: 222 10% 18%`。
5. 几何：`--radius-control: 0.5rem`、`--radius-button: 0.5rem`、`--radius-card: 0.75rem`（`--radius-badge`/`--radius-pill` 保留 999px）；新增 `--shadow-raised`（规范 §6 双层轻投影）。
6. 回填 App 副本领先项到 canonical：`--cos-btn-h/-h-sm/-h-lg`、`--cos-btn-px/-font-size/-icon-size/-gap`、`--cos-icon-btn-size(-sm)`、`--cos-warning`、CJK 字体栈、暗色 AA 修正与暗色 `--cos-surface*` 别名。删除未使用的 `--radius-composer` 与补丁 `--font-size-display-hero`（chat 改用 `--font-size-display-sm`）。
7. 同步：`cp packages/cos-tokens/tokens.css frontend_rust/style/design-tokens.css`，**不运行** `sync.sh`（它会改写本机其它仓库）。`cmp` 验证一致。
8. `base.css`：`h1–h6 / strong / b / th` 字重改 `--font-weight-medium`；`components.css` 的 `.cos-btn` 圆角改 `--cos-radius-control`、primary hover 改 `background: var(--cos-cta-hover)`（不再用 opacity 削弱对比度）、移动端 `.cos-btn`/`.cos-icon-btn` 热区 40px → 44px；`navigation.css` 菜单徽标、`chat.css` 会话行等非 pill 对象改 8px。
9. 新增 Inter 500 子集（7 个 woff2 + `fonts.css` 声明），使 500 字重真实可渲染；`assets/fonts/README.md` 记录来源与 OFL。
10. 链接色：新增 `--cos-accent-text: hsl(var(--accent-text))`；17 处 `var(--cos-primary)` 中，文本链接改 `--cos-accent-text`，边框/填充改 `--cos-accent`。
11. 守卫新增：light 背景必须 `0 0% 100%`、`--cta-background` 必须 `var(--accent-strong)`、`--radius-button` 必须 `0.5rem`、`--radius-card` 必须 `0.75rem`、`--shadow-raised` 必须存在、暗色块关键值快照（background `0 0% 4%`、foreground `0 0% 100%`、accent `0 0% 100%`）不得漂移。
12. `packages/cos-tokens/README.md`、`sync.sh` 头注释改 White AI Workspace。

**门**：`mbx cargo test -p web-ui --test style_baseline_guard` 全绿；`cmp` 令牌一致；`git diff` 不含暗色值改动。失败即停，仅回滚本波文件。

## P1 认证页

1. 新增 `components/auth/auth_shell.rs`：`AuthShell(aria_label, children)`，桌面两列（左叙事「一个项目，装下你的全部知识工作」+ 一句能力说明，右表单），移动仅品牌头 + 表单。
2. 替换 8 处外层：login / register / reset×3 / invite / paywall / success，保留标题、表单、错误态、`data-testid`、`next` 参数与路由。
3. `auth.css`：白底、12px 表单面、8px 输入、橙色主按钮；处理 `settings.css` 的 `.auth-page-container` min-height 覆盖。
4. `i18n/messages.json` 增补中英叙事键。
5. Playwright：`page-family-layout.spec.ts` 断言 1280 叙事可见、390 隐藏且无横向溢出；`auth-settings-journey.spec.ts` 回归。

**门**：守卫测试 + `mbx cargo check -p web-ui` + 两条 spec 绿。

## P2 聊天空态

1. `chat_page.rs` 统一 `show_hero` 判定；空态顶部呈现当前项目、资料范围/数量、模式（由 capabilities 与 `mode_line` 派生）。
2. 启动区：输入框、资料入口、创建/选择项目（复用侧栏回调与 `SearchPalette`，不复制请求）、3 条真实示例问题（点击仅填充 composer，不自动发送）。
3. `chat.css`：去掉 hero 22vh 空白，改左对齐启动区；示例问题移动端单列；项目菜单/附件/模式/发送热区 ≥44px。
4. 中英文案与 testid；`composer-layout.spec.ts`、`grok-layout.spec.ts` 增断言（示例填充、顶栏内容、390px 热区、无溢出）。

**门**：守卫 + `cargo check` + 两条 spec 绿。

## P3 产品站首页去纸化

1. `home_page.rs` 保留真实文案/截图/链接/SEO/JSON-LD/无 JS 内容；删除裁切角与 Evidence Studio 注释；首屏维持左叙事 + 右真实证据（证据占首屏 40–50%）。
2. `home.css` 删除 `--home-paper*`、`--home-crop*`、点阵、`--home-sheet-shadow`、Hedvig/宋体栈、3px 圆角与 `.public-layout:has(.home-page)` 全组覆盖；颜色/字体/圆角/阴影全部接全局令牌。
3. 守卫新增首页材质禁言（paper / crop / dot / sheet-shadow / Hedvig / SimSun / Songti / radial-gradient / home 全局覆盖），`home-journey.spec.ts` 同步。
4. 回归 `/`、`/en`、`/help` 的 public header 与页脚。

**门**：守卫 + `home-journey.spec.ts` + `/help` 无样式倒退。

## P4 总验收

1. `mbx cargo leptos build`（长任务，先确认耗时）。
2. Playwright：home / auth / composer / grok / page-family / a11y / visual-baseline / visual 八组，覆盖 320/375/390/1280、显式 light 与系统 dark。
3. 人工审阅三张基线截图（home / login / chat）后 `--update-snapshots`，禁止用更新快照掩盖回归。
4. `release_notes_page.rs` 追加 2026-11-11 中英条目；`code-review-graph update`；diff 复核不含暗色、`avrag-rs`、新依赖与禁用材质。

## 风险

- 令牌副本漂移：直接 `sync.sh` 会丢按钮几何并改写本机其它仓库 → 本计划只用 `cp`。
- 对比度硬门：CTA 与 subtle 的字面值低于 AA，已按 P0.2/P0.3 落值，需在令牌注释中写明理由。
- 系统 dark 用户不得收到新 light 值：只改 light `:root`，两处 dark 块保持原值并以守卫快照锁死。
- 删除 `home.css` 覆盖后 `/help`、public header 会回落到全局令牌，须在 P3 单独回归。
- 500 字重依赖新增字体文件；若字体加载失败，标题回落到 400 — 可接受但需在 README 记录。
- 截图基线会因配色整体变化而全部更新，必须人工审阅而非盲更。

## 执行记录（2026-11-11）

| 波次 | 提交 | 验证 |
|---|---|---|
| P0 令牌与排版基座 | `cd4af427` | `style_baseline_guard` 6/6；canonical 与 App 副本字节一致；暗色两处块与改造前 App 副本逐字节相同 |
| P1 认证页 | `e95909fc` | `i18n_catalog_tests` 4/4；`auth-settings-journey`、`page-family-layout`（390/768/1280/1440 × light/dark）全绿 |
| P2 聊天空态 | `166bb730` | `composer-layout` 2/2；`a11y`（首页/登录/聊天）零严重违例 |
| P3 首页去纸化 | `ddfd41e2` | 新增首页材质禁言守卫；`home-journey` 全绿 |
| P4 验收 | `bb128785` | 本地 Playwright 全量 46 项通过（含三张视觉基线重录与人工审阅）；`code-review-graph update` 完成 |

**已核对的偏差**

- `--cta-background` 取 `--accent-strong`（#d04200，白字 4.71:1），非规范字面的 `--accent`：裸 #f54e00 白字仅 3.52:1，会击穿 axe 硬门。
- `--subtle-foreground` 取 `220 5% 46%`（4.74:1），规范字面 48% 实测 4.43:1。
- 认证叙事栏不含品牌链接（原 `aria-hidden` 内含可聚焦链接被 axe 判定 `aria-hidden-focus`），品牌入口留在表单卡顶部，手机可见。
- 首页手机端以同一份真实回答/原文的文字摘录替代缩放截图；三条示例问题只回填输入框。

## 卫星站与品牌站（2026-11-11 续做）

| 站点 | 提交 | 关键动作 | 验证 |
|---|---|---|---|
| `contextlm.top` 品牌站（Next） | `a61eb51` | 删除强制暗色与 Monochrome Ink/靛蓝调色板，语义色改接 cos-tokens；Inter + 500 字重；中文主标题按语义两行、320 无词内断行；AI ± 卡改为正常标题正文；导航在 md 以下收起，320 不换行 | `npm run build`；320/375/768/1280 无横向溢出；axe critical/serious 0 |
| Why I Am Right（Next） | `7428897` | 去噪声层与暗色，黑输入框换白底描边并保留焦点环；引用角标、打赏卡、结果页去暗色处理；页脚改浅灰带；圆角统一 12px | `next build`；1280/375 axe 0；无溢出 |
| canju 残局（Vite） | `c3a5a6f` | 页面底色纯白、控件面板白卡冷边框，棋盘/棋子保留木色纸色领域材料；Inter + 500；选中态改 accent-text 补足对比度；FEN 文本域补关联 label | `vite build`；1280/390 axe 0；无溢出 |
| blog 主题（Ghost） | 未提交（文件由 `/home/chuan` 仓库跟踪，且该仓另有未提交改动） | brand.css：Inter、去斜体与 6/700 字重、code 圆角走令牌、分页当前项改 cta 令牌；`assets/css/tokens.css` 同步 canonical | 本地 mock 页面渲染为纯白、Inter、橙选中态；无裸 hex 与 ≥600 字重 |
