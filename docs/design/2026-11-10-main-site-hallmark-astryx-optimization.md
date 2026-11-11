# 主站 Hallmark × Astryx 诊断与优化方案

**日期**：2026-11-10
**状态**：White AI Workspace 已确认，待按新方向实施；此前 Evidence Studio 仅作历史记录。视觉部分由[《White AI Workspace 视觉方向》](2026-11-10-white-ai-workspace-visual-direction.md)补充并覆盖早期的“保留视觉基线”约束
**范围**：`app.contextlm.top` 匿名首页（产品站）与 `contextlm.top` 首页（品牌站）
**默认优先级**：先产品站，后品牌站；若“主站”只指品牌站，可交换 Wave 1 与 Wave 2，不改变技术边界

## 0. 结论

这轮不是换皮，也不应把两个技术栈统一成 React。

1. **产品站首页是文档页式排版，首屏转化与产品证据不足。** 需要原生 Leptos 重构首屏与内容构图，保留 SSR、现有路由、结构化数据和真实公开示例。
2. **品牌站的暗色通用卡片与文字清单仍未达到视觉目标。** 保留真实事实、博客和链接，改为“杂志封面 + 产品证明 + 创作者档案”的新构图，同时修复小屏 CTA、弱对比度与控件状态。
3. **公开站进行全量视觉重设计。** 用户已明确选择 White AI Workspace：默认纯白背景、现代无衬线、清晰边框与轻阴影，以真实产品证据和明确层级替代纸张、校样与草稿式排版。
4. **Astryx 只在 Next.js + React 19 的品牌站做受控试点。** 产品站是 Leptos + Rust/WASM，不引入 React 孤岛、第二套 SSR 或 Astryx 运行时。
5. 优化目标不是“使用了两个库”，而是：**形成有辨识度的视觉系统，首屏能理解、能看到真实产品、能采取单一行动，手机与键盘可用，SEO 与既有链接不退化。**

## 1. 已执行的诊断

### 1.1 工具与证据

- Hallmark 已安装到 `/home/chuan/.agents/skills/hallmark`，`oo skills validate` 通过；只有上游缺少 `metadata.icon/title` 的提示。
- 对两个线上首页执行 Hallmark render tier：1280×800、1440×900、1920×1080，以及 1440、375 全页。
- 使用 ego lite 获取品牌站真实浏览器快照；产品站另以无会话 SSR HTML 复核，未退出或清空当前用户会话。
- 检查首页实现、样式、SEO/结构化数据、浏览器测试和现行 IA/样式规范。
- 未安装 Astryx、未修改页面、未构建、未部署。

上游版本、SSR、主题、包发布物与跨框架边界见[《Hallmark 与 Astryx 可行性调研》](../research/2026-11-10-hallmark-astryx-feasibility.md)。

原始输出（临时诊断产物，不入库）：

- `/tmp/opencode/hallmark-app-render.txt`
- `/tmp/opencode/hallmark-brand-render.txt`
- `/tmp/opencode/hallmark-app-static.txt`
- `/tmp/opencode/hallmark-brand-static.txt`
- `/tmp/opencode/.hallmark/shots/`
- `/mnt/c/Users/xingc/ego/contextlm-hallmark-20261110/`

静态报告同时扫描了共享样式，并包含 Hallmark 自有风格禁令；其 FAIL/REFLEX 总数不能直接当作产品质量分。上述诊断只采纳能由截图、计算值、源码或现行产品契约复核的项。

### 1.2 必须保留的基线

| 类别 | 现行来源 | 实施约束 |
|---|---|---|
| 获客叙事 | `docs/design/PRODUCT_IA.md` §2026-11-06 | 带引用问答、免登录只读分享、Agent 接入、所有者付费；不恢复下载、BYOK 或不可核验竞品承诺 |
| 主 CTA | 同上 | 品牌站与产品公开面统一向 `/register?next=/chat`；公开示例作为次级行动 |
| 视觉 | `docs/design/2026-11-10-white-ai-workspace-visual-direction.md` | 公开站采用 White AI Workspace；旧 Cream × Void 不再作为前置限制，登录后 App 不在首批视觉改造范围 |
| 技术 SEO | 首页 SSR 与 `json_ld.rs` | 保留 canonical、hreflang、JSON-LD、无 JS 可读性和中英文镜像 |
| 真实材料 | 两个公开示例项目 | 只截取真实公开内容；不伪造回答、引用、指标、客户或产品界面 |
| 工程边界 | `frontend_rust` / `context-os-landing` | Leptos 与 Next 各自实现，不增加第二套组件运行时 |

