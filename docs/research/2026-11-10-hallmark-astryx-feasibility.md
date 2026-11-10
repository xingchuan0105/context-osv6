# Hallmark 与 Astryx 用于 Context OS 主站优化的可行性调研

**日期**：2026-11-10
**范围**：仅上游一手资料与本地仓库只读核对；未安装依赖、未运行构建、未执行 Hallmark audit、未修改产品代码。
**结论性质标记**：**事实**表示官方文档、源码或发布物直接支持；**实测**表示本次对发布物的只读测量；**推断**表示基于这些证据作出的架构判断或建议，不代表上游承诺。

**后续实测**：Astryx 0.7.11 隔离试点已完成，结论为不生产采用；相对原生 Why 宣传页增加 77,977 bytes gzip JS 与 40,179 bytes gzip CSS，普通视觉原语没有对应收益。详见[《Astryx 0.7.11 隔离试点结论》](2026-11-10-astryx-pilot-results.md)。

## 0. 结论先行

1. **[推断] Hallmark 适合先做开发期 audit，不适合直接对 Leptos 源码执行“全自动 redesign”。** 它的静态检查不读取 `.rs`，但浏览器层可以检查 Leptos SSR/WASM 页面；`--kept` 对 Rust 事件处理器和组件 wiring 的保留证明不完整，必须由 Rust diff 审查和现有测试补足。[Hallmark 静态输入范围](https://github.com/Nutlope/hallmark/blob/407fa689f4a276f2fd389208d271d0fef08f5058/skills/hallmark/scripts/sloplint.mjs)、[redesign 保留契约](https://github.com/Nutlope/hallmark/blob/407fa689f4a276f2fd389208d271d0fef08f5058/skills/hallmark/references/redesign.md)
2. **[事实] Astryx 组件不能直接用于 Leptos。** `core` 是 React 组件包，`react`、`react-dom >=19.0.0` 和 `@stylexjs/stylex ^0.19.0` 都是 peer dependencies；不存在官方文档所述的框架无关 Web Component 使用路径。[core package.json](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/packages/core/package.json)、[core README](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/packages/core/README.md)
3. **[推断] 主站不应为了视觉更新引入客户端 React 孤岛。** 首页已有 Leptos SSR 正文、CTA、canonical/hreflang、JSON-LD 和无 JavaScript 回归测试。React `createRoot` 会清空挂载点既有 HTML；Google 也建议 SSR/预渲染，因为并非所有 bot 都运行 JavaScript。核心营销内容继续由 Leptos SSR 输出，是复杂度最低且最稳妥的路径。[React createRoot](https://react.dev/reference/react-dom/client/createRoot)、[Google JavaScript SEO](https://developers.google.com/search/docs/crawling-indexing/javascript/javascript-seo-basics)
4. **[推断] 推荐边界是“Hallmark 做评审与回归，Astryx 做设计参考资料，Leptos 保持唯一生产 UI/SSR 运行时”。** 可跨框架借鉴 Astryx 的语义令牌、CSS 自定义属性、组件组合与文档模式；不应把其全局 reset、全量组件 CSS、React provider 和 JSX 模板一并搬入。[Astryx token 架构](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/docs/architecture/theme-tokens.md)、[CSS & StyleX 集成原则](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/packages/cli/assets/docs/tree/css-and-stylex.doc.mjs)

---

## 1. 调研基线与证据边界

| 项目 | 本次核对的版本 | 说明与官方来源 |
|---|---|---|
| Hallmark | `407fa689f4a276f2fd389208d271d0fef08f5058` | main 最近提交为 2026-11-05；`SKILL.md` 与 package.json 均标为 2.0.0。[commit](https://github.com/Nutlope/hallmark/commit/407fa689f4a276f2fd389208d271d0fef08f5058)、[SKILL.md](https://github.com/Nutlope/hallmark/blob/407fa689f4a276f2fd389208d271d0fef08f5058/skills/hallmark/SKILL.md)、[package.json](https://github.com/Nutlope/hallmark/blob/407fa689f4a276f2fd389208d271d0fef08f5058/package.json) |
| Astryx 源码 | `4d1c796caf362100a1664d2a64e53d35da4cc8ab` | main 于 2026-11-10 核对；此时 package.json 已写 0.7.12。[commit](https://github.com/meta/astryx/commit/4d1c796caf362100a1664d2a64e53d35da4cc8ab)、[core package.json](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/packages/core/package.json) |
| Astryx 发布物 | **npm `latest = 0.7.11`** | 查询当日，0.7.12 尚未出现在 npm stable；不能用 main 的版本号代替可安装 stable。[core registry](https://registry.npmjs.org/@astryxdesign/core)、[theme-neutral registry](https://registry.npmjs.org/@astryxdesign/theme-neutral)、[CLI registry](https://registry.npmjs.org/@astryxdesign/cli) |
| `skills` 安装器 | npm 1.7.6；源码 `c413b445` | Hallmark 的 `npx skills add` 还引入这一独立安装器及其运行时要求。[npm](https://www.npmjs.com/package/skills/v/1.7.6)、[官方 README](https://github.com/vercel-labs/skills/blob/c413b4450d300e7c2f7326c67cbdc26900101656/README.md) |

**[事实] 方法边界：** 本调研读取官方 README、SKILL.md、参考文档、安装与检查脚本、包清单、主题源码、SSR 测试、npm registry 元数据及 npm 发布文件；没有采用二手评测文章。发布文件 URL 使用 jsDelivr 对 npm tarball 内容的只读映射，测量仅针对文件本身，不将其冒充为打包后的浏览器 bundle。

**本地核对对象（非上游来源）：**

- `frontend_rust/crates/web-server/Cargo.toml`：Axum + Leptos 0.8 SSR。
- `frontend_rust/crates/web-ui/Cargo.toml`：`hydrate` / `ssr` features 与 `wasm-bindgen`。
- `frontend_rust/crates/web-ui/src/components/marketing/home_page.rs`：首页 SEO 标签、正文与 CTA 由组件输出。
- `frontend_rust/tests/browser/home-journey.spec.ts`：显式禁用 JavaScript，验证首页价值主张、CTA 与 JSON-LD。
- `frontend_rust/tests/browser/seo-bilingual.spec.ts`：直接读取 SSR 头部，验证 canonical/hreflang/description/noindex。
- `frontend_rust/style/design-tokens.css`：已有 canonical token 文件，文件头说明编辑后运行 sync，副本会被覆盖。

---

## 2. Hallmark：实际工作流、检查能力与风险

### 2.1 audit 与 redesign 的真实流程

| 阶段 | 事实 | 官方来源 |
|---|---|---|
| 触发条件 | 已有设计只有用户明确点名 Hallmark 才进入 `redesign <target>` 或 `audit <target>`；没有源码的 live URL 只能 audit，不能 redesign。 | [redesign.md](https://github.com/Nutlope/hallmark/blob/407fa689f4a276f2fd389208d271d0fef08f5058/skills/hallmark/references/redesign.md)、[SKILL.md](https://github.com/Nutlope/hallmark/blob/407fa689f4a276f2fd389208d271d0fef08f5058/skills/hallmark/SKILL.md) |
| Pre-flight | 先读锁定的 `design.md`、品牌、字体、色板、框架、真实产品与素材；framework 项目通过 dev server 的 `--url` 记录，而不是渲染空壳 `index.html`。 | [redesign.md § Before](https://github.com/Nutlope/hallmark/blob/407fa689f4a276f2fd389208d271d0fef08f5058/skills/hallmark/references/redesign.md)、[flow.md](https://github.com/Nutlope/hallmark/blob/407fa689f4a276f2fd389208d271d0fef08f5058/skills/hallmark/references/flow.md) |
| Before 基线 | `sloplint ... --render --before` 生成 findings、截图和 `.hallmark/before.json`；记录链接、表单、字段、inline handler、test hook、script、脚本查询选择器、heading 与 figure。随后先人工看截图，再给出页面目的、应保留项、生成感和破损项四行判断。 | [redesign.md § Before](https://github.com/Nutlope/hallmark/blob/407fa689f4a276f2fd389208d271d0fef08f5058/skills/hallmark/references/redesign.md)、[sloplint.mjs](https://github.com/Nutlope/hallmark/blob/407fa689f4a276f2fd389208d271d0fef08f5058/skills/hallmark/scripts/sloplint.mjs) |
| **audit 终点** | audit 在 Before 后停止：结合 judged gates，按 tier 和 `file:line` 报告，说明最轻修复深度及更深 redesign 才能解决的事项；不进入设计提问、文件计划或构建。 | [redesign.md § Before / audit stops here](https://github.com/Nutlope/hallmark/blob/407fa689f4a276f2fd389208d271d0fef08f5058/skills/hallmark/references/redesign.md) |
| redesign 深度 | `full` 改视觉系统与构图但保留内容和 wiring；`restyle` 保留布局；`polish` 只修 gate 指出的表象。深度不能混用；文件删除、路由移除或组件树替换须先有用户批准的文件级计划。 | [redesign.md § Depth / Plan](https://github.com/Nutlope/hallmark/blob/407fa689f4a276f2fd389208d271d0fef08f5058/skills/hallmark/references/redesign.md) |
| 构建与复核 | restyle/full 先生成 `tokens.css` 与 `base.css`；full 先做 hero 和独立语境评审。完成后用 `--render --kept` 对照 Before，再生成 `.hallmark/compare.html`，并跑项目自己的 typecheck/build/tests 与 finish review。 | [redesign.md § Build / After](https://github.com/Nutlope/hallmark/blob/407fa689f4a276f2fd389208d271d0fef08f5058/skills/hallmark/references/redesign.md)、[gates.md § 6](https://github.com/Nutlope/hallmark/blob/407fa689f4a276f2fd389208d271d0fef08f5058/skills/hallmark/references/gates.md) |
| 保留性失败 | 丢失链接、表单、字段、handler、test hook、script 或仍被脚本查询的选择器为 `FAIL kept`；heading、figure、image、id 为 `WARN kept`。可用 stamp 记录用户批准的删除或改写。 | [redesign.md § After](https://github.com/Nutlope/hallmark/blob/407fa689f4a276f2fd389208d271d0fef08f5058/skills/hallmark/references/redesign.md)、[sloplint.mjs kept 实现](https://github.com/Nutlope/hallmark/blob/407fa689f4a276f2fd389208d271d0fef08f5058/skills/hallmark/scripts/sloplint.mjs) |

**[事实] audit 不是严格无写入操作。** 文档所谓“changes none of the project's files”指不改产品源文件；Before 和 render 仍会写 `.hallmark/before.json`、`before.txt`、`before/`、`shots/`、`.gitignore`，redesign 后还写 `compare.html`。需要在独立 scratch 目录、worktree 或明确的审计产物目录中运行，不能把 audit 当成只读 linter。[redesign.md](https://github.com/Nutlope/hallmark/blob/407fa689f4a276f2fd389208d271d0fef08f5058/skills/hallmark/references/redesign.md)、[sloplint-render.mjs 写文件逻辑](https://github.com/Nutlope/hallmark/blob/407fa689f4a276f2fd389208d271d0fef08f5058/skills/hallmark/scripts/sloplint-render.mjs)

### 2.2 静态、浏览器与人工检查分别覆盖什么

| 层 | 官方实际能力 | 边界 |
|---|---|---|
| 静态 M | `sloplint.mjs` 零第三方依赖，读取 `.html`、`.css`、`.jsx`、`.tsx`、`.vue`、`.svelte`、`.astro`，包括 Tailwind class 字符串和 `cn/clsx/cva` 等调用；会跟随本地 CSS import/link。 | **不收集 `.rs`。** 检查器是自研 CSS/HTML/JSX 解析，不是 Rust/Leptos AST。[sloplint.mjs](https://github.com/Nutlope/hallmark/blob/407fa689f4a276f2fd389208d271d0fef08f5058/skills/hallmark/scripts/sloplint.mjs)、[flow.md § Framework projects](https://github.com/Nutlope/hallmark/blob/407fa689f4a276f2fd389208d271d0fef08f5058/skills/hallmark/references/flow.md) |
| 浏览器 M/R、R | Puppeteer 启动一个 Chrome/Chromium；常规页检查宽度 **320、375、414、768、1024、1280、1440、1920**，另检查 1440×900 和 1920×1080。输出 1280×800、1440×900、1920×1080 首屏及 1440、375 全页截图。 | 不是多浏览器矩阵；没有 Firefox/WebKit 实跑，也不能据此宣称完整 WCAG 认证。[sloplint-render.mjs](https://github.com/Nutlope/hallmark/blob/407fa689f4a276f2fd389208d271d0fef08f5058/skills/hallmark/scripts/sloplint-render.mjs) |
| 浏览器细节 | 模拟 reduced motion；收集页面脚本异常、字体/样式加载失败、横向溢出、折行、hero fold、文字/焦点对比度、遮挡、移动端内容缺失、表单/链接 DOM inventory；用像素采样复核部分背景对比度。 | 键盘检查最多执行 **16 次 Tab**，多于该数量的交互元素不能视为已穷尽；它也不是 axe/Lighthouse。[sloplint-render.mjs](https://github.com/Nutlope/hallmark/blob/407fa689f4a276f2fd389208d271d0fef08f5058/skills/hallmark/scripts/sloplint-render.mjs) |
| 人工 J、R/J | Floor、Reflex、Finish、Ledger 分级；视觉构图、重复模板、页面节奏等仍需人工判断。完整 build/redesign 还有 hero 与 finish 的 fresh-context review。 | **Floor 不全是客观故障。** 官方明确把 eyebrow、80-word screen budget、模板标点、tracked caps 等 house rules 也列入 Floor；Reflex 才可记录 waiver，Finish 不阻塞。[gates.md § 1–2、§ 6](https://github.com/Nutlope/hallmark/blob/407fa689f4a276f2fd389208d271d0fef08f5058/skills/hallmark/references/gates.md) |

**[推断] 对 Context OS 的使用解释：** 把对比度、焦点、reduced motion、横向溢出、破图、脚本异常、假成功表单等作为缺陷候选；把字体偏好、section 间距、80 词预算、 eyebrow/标点禁令作为需要品牌与任务证据裁决的设计意见。不能因为工具标为 `FAIL` 就跳过产品评审直接重写主站。[gates.md](https://github.com/Nutlope/hallmark/blob/407fa689f4a276f2fd389208d271d0fef08f5058/skills/hallmark/references/gates.md)

### 2.3 Leptos 适配缺口

- **[事实] 可用部分：** `--url http://localhost:<port>/<route>` 能检查运行中的 SSR 页面，WASM hydrate 后也在同一 Chromium 中接受浏览器检查；只提供 URL 而没有源码时，官方允许 audit。[redesign.md](https://github.com/Nutlope/hallmark/blob/407fa689f4a276f2fd389208d271d0fef08f5058/skills/hallmark/references/redesign.md)、[sloplint-render.mjs](https://github.com/Nutlope/hallmark/blob/407fa689f4a276f2fd389208d271d0fef08f5058/skills/hallmark/scripts/sloplint-render.mjs)
- **[事实] 缺口：** 静态收集器不含 `.rs`；渲染后的 DOM inventory 能看到链接、字段、表单、标题、数字与图片，却看不到 Leptos Rust closure、组件 props、resource、effect 或 Rust 测试引用。[sloplint.mjs](https://github.com/Nutlope/hallmark/blob/407fa689f4a276f2fd389208d271d0fef08f5058/skills/hallmark/scripts/sloplint.mjs)、[sloplint-render.mjs inventory](https://github.com/Nutlope/hallmark/blob/407fa689f4a276f2fd389208d271d0fef08f5058/skills/hallmark/scripts/sloplint-render.mjs)
- **[推断] 结论：** audit 可以形成有价值的 rendered-page 报告；full redesign 不能把 `--kept` 的通过当成“所有 Leptos wiring 都保留”的充分证据。必须补充 Rust 源码审查、现有 Playwright/Rust 测试和无 JavaScript SSR 检查。
- **[推断] 生成物边界：** 不应让 `theme.mjs scaffold` 直接覆盖主站 token/base 文件。本地 `frontend_rust/style/design-tokens.css` 已有 canonical/sync 所有权；Hallmark 生成物只能先在隔离方案中评审，再决定是否逐项纳入。

### 2.4 安装路径与依赖

| 路径/方式 | 事实 | 官方来源 |
|---|---|---|
| Hallmark 文档的通用位置 | Claude Code：`~/.claude/skills/hallmark`；Codex：`~/.agents/skills/hallmark`；README 表示 Cursor/OpenCode 可发现上述副本。 | [Hallmark README § Install](https://github.com/Nutlope/hallmark/blob/407fa689f4a276f2fd389208d271d0fef08f5058/README.md) |
| 当前 `skills` CLI | OpenCode：项目 `.agents/skills/`，全局 `~/.config/opencode/skills/`；Claude：项目 `.claude/skills/`，全局 `~/.claude/skills/`；Codex：项目 `.agents/skills/`，全局 `~/.agents/skills/`；Cursor 的全局位置在该 CLI 文档中是 `~/.cursor/skills/`。交互安装推荐 symlink，`--copy` 为独立副本。 | [skills agents.md](https://github.com/vercel-labs/skills/blob/c413b4450d300e7c2f7326c67cbdc26900101656/docs/agents.md)、[commands.md](https://github.com/vercel-labs/skills/blob/c413b4450d300e7c2f7326c67cbdc26900101656/docs/commands.md) |
| Hallmark 自带 clone installer | 另有 OpenCode `~/.config/opencode/skills/hallmark`；若 Claude/Codex 副本可复用则默认跳过 OpenCode 独立复制，`--copy` 才强制复制。支持 `--dry-run`、`--force`、`--remove`。 | [install.mjs](https://github.com/Nutlope/hallmark/blob/407fa689f4a276f2fd389208d271d0fef08f5058/skills/hallmark/scripts/install.mjs) |
| 静态运行 | Hallmark 自身 package.json 没有 dependencies；`sloplint.mjs` 标明 zero dependencies、Node 18+。 | [package.json](https://github.com/Nutlope/hallmark/blob/407fa689f4a276f2fd389208d271d0fef08f5058/package.json)、[sloplint.mjs](https://github.com/Nutlope/hallmark/blob/407fa689f4a276f2fd389208d271d0fef08f5058/skills/hallmark/scripts/sloplint.mjs) |
| 浏览器运行 | 另需 local/global `puppeteer-core` 或 `puppeteer`，以及 Chrome/Chromium；可用 `HALLMARK_PUPPETEER` 和 `CHROME_PATH`。缺依赖时静态层仍可跑，但会明确报告 render tier 未运行。 | [flow.md § Harnesses](https://github.com/Nutlope/hallmark/blob/407fa689f4a276f2fd389208d271d0fef08f5058/skills/hallmark/references/flow.md)、[sloplint-render.mjs](https://github.com/Nutlope/hallmark/blob/407fa689f4a276f2fd389208d271d0fef08f5058/skills/hallmark/scripts/sloplint-render.mjs) |
| `npx skills` 自身要求 | 当前 `skills@1.7.6` 要求 **Node >=22.20.0**，直接 dependencies 为 `tar`、`yaml`；因此“ Node 18+ ”只覆盖 Hallmark 脚本，不覆盖当前 npx 安装器。 | [skills README](https://github.com/vercel-labs/skills/blob/c413b4450d300e7c2f7326c67cbdc26900101656/README.md)、[npm 1.7.6](https://www.npmjs.com/package/skills/v/1.7.6) |
| 可选 hook | `install-hook.mjs` 修改项目或全局 `.claude/settings.json`，注册 Write/Edit/MultiEdit 的 PostToolUse；它只提示 Floor，不阻断。OpenCode/Codex 没有对应 hook。 | [install-hook.mjs](https://github.com/Nutlope/hallmark/blob/407fa689f4a276f2fd389208d271d0fef08f5058/skills/hallmark/scripts/install-hook.mjs)、[flow.md](https://github.com/Nutlope/hallmark/blob/407fa689f4a276f2fd389208d271d0fef08f5058/skills/hallmark/references/flow.md) |

### 2.5 安全、隐私与供应链注意事项

- **[事实] npx 路径扩大信任边界。** `npx skills add` 不只执行 Hallmark 文件，还获取并执行独立的 `skills` CLI；该 CLI 默认收集匿名使用数据，并有 security-audit 请求，`DISABLE_TELEMETRY=1` 或 `DO_NOT_TRACK=1` 可同时关闭。[skills troubleshooting](https://github.com/vercel-labs/skills/blob/c413b4450d300e7c2f7326c67cbdc26900101656/docs/troubleshooting.md)
- **[推断] 可复现安装应同时 pin CLI 与 Hallmark commit。** 官方命令支持 `owner/repo@<commit>`、`--skill`、`--agent`、`--copy`；相比不固定版本的 `npx skills add ... -g`，应优先采用显式版本、显式 agent、独立副本，并先查看计划。[skills commands.md](https://github.com/vercel-labs/skills/blob/c413b4450d300e7c2f7326c67cbdc26900101656/docs/commands.md)
- **[事实] 自带 installer 有删除语义。** 安装会递归删除并替换目标 `hallmark` 目录；`--remove` 会删除它知道的所有安装副本及 Codex legacy 副本；`--force` 允许校验失败后继续。应先 `--dry-run`，不要在未经核对的目录上直接使用这些选项。[install.mjs](https://github.com/Nutlope/hallmark/blob/407fa689f4a276f2fd389208d271d0fef08f5058/skills/hallmark/scripts/install.mjs)
- **[事实] 浏览器检查会执行目标页面。** 它导航 URL、执行页面脚本并加载页面资源，同时写截图和 DOM 内容记录；`capture.mjs` 明确提醒截图只使用 sample data，不带姓名、邮箱、token。应在可信的本地/staging 页面运行，不对含生产隐私数据的页面做外发或共享截图。[sloplint-render.mjs](https://github.com/Nutlope/hallmark/blob/407fa689f4a276f2fd389208d271d0fef08f5058/skills/hallmark/scripts/sloplint-render.mjs)、[capture.mjs](https://github.com/Nutlope/hallmark/blob/407fa689f4a276f2fd389208d271d0fef08f5058/skills/hallmark/scripts/capture.mjs)
- **[事实] Together 图像生成是独立 opt-in 网络路径。** 检测到 `TOGETHER_API_KEY` 才会进入 comp 流程；`imagegen.mjs` 将 prompt、尺寸、模型等 POST 到 `https://api.together.xyz/v1/images/generations`，默认模型为 `black-forest-labs/FLUX.1.1-pro`，并写图片及 provenance。不得把私有文案、密钥或未授权素材放入 prompt。[comp.md](https://github.com/Nutlope/hallmark/blob/407fa689f4a276f2fd389208d271d0fef08f5058/skills/hallmark/references/comp.md)、[imagegen.mjs](https://github.com/Nutlope/hallmark/blob/407fa689f4a276f2fd389208d271d0fef08f5058/skills/hallmark/scripts/imagegen.mjs)
- **[事实] 图片许可不因 MIT 统一。** Hallmark 代码为 MIT；照片库是 Wikimedia Commons URL 与元数据，不包含图片文件，单张照片仍有 CC0、public domain、CC BY 或 CC BY-SA 条款，使用须保留 credit。[Hallmark README § Licence](https://github.com/Nutlope/hallmark/blob/407fa689f4a276f2fd389208d271d0fef08f5058/README.md)、[Hallmark LICENSE](https://github.com/Nutlope/hallmark/blob/407fa689f4a276f2fd389208d271d0fef08f5058/LICENSE)

---

## 3. Astryx：运行时、CSS/主题/组件、约束与稳定性

### 3.1 运行时要求

| 项目 | 事实 | 官方来源 |
|---|---|---|
| React | `react`、`react-dom >=19.0.0`；theme-neutral 也声明 `react >=19`。 | [core package.json](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/packages/core/package.json)、[theme-neutral package.json](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/packages/themes/neutral/package.json) |
| StyleX | core peer 为 `@stylexjs/stylex ^0.19.0`，即使走预构建 CSS 的快速路径，官方安装命令仍包含它。 | [core package.json](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/packages/core/package.json)、[core README § Quick Start](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/packages/core/README.md) |
| 其他运行依赖 | core 直接 dependency 为 `intl-messageformat`；theme-neutral 直接 dependency 为 `lucide-react`，且 main 上精确 peer 到同版 core 0.7.12。 | 同上两个 package.json。 |
| CLI Node | `@astryxdesign/cli` engines 为 **Node >=22.13.0**。 | [CLI package.json](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/packages/cli/package.json) |
| 仓库开发环境 | 根 README 要求 Node 22+ active LTS 与 pnpm 11；`.nvmrc` 当前为 24.22.1，root packageManager 为 pnpm 11.10.0。 | [根 README](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/README.md)、[.nvmrc](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/.nvmrc)、[root package.json](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/package.json) |
| 无构建步骤/CDN | 官方提供面向 prototypes、embeds、无 bundler 页面的 import-map 路径；React 19 没有 UMD 构建，须映射 `react`、`react/jsx-runtime`、`react-dom`、`react-dom/client`，并对 Astryx URL 使用 `?external=react,react-dom`、固定全部版本。 | [core README § No build step](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/packages/core/README.md) |

**[推断] Node 不是预构建浏览器组件的必然生产运行时：** CDN 路径证明浏览器可直接加载 ES modules；但使用 CLI、源码编译、SSR prerender 或通常的 bundler 工程时仍需要相应 Node 工具链。对 Context OS 而言，“无 Babel/PostCSS 插件”不等于“无 React、无 Node SSR 成本”。

### 3.2 CSS、主题和组件的实际使用方式

**[事实] 预构建路径：**

```css
@import '@astryxdesign/core/reset.css';
@import '@astryxdesign/core/astryx.css';
@import '@astryxdesign/theme-neutral/theme.css';
```

三层依次是 `reset` → `astryx-base` → `astryx-theme`；组件由 `@astryxdesign/core/Button` 等独立子路径导入，主题用 `<Theme theme={neutralTheme}>`，主题 JS 从 `@astryxdesign/theme-neutral/built` 导入。无需为 Astryx 自身安装 Babel/PostCSS 插件。[core README](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/packages/core/README.md)、[styling overview](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/packages/cli/assets/docs/styling-overview.doc.mjs)、[getting started](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/packages/cli/assets/docs/getting-started.doc.mjs)

**[事实] 覆盖方式：**

- 普通 CSS、CSS Modules、Tailwind 通过 `className`；普通 DOM 样式优先读 `var(--color-*)`、`var(--spacing-*)` 等自定义属性。[styling basics](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/packages/cli/assets/docs/tree/styling-basics.doc.mjs)、[CSS & StyleX](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/packages/cli/assets/docs/tree/css-and-stylex.doc.mjs)
- `xstyle` 只接受 `stylex.create()` 产生的值，不接受普通对象或 class 字符串。为自己的 StyleX 或 swizzled 组件增加编译器时，仍保留预构建 `astryx.css`，不要重新编译 `node_modules/@astryxdesign`。[styling basics](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/packages/cli/assets/docs/tree/styling-basics.doc.mjs)、[styling overview](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/packages/cli/assets/docs/styling-overview.doc.mjs)
- Tailwind v4 须显式声明完整 layer 顺序；声明放错位置会反转覆盖关系。unlayered consumer CSS 会覆盖 Astryx layers。[core README](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/packages/core/README.md)、[reset.css](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/packages/core/src/reset.css)
- Neutral 的 Figtree 只被命名、不被打包；需单独加载字体或使用设计好的 system fallback。[theme-neutral README](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/packages/themes/neutral/README.md)
- 组件组合开放内部 building blocks；`swizzle` 会把 React/StyleX 源码弹出到项目，属于源代码所有权转移，不是跨框架导出。[根 README](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/README.md)、[styling overview](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/packages/cli/assets/docs/styling-overview.doc.mjs)

### 3.3 React 19 与 StyleX 的实质约束

1. **[事实] React 根与 hydration 有明确所有权。** React 可在既有页面建立多个 roots，但每个 root 接管其 DOM；外部框架移除 root 时应调用 `root.unmount()` 清理资源。`createRoot` 首次 render 清空既有 HTML；`hydrateRoot` 只用于由 `react-dom/server` 生成的 HTML，并要求服务端/客户端输出一致。[createRoot](https://react.dev/reference/react-dom/client/createRoot)、[hydrateRoot](https://react.dev/reference/react-dom/client/hydrateRoot)
2. **[事实] Theme provider 管理 root 与嵌套作用域。** root provider 同步 `<html>` 的 theme/mode；嵌套 provider 不改 `<html>`。独立 React root 的 fallback 只能读取 root theme，不能恢复另一棵树里的 nested provider。[theme application](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/docs/architecture/theme-application.md)
3. **[事实] SSR 必须设置颜色模式。** reset 通过 `<html data-theme="light|dark">` 设置 `color-scheme`；注释明确要求 RSC/SSR 在 root layout 设置它，以避免错误主题闪烁。[reset.css](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/packages/core/src/reset.css)
4. **[事实] 源码 StyleX 构建比预构建复杂。** source build 需分离 Astryx 与产品的 class prefix 和 CSS layers，防止原子类同名碰撞；Next webpack、Turbopack、Vite 的配置和限制不同。[build README](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/packages/build/README.md)

**[推断] 对 React 孤岛的直接推论：** 不能让 Leptos 与 React 同时拥有同一 DOM 子树，也不能用 `hydrateRoot` 直接“水合”Leptos 生成的任意 fallback。若要 React SSR，孤岛 HTML 必须先由同一个 React tree 经 `react-dom/server` 或 prerender 生成；否则只能 `createRoot` 并接受首屏替换。

### 3.4 Beta 稳定性与升级成本

- **[事实] 根 README 明示 “Currently in Beta”。** 稳定 core 为 0.x；`@astryxdesign/lab` 未发布 npm，charts/vega 只有 canary dist-tag，不能把这些当稳定组件来源。[根 README](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/README.md)
- **[事实] 0.x 的 incompatible change 进入 minor。** 生命周期规范要求迁移说明，并在可机械改写时提供 `astryx upgrade` codemod；主题包又与 core 精确对齐，官方要求所有 Astryx 包一起升级。[AST-017 FR7–FR8](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/docs/specs/AST-017/spec.md)、[getting started § Upgrade](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/packages/cli/assets/docs/getting-started.doc.mjs)
- **[事实] 精确外观不属于稳定 promise。** AST-017 FR3 明确：在 API、交互、语义和数据不变时，spacing、typography、layout styling、visual default 的变化可属 nonbreaking。公开架构文档也列出若干已知实现与验证缺口。[AST-017 FR3](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/docs/specs/AST-017/spec.md)、[public component API](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/docs/architecture/public-component-api.md)、[React runtime](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/docs/architecture/react-component-runtime.md)

**[推断] 采用门槛：** 若未来引入，应 pin 同一 stable 版本、所有 `@astryxdesign/*` 一起升级、先跑 codemod dry-run，并保留视觉回归。不能用“API 没变”推断像素不会变，也不应直接追随 main/canary。

### 3.5 包体积：安装包、官方 CSS 与浏览器 bundle 必须分开

**[实测] npm 0.7.11 元数据（2026-11-10 查询）：**

| 包 | unpacked size | 文件数 | 解释 |
|---|---:|---:|---|
| `@astryxdesign/core` | 28,883,508 bytes（约 27.55 MiB） | 4,726 | 包含 dist、src、类型、locales、docs 等，不是浏览器下载量。[registry](https://registry.npmjs.org/@astryxdesign/core/0.7.11) |
| `@astryxdesign/theme-neutral` | 210,612 bytes（约 205.7 KiB） | 34 | 同样只是安装到 node_modules 的体积。[registry](https://registry.npmjs.org/@astryxdesign/theme-neutral/0.7.11) |
| `@astryxdesign/cli` | 13,664,858 bytes（约 13.03 MiB） | 3,014 | 开发工具，不应计入生产 UI bundle。[registry](https://registry.npmjs.org/@astryxdesign/cli/0.7.11) |

**[实测] 对 npm 发布文件直接 GET、按解码文本的 UTF-8 bytes 计数：**

| 文件 | 原始 bytes | 官方发布物 URL |
|---|---:|---|
| `core/dist/astryx.css` | 269,224 | [文件](https://cdn.jsdelivr.net/npm/@astryxdesign/core@0.7.11/dist/astryx.css) |
| `core/src/reset.css` | 11,501 | [文件](https://cdn.jsdelivr.net/npm/@astryxdesign/core@0.7.11/src/reset.css) |
| `theme-neutral/dist/theme.css` | 24,877 | [文件](https://cdn.jsdelivr.net/npm/@astryxdesign/theme-neutral@0.7.11/dist/theme.css) |
| **三者合计** | **305,602（约 298.4 KiB）** | 未计 gzip/Brotli 网络压缩；未运行额外 minify。 |

- **[事实] `astryx.css` 文件头写明 “all components”，而官方路径要求它始终加载。** 独立组件 import 可控制 JS 依赖图，但不等价于按组件裁剪这份全量 CSS。[styling overview](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/packages/cli/assets/docs/styling-overview.doc.mjs)、[astryx.css](https://cdn.jsdelivr.net/npm/@astryxdesign/core@0.7.11/dist/astryx.css)
- **[事实] 仓库 CI 的 package-size 检查测量的是 npm pack tarball/unpacked/files/runtime dependencies，并以增长 >5% 且至少 1 KiB 作 advisory flag；它不是浏览器 bundle 分析。**[package-size.js](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/.github/scripts/lib/package-size.js)
- **[推断] 本调研不提供“Button + React 孤岛总 bundle”数字。** 该数字需要固定 React/StyleX/theme/icons 版本后实际 bundling、tree-shaking 和压缩才能得出；Button 本身还导入 Tooltip、Icon、i18n、touch 等依赖。可把上述 305,602 bytes 看作官方全量 CSS 路径的未压缩基线，不能把 core 的 28.9 MB unpacked size 当首屏成本，也不能把单文件入口大小当完整组件成本。[发布 Button.js](https://cdn.jsdelivr.net/npm/@astryxdesign/core@0.7.11/dist/Button/Button.js)

### 3.6 SSR 与浏览器注意事项

| 项目 | 事实与建议 | 官方来源 |
|---|---|---|
| built vs runtime theme | runtime theme 在 hydration 时由 `useInsertionEffect` 注入，component overrides 会闪；built CSS 随页面加载，官方标为 “Fully SSR safe: no flash”。生产 SSR 应用应使用 built module + CSS，且 `/built` 不能漏掉 CSS。 | [use-a-theme § Runtime vs Built](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/packages/cli/assets/docs/use-a-theme.doc.mjs) |
| 时间/日期 hydration | Persian Calendar 的 SSR 测试证明：server/browser 同时有或同时没有 Temporal 可一致；只有 browser 有 Temporal 会产生 hydration mismatch。非 Gregorian 日历若需 polyfill，两端都要加载。 | [Calendar.ssr.test.tsx](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/packages/core/src/Calendar/Calendar.ssr.test.tsx) |
| Dialog SSR | 服务端 `isOpen=true` 的 Dialog 先输出 closed markup，hydration 后再打开，避免 mismatch；这说明 overlay 的首屏语义需要逐组件理解，不能把“可 renderToString”当成所有交互已服务端实现。 | [Dialog.ssr.test.tsx](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/packages/core/src/Dialog/Dialog.ssr.test.tsx) |
| React 服务端 API | `renderToString` 生成初始非交互 HTML，但不等待数据，Suspense 只输出 fallback；需要数据或 streaming 时应选官方 prerender/streaming API。 | [renderToString](https://react.dev/reference/react-dom/server/renderToString) |
| 浏览器 Tier 1 | 2026 参考为 Chrome/Edge 125+、Safari 26+、Firefox 147+，完整支持 CSS anchor positioning。 | [browser-support.doc.mjs](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/packages/cli/assets/docs/browser-support.doc.mjs) |
| 浏览器 Tier 2 | Chrome/Edge 114+、Safari 17+、Firefox 125+ 可使用组件，但 tooltip/menu/popover 等可能不贴近 trigger；更老浏览器没有 `light-dark()` fallback，主题颜色不保证。 | 同上。 |

**[推断] 对公开主站的约束：** 若只借用普通 token/CSS，也须接受 `light-dark()` 的浏览器下限或提供自有回退；若使用 Astryx layered components，则必须另做 Tier 2 定位回退，不能只验证最新 Chrome。

---

## 4. Leptos SSR + Rust/WASM 主站能否采用 Astryx

### 4.1 直接采用：结论与原因

**[事实] 不能直接采用 React 组件。** Leptos 的 `view!`、Rust 组件与 WASM hydration 不会执行 React function components、hooks、context 或 StyleX props；Astryx 的快速路径仍以 React `createRoot`/框架 providers 为运行入口。[core package.json](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/packages/core/package.json)、[core README](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/packages/core/README.md)

**[推断] 可采用方式只剩三类：**

1. 选择性地借鉴或转换设计产物，继续由 Leptos 实现 DOM 与行为；
2. 为个别高价值组件增加 React 孤岛及第二套运行时；
3. 另建完整 React/Next 前端，并通过 SSR/路由边界组合。第三种已经不是“主站局部优化”，不应由本调研倒推为合理方案。

### 4.2 可跨框架借鉴的产物

| 产物 | 可否借鉴 | 事实与边界 | 官方来源 |
|---|---|---|---|
| 语义 token 词汇与角色 | **适合** | `--color-text-primary`、`--color-background-surface`、`--spacing-4`、`--radius-container` 等按语义命名；`--spacing-N` 为 `N × 0.25rem`，强调 root font size 可访问性。可把命名和角色映射到 Context OS 既有 token，不必复制全部值。 | [theme-tokens INV1–INV10](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/docs/architecture/theme-tokens.md)、[CSS & StyleX](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/packages/cli/assets/docs/tree/css-and-stylex.doc.mjs) |
| CSS 自定义属性与 light/dark tuple | **选择性适合** | 原生 CSS 变量可跨框架继承、嵌套和切换；需保留 `data-theme`/`color-scheme` 语义并评估 `light-dark()` 支持。公开 token 名与私有 StyleX hash 不能混为一谈。 | [theme-tokens](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/docs/architecture/theme-tokens.md)、[reset.css](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/packages/core/src/reset.css)、[public component API INV11/INV23](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/docs/architecture/public-component-api.md) |
| 编译后的 `theme.css` | **条件性，不建议直接全量引入** | 它确实含 tokens，但也含 `@scope`、heading/reset 规则与 component overrides，不是纯 token JSON。Neutral built JS 还 import icon registry；不要因为只想要 token 就把整个 React theme module 拉入。 | [发布 theme.css](https://cdn.jsdelivr.net/npm/@astryxdesign/theme-neutral@0.7.11/dist/theme.css)、[发布 neutral.js](https://cdn.jsdelivr.net/npm/@astryxdesign/theme-neutral@0.7.11/dist/neutral.js)、[neutralTheme.ts](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/packages/themes/neutral/src/neutralTheme.ts) |
| `reset.css` / `astryx.css` | **不建议** | reset 会改全局 heading、list、form、link、color-scheme；`astryx.css` 是 150+ 组件的预构建 hash class 规则。没有 React 渲染对应 class 时，全量引入主要增加 CSS 和级联风险。 | [reset.css](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/packages/core/src/reset.css)、[astryx.css](https://cdn.jsdelivr.net/npm/@astryxdesign/core@0.7.11/dist/astryx.css) |
| 组件模式 | **适合重做，不适合直接搬运 JSX** | 可借鉴开放组合、稳定命名、variants、slots、root/part 三类 style 输入、状态与行为文档；在 Leptos 中用 Rust props/children/signals 和语义 CSS 实现。私有 `data-astryx-*` 与生成 class 不应成为跨框架契约。 | [public component API](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/docs/architecture/public-component-api.md)、[styling basics](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/packages/cli/assets/docs/tree/styling-basics.doc.mjs) |
| 文档、CLI 与模板 | **适合作为参考** | CLI 同时提供组件 props、variants、示例、最佳实践、tokens 和 page templates；模板是 React source，不是可直接挂入 Leptos 的静态 HTML。可借鉴“同一事实源同时服务人和 agent”的文档组织。 | [core README](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/packages/core/README.md)、[CLI README](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/packages/cli/README.md) |
| SSR/a11y 测试思路 | **适合** | 可把 Temporal 两端一致性、Dialog SSR 初始 closed、focus/touch/reduced-motion 等场景翻译为 Leptos/Playwright 测试，而不是引入 React 运行时才获得这些约束。 | [Calendar SSR test](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/packages/core/src/Calendar/Calendar.ssr.test.tsx)、[Dialog SSR test](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/packages/core/src/Dialog/Dialog.ssr.test.tsx)、[React runtime](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/docs/architecture/react-component-runtime.md) |
| MIT 源码与文档片段 | **法律上可复制修改，需保留声明** | Astryx 为 MIT，复制或实质修改源码/文档时应保留 copyright 与 permission notice；字体、图标和其他素材仍需分别核对。 | [Astryx LICENSE](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/LICENSE)、[theme-neutral README](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/packages/themes/neutral/README.md) |

**[推断] 本地落地原则：** 维持 `frontend_rust/style/design-tokens.css` 单一事实源，只增加经过评审的语义映射或文档，不建立第二套并行的 Astryx token/provider/dark-mode 状态。官方也建议其他 styling library 映射到系统 token，而不是复制 hex/px 形成第二主题对象。[CSS & StyleX best practices](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/packages/cli/assets/docs/tree/css-and-stylex.doc.mjs)

### 4.3 若引入 React 孤岛，实际架构与 SEO 成本

| 成本 | 事实 / 推断 | 依据 |
|---|---|---|
| 双运行时与依赖 | **[推断]** 页面同时承担 Leptos WASM、React、ReactDOM、StyleX、Astryx 组件图、主题与图标；还会增加独立版本升级、CSP、错误监控与缓存策略。准确增量必须实际 bundle 后测量。 | [core package.json](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/packages/core/package.json)、[CDN 约束](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/packages/core/README.md) |
| DOM 所有权 | **[事实+推断]** React root 接管孤岛内部 DOM，Leptos 只能拥有孤岛外壳；Leptos 移除外壳时必须同步 `root.unmount()`，否则 React subscriptions 等资源无法按预期清理。 | [createRoot / unmount](https://react.dev/reference/react-dom/client/createRoot) |
| 客户端孤岛 SEO | **[事实+推断]** `createRoot` 首次 render 清空挂载点内容；若 SSR 只有空挂载点，正文和链接要等 JS。Google 经 crawl→render→index 处理 JS，但明确建议 server/pre-rendering，因为不是所有 bot 都运行 JS。核心 H1、正文、CTA、内链、JSON-LD 不应放进这种孤岛。 | [createRoot](https://react.dev/reference/react-dom/client/createRoot)、[Google JavaScript SEO](https://developers.google.com/search/docs/crawling-indexing/javascript/javascript-seo-basics) |
| SSR 孤岛成本 | **[事实+推断]** 要保持首屏 HTML，需新增 Node/Deno/edge 的 React prerender 或 SSR 步骤，把同一 React tree 的 HTML 注入 Leptos，再 `hydrateRoot`；不能用 `hydrateRoot` 直接接管 Leptos HTML。还须处理数据序列化、identifierPrefix、Suspense、错误和缓存。 | [hydrateRoot](https://react.dev/reference/react-dom/client/hydrateRoot)、[renderToString](https://react.dev/reference/react-dom/server/renderToString) |
| 样式与主题 | **[事实+推断]** Astryx built CSS 必须随首屏加载，`data-theme` 要 SSR 设置；独立 React root 不能恢复另一棵树里的 nested provider。全局 reset/layers 还会影响 Leptos 区域，需限定孤岛作用域或放弃全量 reset。 | [use-a-theme](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/packages/cli/assets/docs/use-a-theme.doc.mjs)、[theme application](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/docs/architecture/theme-application.md)、[reset.css](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/packages/core/src/reset.css) |
| 状态与路由互操作 | **[推断]** Leptos 应继续拥有 router、表单、导航、数据获取、meta/SEO 与业务状态；孤岛只接受可序列化 props，通过 DOM events 回传意图，不共享可变对象或复制业务状态。否则两端渲染与导航时序会扩大 hydration 和一致性风险。 | [hydrateRoot mismatch 约束](https://react.dev/reference/react-dom/client/hydrateRoot) |
| 浏览器与可访问性 | **[推断]** 除了 Leptos 自身测试，还要验证 React root 的 focus 管理、unmount、portal、Reduced Motion、Tier 2 layer 回退和 SSR/no-JS 行为；不能只测孤岛截图。 | [browser support](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/packages/cli/assets/docs/browser-support.doc.mjs)、[Dialog SSR](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/packages/core/src/Dialog/Dialog.ssr.test.tsx) |

**[推断] 可接受孤岛的唯一例外：** 某个 Astryx 复杂交互对真实用户任务有明确价值、Leptos 重写成本显著更高，并且位于非 SEO 核心区域，或团队愿意承担独立 React prerender/SSR 管线。按钮、卡片、排版、普通导航、营销 section 不满足这个例外。

### 4.4 若必须验证完整 Astryx：独立 Next.js 品牌站试点边界

**[推断] 与在 Leptos 内嵌 React 孤岛相比，更合理的完整验证方式是独立 Next.js 品牌站试点。** 官方 Quick Start 已给出 Next.js App Router 的预构建 CSS、`Theme`/`LinkProvider` 与服务端 root layout 组合；这样 React SSR 与 hydration 由同一个框架负责，不再制造 Leptos/React 双重 DOM 所有权。[core README § Next.js](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/packages/core/README.md)

试点应同时满足以下边界：

- **[推断] 隔离而非迁移：** 使用独立 staging 路由或独立预览站，暂不替换现有 Leptos 首页、canonical、生产域名与流量入口；验收前不把它当作正式品牌站上线。Next.js 只承担技术验证，不预设主站迁移决定。
- **[推断] 小范围静态品牌内容：** 限一个公开营销页及少量 Button、Card、Badge、Stack/Layout 等组件；不引入认证、私有数据、复杂表单、日期组件、菜单/popover 等 layered surfaces，也不使用 lab、charts/vega canary。[browser support](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/packages/cli/assets/docs/browser-support.doc.mjs)、[根 README 包状态](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/README.md)
- **[事实+推断] 只用 stable 与预构建产物：** 以调研当日 npm stable 0.7.11 为基线并固定所有 Astryx 包为同一版本；采用 `reset.css`、`astryx.css`、`theme.css` 和 `/built`，不做 StyleX source build、不 swizzle、不追随 main 0.7.12。生产 SSR 禁止依赖 runtime theme 注入，避免 component overrides 在 hydration 时才出现。[use-a-theme](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/packages/cli/assets/docs/use-a-theme.doc.mjs)、[npm registry](https://registry.npmjs.org/@astryxdesign/core)
- **[推断] SSR/主题验收前置：** root layout 首屏设置正确 `data-theme`；确认标题、正文、CTA、链接和 meta 在禁用 JavaScript 时仍存在；字体采用可接受的本地/系统 fallback；检查 `light-dark()` 与目标浏览器，不能只验最新 Chromium。[reset.css](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/packages/core/src/reset.css)、[browser support](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/packages/cli/assets/docs/browser-support.doc.mjs)
- **[推断] 设退出条件：** 记录实际压缩后的 JS/CSS、LCP/INP/CLS、视觉回归和 Beta 升级成本；若收益不足以覆盖第二技术栈的维护成本，删除试点而不把 React provider、tokens 或组件继续渗回 Leptos。像素外观在 0.x 生命周期内并非稳定 promise，不能把一次视觉验收当长期保证。[AST-017 FR3](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/docs/specs/AST-017/spec.md)

---

## 5. 两者如何互补：推荐集成边界

### 5.1 分工矩阵

| 层 | 推荐所有者 | 可引入的内容 | 明确不引入的内容 |
|---|---|---|---|
| 设计评审 | **Hallmark（开发期）** | rendered-page audit、静态 CSS 检查、八宽度截图、before/after、人工分级发现 | 不把 Hallmark 变成生产依赖；不把 house rules 当无条件品牌重写命令 |
| 设计系统参考 | **Astryx（文档/源码参考）** | 语义 token、CSS 自定义属性模式、组件组合/状态/文档规范、SSR/a11y 测试场景 | 不直接引入 React 组件、全量 reset、全量组件 CSS、第二套 theme provider |
| 生产 UI | **Leptos + 现有 token/组件体系** | 原生 Rust 组件、SSR HTML、WASM 交互、现有 CosButton/公共布局 | 不让 React 与 Leptos 共享同一 DOM 子树，不在首页放客户端 React 根 |
| 功能与 SEO 验证 | **现有 Playwright/Rust 测试 + Hallmark 补充** | 无 JS 首页测试、双语 meta、业务 wiring、截图与 Hallmark 检查并集 | 不以 Hallmark `--kept` 替代 Rust 检查，不以单一 Chromium 替代完整浏览器矩阵 |
| 可选 React 孤岛 | **仅限证明有价值的独立复杂交互** | 清晰 DOM 边界、可序列化输入、事件回传、卸载清理；必要时独立 React prerender | 不用于 H1、主 CTA、主导航、核心营销正文、JSON-LD 或普通视觉组件 |

### 5.2 推荐实施顺序（未来执行时，不是本次已执行）

1. **[推断] 先建立可复现、隔离的 Hallmark audit。** 固定 `skills` CLI 与 Hallmark commit，显式选 OpenCode/agent 和 `--copy`；在 scratch 工作区运行，仅向本地 Leptos dev server 发请求。官方支持 pin commit、agent、copy 和禁用 telemetry。[skills commands](https://github.com/vercel-labs/skills/blob/c413b4450d300e7c2f7326c67cbdc26900101656/docs/commands.md)、[skills troubleshooting](https://github.com/vercel-labs/skills/blob/c413b4450d300e7c2f7326c67cbdc26900101656/docs/troubleshooting.md)
2. **[推断] 先读报告，再决定 polish/restyle/full。** 把真实缺陷、内容诚实性、品牌规则和主观构图分开；确认要改的文件后，才考虑 redesign。audit 本身正是官方工作流的停止点。[redesign.md](https://github.com/Nutlope/hallmark/blob/407fa689f4a276f2fd389208d271d0fef08f5058/skills/hallmark/references/redesign.md)
3. **[推断] 设计系统只做映射评审。** 将 Astryx 的 surface/text/border/status、spacing、radius、typography、motion 角色与本地 canonical tokens 对照，补缺或改文档；不要直接全量 import 三份 Astryx CSS。[theme-tokens](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/docs/architecture/theme-tokens.md)
4. **[推断] 组件改进优先复用 Hallmark/Astryx 的检查与文档，而非代码。** 在 Leptos 内实现 states、focus、contrast、loading/empty/error/retry 与语义组合；保留现有事件与路由 wiring。[Hallmark flow](https://github.com/Nutlope/hallmark/blob/407fa689f4a276f2fd389208d271d0fef08f5058/skills/hallmark/references/flow.md)、[Astryx public component API](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/docs/architecture/public-component-api.md)
5. **[推断] 最后才评估 React 孤岛。** 先写清用户任务、为何 Leptos 不能更简单地实现、SEO 归属、SSR 方案、bundle 预算与退出条件；无法回答这些问题就不进入实现。[React createRoot/hydrateRoot](https://react.dev/reference/react-dom/client/hydrateRoot)

### 5.3 建议验收门

- **[推断] SSR/no-JS：** 直接 HTTP 响应仍含首页 H1、价值主张、CTA、内链、canonical/hreflang 与 JSON-LD；现有 `home-journey.spec.ts` 和 `seo-bilingual.spec.ts` 必须通过。[Google JavaScript SEO](https://developers.google.com/search/docs/crawling-indexing/javascript/javascript-seo-basics)
- **[推断] wiring：** Rust diff 审查 + 项目测试证明链接、字段、handler、route、id/test hook、数据与 analytics 保留；Hallmark `--kept` 只作为补充。[Hallmark kept 范围](https://github.com/Nutlope/hallmark/blob/407fa689f4a276f2fd389208d271d0fef08f5058/skills/hallmark/references/redesign.md)
- **[推断] 视觉与可访问性：** Hallmark 截图与客观缺陷复核、项目浏览器测试、键盘/移动/reduced-motion、必要的目标浏览器回退共同验收；不把一次 Chromium render 当完整证明。[sloplint-render.mjs](https://github.com/Nutlope/hallmark/blob/407fa689f4a276f2fd389208d271d0fef08f5058/skills/hallmark/scripts/sloplint-render.mjs)、[Astryx browser support](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/packages/cli/assets/docs/browser-support.doc.mjs)
- **[推断] 性能：** 分别记录首屏 HTML、Leptos WASM、React（若有）、组件 JS、全量/裁剪 CSS 的实际压缩传输量与 LCP/INP/CLS；不使用 npm unpacked size 代替浏览器成本。[Astryx package-size 定义](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/.github/scripts/lib/package-size.js)
- **[推断] 升级：** 固定 Hallmark commit 与 Astryx stable 全套版本；升级前 dry-run/codemod + 视觉回归，不追随未发布 main、lab 或 canary。[Astryx getting started § Upgrade](https://github.com/meta/astryx/blob/4d1c796caf362100a1664d2a64e53d35da4cc8ab/packages/cli/assets/docs/getting-started.doc.mjs)

## 6. 未核实事项

- **未核实 Context OS 的实际 Hallmark findings。** 本次按任务约束未启动 dev server、未运行 audit，也未产生主站截图或问题计数；文档不对当前页面作通过/失败断言。
- **未核实 React 孤岛或 Next.js 试点的真实浏览器 bundle 与性能。** 本次未安装、未打包，故只有 npm unpacked 与官方 CSS 原始 bytes，不提供 React 首屏总量、LCP/INP/CLS 或 SEO 收益数字。
- **未核实 Astryx 全部组件在所有 SSR/浏览器组合下的行为。** 本文只引用官方已公开的 SSR 测试与浏览器支持层级，不外推为全组件、全浏览器保证。
- **未核实 Next.js 品牌站试点的实际采用效果。** 上述内容是隔离试点边界，不是已经完成的试点结果，也不是迁移建议。

## 7. 最终建议

**[推断] 推荐采用“无新增生产框架依赖”的方案：**

- 用 **Hallmark** 找到真实页面问题并建立截图/保留性基线，但把审计产物隔离，且承认 `.rs` 静态分析缺口；
- 用 **Astryx** 校准语义 token、组件状态、组合 API、文档和 SSR/a11y 测试，不把 React 组件包当作框架无关 CSS 库；
- 继续由 **Leptos SSR + 现有 Rust/WASM 组件**输出所有核心公开内容，保留当前无 JavaScript 可读性；
- **默认不建 React 孤岛**。只有非核心复杂交互出现明确收益、并且愿意承担第二套 prerender/hydration、版本与测试体系时，才另立限时、可删除的技术验证。

这条边界同时利用了 Hallmark 的评审纪律与 Astryx 的设计系统积累，避免把一次主站优化演变为双框架迁移。