**冲突处理**：根目录 `DESIGN.md` 第一行已声明 STALE，不能作为设计源。公开站视觉以 White AI Workspace 为准，内容与路由仍以 `PRODUCT_IA.md` 为准；若新视觉需要调整全局 token 或 `STYLE_BASELINE.md`，先记录新规范再实施，不在组件中形成无来源的第三套样式。

## 2. 产品站首页诊断

实现：`frontend_rust/crates/web-ui/src/components/marketing/home_page.rs`
共享样式：`frontend_rust/assets/style/public.css`

### 2.1 做得好的部分

- 无 JavaScript 也能输出价值主张、CTA、canonical、hreflang 与 JSON-LD。
- 产品事实具体，公开示例和 285 篇语料是可核验材料，没有虚构客户数或评价。
- 现有路由和测试钩子清晰，中英文首页共用一份组件结构。
- 已测试宽度未见横向溢出。

### 2.2 主要问题

| 优先级 | 诊断 | 证据 | 优化方向 |
|---|---|---|---|
| P0 | 首屏没有形成营销 hero，也没有首屏产品证据 | H1 仅 24px；Hallmark 测得 hero 在 1440×900 下止于 y=192，留下 708px 空白 | 建立“价值主张 + 一句解释 + 主/次行动 + 真实回答与引用截图”的首屏 |
| P0 | 内容区缺少首屏注册主 CTA，底部三个按钮视觉同级 | 页头只有通用“进入应用”；内容区到底部才出现“进入应用 / 查看定价 / 浏览帮助中心”，且三者都是默认 `CosButton` | 首屏只保留一个注册主 CTA，公开示例为次 CTA；其余链接降级并保留 |
| P0 | 手机 H1 出现孤字，营销按钮不足 44px | 375px 下“软件”的“件”独占一行；三个 CTA 为 32px，手机规则也只有 40px | 缩短可见 H1、平衡换行；营销控件 44–52px，保留 App 内密度 |
| P1 | 页面像帮助文档，不像产品首页 | 标题、更新日期、四段正文、三张纵向卡片、七条项目列表依次堆叠 | 用真实产品图、任务构图、双轨对照表和资源分组替代文档式排列 |
| P1 | 产品最强证据埋在页面下方 | 公开示例位于第三区，首屏没有回答、引用或原文核对画面 | 把“回答 → 引用 → 原文”的真实链路放到首屏和第一内容区 |
| P1 | SEO 标题与可见 H1 都过长 | `home_page.rs:32–35` 将品牌、类别、软件名称全部塞入 H1 | SEO title 可保留完整实体；可见 H1 缩短但保留现有测试所需核心词 |
| P2 | 更新日期抢占 hero 层级 | `home_page.rs:143` 是 hero 第三文本块，Hallmark gate 58 命中 | 移到页脚或资源区，不作为首屏叙事 |

**共享样式风险**：`public.css` 同时服务法律、集成等公开页。首页重构不得通过改变 `.pub-*` 全局含义来达成，应新增首页专属 `home-*` 样式，限制影响面。

## 3. 品牌站首页诊断

实现：`/home/chuan/context-os-landing/app/home.tsx` 及 `app/sections/*`
当前工作树已有用户修改：`app/root-document.tsx`、`app/sections/Hero.tsx`、`app/sections/Product.tsx`；实施时必须保留并合并，不得覆盖。

### 3.1 做得好的部分

- 1280×800 下 H1、说明与主 CTA 均可见，主行动明确。
- 四条产品事实均链接到真实场景、集成或定价页，没有伪造产品输出。
- 品牌、产品和创作者空间的角色区分清楚，博客内容来自真实数据源。

### 3.2 主要问题

| 优先级 | 诊断 | 证据 | 优化方向 |
|---|---|---|---|
| P0 | 320px 主 CTA 文案换成两行 | Hallmark render gate 49a | 主文案缩为“免费注册”，保留含义，设置合理 nowrap 与触达尺寸 |
| P0 | `--text-subtle` 不足以承载小字 | 白色 35% 合成在 `#0a0a0a` 上约 **3.15:1**；用于日期、页脚和辅助信息 | 小字使用对比度合格的语义令牌；深色 `#7d8187` 对背景约 **5.06:1** |
| P0 | 控件和装饰语义存在基础问题 | `transition-all`、hero 使用 `vh`、多处装饰 SVG 无可访问名称或 `aria-hidden` | 限定过渡属性，使用 `svh/dvh`，补齐装饰隐藏与状态样式 |
| P1 | 首屏只有“场景文字卡”，没有产品本身 | `Hero.tsx:51–80` 是四条文本清单；没有真实回答与引用画面 | 用真实公开示例截图或现场演示入口替换通用文字卡 |
| P1 | 产品证据排在品牌立场之后 | `home.tsx` 顺序为 Hero → Vision → Product | 调整为 Hero → Product proof → Vision；保留立场内容但降低阻断 |
| P1 | 字体与链接色缺少统一的新视觉角色 | 实测 400/500/600/700 四种字重；IBM Plex Sans；链接使用 indigo `#687ff3` | 按 White AI Workspace 重建现代无衬线、正文与镉橙信号体系，不再回到旧基线，也不在组件中写裸色 |
| P1 | 10px 辅助文字和卡片截断影响阅读 | Hallmark gate 75；LatestPosts 有截断/覆盖提示 | 小字下限 12px，正文优先 16px；复核文章卡高度、截断和摘要布局 |
| P2 | 多区沿用等宽卡片和统一间距 | Hallmark gates 3、72、77、78 | 先修真实缺陷，再通过真实截图、列表和表格形成不同区段质感，不为变化而变化 |

Hallmark 的文本覆盖 gate 73 需要人工复核：截图能确认文章标题/摘要截断，但不能仅凭 linter 认定所有提示都是实际遮挡。

## 4. 目标页面结构

视觉材质、字体、网格、首屏构图、区段节奏与移动端规则按[《White AI Workspace 视觉方向》](2026-11-10-white-ai-workspace-visual-direction.md)执行。本节只规定信息与行动顺序，不再将页面理解为“同一窄列中的文字区段”。

### 4.1 产品站 `/` 与 `/en`

1. **Hero**：短 H1 + 一句说明 + 注册主 CTA + 公开示例次 CTA。
2. **真实产品证据**：公开示例中的回答、引用和原文核对画面；使用普通 `<figure>`，不画假浏览器框。
3. **三类任务**：资料问答、免登录分享、Agent 接入，各自链接到现有 canonical 页面。
4. **双轨接入对照**：云端 API 与本地 MCP 用表格或并列行说明“资料在哪、如何接入、凭证是什么”。
5. **现场示例与选型资源**：保留现有公开示例、285 篇深库、对比、场景、帮助、所有者付费和发行说明链接，按意图分组而非七条平铺。
6. **收尾行动与法务**：一个注册动作，保留现有定价、进入应用和法务链接。

可见 H1 按 White AI Workspace 视觉稿重新撰写，SEO title、description 与可见标题分别承担检索和阅读任务。浏览器测试可记录有意改变的文案契约，但不得删除 SSR、路由、JSON-LD 或链接行为断言。

### 4.2 品牌站 `/` 与 `/en`

1. Hero 保留当前定位，缩短 CTA，加入真实“回答 + 引用”材料。
2. Product 前移到 Vision 前，先证明产品，再解释品牌立场。
3. 四条产品事实保留，减少重复说明，让对应截图或真实链接承担证据。
4. Vision、Studio、LatestPosts、Social 保留，但不抢占产品转化路径。
5. 统一小字、焦点、控件状态和新视觉令牌，不复制一套 Astryx 默认皮肤。
6. 卫星入口按[《卫星项目宣传页与转化设计》](2026-11-10-satellite-promotion-pages.md)执行：项目平级、不分组、不聚合；每个入口先到有实质内容的宣传页，再进入实际站点，并测量宣传页到项目核心动作的转化。

## 5. Astryx 的采用边界

**最终状态：试点完成，不生产采用。** Astryx 能映射 White AI Workspace，但普通 Button/Card/Badge/Stack 没有对应功能收益；相对原生 Why 宣传页增加 77,977 bytes gzip JS 与 40,179 bytes gzip CSS。完整实测见[《Astryx 0.7.11 隔离试点结论》](../research/2026-11-10-astryx-pilot-results.md)。试点分支 `astryx-pilot-20261110` 仅保留实验证据，不合并、不部署、不推送。

### 5.1 可以做

- 在 `context-os-landing` 的**隔离 staging** 中验证一个静态营销页和少量 Button、Card、Badge、Stack/Layout；优先本地或私有预览，不替换生产首页、canonical 或流量入口。
- 以调研当日 npm stable **0.7.11** 固定全部 Astryx 包，使用预构建 CSS 与 `/built` theme；不做 StyleX source build、swizzle，不追随 main、canary 或 lab。
- 在 root layout 首屏设置正确的 `data-theme`，生产 SSR 不依赖 runtime theme 注入；验证无 JavaScript 时标题、正文、CTA 与链接仍存在。
- 验证其可访问性、键盘状态、SSR 和主题覆盖能力是否优于当前实现，并将其组件文档中的状态模型、语义令牌和组合方式作为产品站原生实现的参考。

### 5.2 不做

- 不在 Leptos 产品站引入 React、StyleX 或 npm 运行时，不让 React 与 Leptos 共同拥有同一 DOM 子树。
- 不新增生产预览路由或第二套 canonical，不用试点替换现有品牌首页，不做整站组件替换。
- 不直接全量引入 Astryx reset、组件 CSS 或第二套 theme provider；不让 Beta 默认样式覆盖品牌基线。
- 不把安装包 unpacked size 当浏览器成本，也不预设单组件 bundle 数字；实际压缩后的 JS/CSS 与性能必须在试点中测量。
- 不因“已安装”就接受 SSR、字重、圆角、浏览器兼容或视觉回归。Astryx 0.x 不承诺像素外观稳定。

### 5.3 试点停止条件

出现任一情况即停止，不进入生产：

- 必须扩大 client component 边界或引入另一套 SSR/DOM 所有权才能维持当前页面；
- 无法映射 White AI Workspace 的现代无衬线、8/12px 控件、白底表面层级和焦点契约；
- 首屏资源、hydration 或实际 LCP/INP/CLS 成本增加，却没有可说明的可访问性或维护性收益；
- 目标浏览器回退、built theme 或无 JavaScript 输出不合格；
- 需要同时维护 Astryx 与本地基础组件两套长期实现。

停止后仍可使用其文档与令牌思想，但生产依赖不保留。

## 6. 分波实施计划

### Wave 0 — 基线与材料门

1. 保存两个工作树现有修改；实施时在干净 worktree 或已明确归属的基线上工作。
2. 在 scratch 目录或独立 worktree 固化 before 截图、链接/测试钩子清单、First Load JS 与当前构建结果；Hallmark audit 会写 `.hallmark` 产物，不能当作严格只读操作。
3. 从公开示例选择一张能同时看见回答、引用和原文入口的截图；无合适材料就先补真实产品状态，不画 mock。
4. 按 White AI Workspace 制作产品站与品牌站的 1440 首屏和 375 全页视觉稿，完成一轮 fresh-context 评审；旧规范不再限制公开站，但新 token、字体和组件规则必须有单一来源。

**通过条件**：材料真实、基线可复现、视觉稿不再呈现草稿感，中文排版与证据链通过人工评审。

### Wave 1 — 产品站原生 Leptos 改造

拟改文件：

- `frontend_rust/crates/web-ui/src/components/marketing/home_page.rs`
- 新增 `frontend_rust/assets/style/home.css`
- `frontend_rust/assets/style/app.css`（只加入口）
- 必要时调整 `home-journey.spec.ts` / `en-journey.spec.ts`，仅用于记录有意改变的产品契约，不为通过而删断言
- 实施后按仓库规则更新中英发行说明

工作：按已确认的 White AI Workspace 视觉稿完成首屏、真实证据、双轨对照、资源分组、手机换行和营销触达尺寸。优先扩展现有组件并新增首页专属视觉对象，不改共享 `.pub-*` 含义；普通链接与业务按钮继续复用现有行为，视觉样式由新规范统一定义。

**通过条件**：首屏有主行动和真实证据；320/375 无孤字、无按钮换行和横向溢出；SSR/SEO/既有链接不退化。

### Wave 2 — 品牌站修复与 Astryx 隔离试点

品牌站原生修复拟改文件：

- `app/sections/Hero.tsx`、`Product.tsx`、`Vision.tsx`、`LatestPosts.tsx`、`Navbar.tsx`、`Studio.tsx`、`Footer.tsx`
- `app/home.tsx`（仅区段顺序）
- `app/globals.css`、`tailwind.config.ts`、相关 UI 组件
- 品牌令牌若需变更，改 `packages/cos-tokens` 单源并同步，不直接维护拷贝

先按 White AI Workspace 完成视觉重构，同时处理对比度、320px CTA、过渡属性、SVG 语义和真实材料，保留当前三个未提交文件中的文案修订。卫星区域改为平级项目入口，为每个项目配置有实质内容的宣传页、具体动作和 UTM，不采用分组聚合。随后在可回滚 worktree 的隔离 staging 中建立一个静态试点页，少量使用 Astryx 基础组件并固定依赖；试点文件不替换上述生产首页，未通过则恢复，不进入主干。

**通过条件**：无弱对比小字；主 CTA 在 320px 不换行；试点不替换生产 canonical，SSR/built theme 与视觉契约一致；无收益则移除试点依赖。

### Wave 3 — 全页复验与发布候选

1. 两个首页跑 Hallmark changed-files + render tier，人工区分真实缺陷、误报和已记录豁免。Leptos 另做 Rust diff、事件/组件 wiring 和现有测试复核；`--kept` 不能单独证明绑定完整保留。
2. 键盘、reduced motion、无 JS、375/768/1280/1440/1920 复核。
3. 对比 title、description、canonical、hreflang、JSON-LD、robots/sitemap，确保视觉改造没有改变检索契约。
4. 检查 GA4 的 CTA → 注册 → 首次有引用问答链路，只记录事实，不预设提升比例。
5. 通过正式部署脚本发布；不在本轮直接上线。

## 7. 验证门

| 层 | 必须通过 |
|---|---|
| 视觉 | 首屏主行动可见；无 320px CTA 换行、375px H1 孤字、横向溢出和文字遮挡 |
| 可访问性 | 正文对比度 ≥4.5:1，大字/图标/焦点 ≥3:1；营销触达 44–52px；键盘焦点立即可见 |
| 内容 | 所有截图、数字、引用、链接来自真实材料；无新增未经核验主张 |
| 功能 | 现有路由、CTA、语言镜像、测试 ID、公开示例与归因行为不丢失 |
| SEO | 无 JS 内容完整；canonical/hreflang/JSON-LD/title/description 有 diff 记录且无意外变化 |
| 产品站工程 | 运行相关 `web-ui` 测试、样式基线守卫及首页/英文浏览器测试；遵守 `jobs=2` |
| 品牌站工程 | TypeScript 与生产构建通过；比较 Astryx 前后 First Load JS、SSR HTML 和控制台错误 |
| Hallmark | 无未处理的真实 FAIL；REFLEX 已修复或记录理由；误报不写成产品缺陷 |

## 8. 非目标与待确认

- 不重做登录后 App，不修改 `/chat`，不调整后端 API。
- 首批不把新视觉扩散到登录后 App，不恢复桌面下载或 BYOK 叙事。
- 不为两个站点引入统一 React 运行时，不为 Astryx 新增生产路由或第二套 canonical。
- 不承诺收录、转化或性能提升数值，以上线后数据复盘。

待实施前确认：

1. “主站”是否按本文件的**产品站优先、品牌站随后**执行。
2. Astryx 试点已完成并决定不生产采用；后续只在出现普通原生组件难以承载的复杂交互需求时重新评估，不为基础视觉原语再次引入。
3. 视觉默认采用 White AI Workspace，不再使用 Evidence Studio、Terrazzo 或其他纸张方向。实施前先审两套白底静态视觉稿，不直接替换生产页面。
