# 废弃代码与资产清理计划（2026-10-23）

**状态：** 待评审（未执行任何删除）
**范围：** 本地仓库 `/home/chuan/context-osv6` + VPS `VPS_MAIN_HOST`
**目标：** 保留干净有用的代码，删除版本迭代中已废弃的实现、历史树、失效配置与漂移资产。

## 1. 诊断结论（全部为实测证据）

### 1.1 仓库体量基线

| 指标 | 数值 |
|---|---|
| git 跟踪文件 | 3515 |
| git 跟踪体积 | 48.2 MB |
| 代码 crate（avrag-rs workspace） | 37 个成员 + 3 bin |

### 1.2 确定可删：历史资产（零代码引用）

逐项用「非文档引用扫描」验证（`scripts/`、`*.rs`、`*.toml`、`*.sh`、`*.yml` 中出现的 `目录/` 引用），下列目录在被引用侧**只有文档或 URL 巧合**，没有任何代码依赖：

| 目录 | 文件数 | 体积 | 内容 | 证据 |
|---|---|---|---|---|
| `desktop/` | 80 | **27.9 MB** | Tauri 桌面端源码 + mingw 运行时 | AGENTS：桌面产品线已取消；`libstdc++-6.dll` 单文件 25.7 MB |
| `desktop_gpui/` | 41 | 0.6 MB | GPUI 桌面实现 | 同上 |
| `archive/` | 478 | 5.2 MB | figma/notebooklm/perplexity 风格实验 + 前端冻结快照 | 0 代码引用 |
| `docs-recovered-from-grok/` | 75 | 1.2 MB | 历史文档恢复 | 0 代码引用 |
| `osv7/` | 58 | 0.4 MB | 独立 Go 项目 | 0 代码引用 |
| `research/` | 5 | 92 KB | 市场调研简报 | 0 代码引用 |
| `design-md/` | 4 | 56 KB | cursor / x.ai 设计参考 | 0 代码引用 |
| `avrag-rs/prompts/deprecated/` | 24 | 0.1 MB | orchestrator 多 agent 时代提示词 | 代码已于 `7f2d182d` 物理删除 |

### 1.3 确定可删：根目录遗留

`tmp-login.json`、`tmp-login.out`、`server.json`、`opencode.json`、`PRD_RUST.md.autofix.tmp`、`PRD_RUST.md.bak.garbled`、`.brooks-lint-history.json`、`.kilo/`、`avrag-rs/.run/.env.runtime`。

### 1.4 确定可删：代码级废弃物

| 项目 | 证据 |
|---|---|
| `avrag-rs/crates/storage-local`（273 行） | cargo metadata 反查：**零依赖者**（workspace 内） |
| `avrag-rs/crates/web-ui` + `web-sdk`（本地未跟踪） | 被 `avrag-rs/.gitignore` 显式忽略、不在 workspace members、leptos **0.7**（frontend_rust 已是 0.8）——纯本地残留 |
| 45 处 `#[allow(dead_code)]` | 死代码被静默压制的集中点，需逐条判定 |
| 2 处 `#[deprecated]` | 未清理的废弃 API |
| 13 个环境变量键 | 全仓（含脚本/文档/前端）**零引用**：`CHAT_LLM_ENABLE_CACHE`、`CHAT_LLM_TEMPERATURE`、`MEMORY_LLM_API_STYLE`、`POSTGRES_URL`、`RERANK_MAX_DOC_CHARS`、`RERANK_TIMEOUT_MS`、`RETRIEVE_LLM_API_STYLE`、`RETRIEVE_LLM_ENABLE_CACHE`、`SEARCH_LLM_ENABLE_CACHE`、`SEARCH_LLM_ENABLE_THINKING`、`SEARCH_LLM_TEMPERATURE`、`XIAOMI_API_KEY`、`XIAOMI_BASE_URL` |
| 已退役 flag 文案 | `AGENT_ORCHESTRATOR_V1/V2`、`ANSWER_LLM`/`SUMMARY_LLM` 仍散落在 .env 与文档里 |

### 1.5 需决策：休眠机制（不是无脑删）

| 项目 | 现状 | 体量 | 三种选择 |
|---|---|---|---|
| 合成结构化契约 | `modes/*.yaml` 四个模式全 `contract: prose_only`；`internal_answer_v1` / `internal_search_answer_v1` / `internal_answer_unified_v1` + 解析/提升/修复轮从未启用 | 待测（`answer_contract/` 约 63 KB 源码 + 3 份契约提示词） | A 启用 unified（解决引用可靠性）/ B 整体删除 / C 保留并标注 |
| `AnswerContractKind::InternalHybridAnswerV1` | 已标 deprecated 的别名变体 | 小 | 删除（与 A/B 联动） |
| `avrag-rs/bins/client`（context-os-mcp + CLI，3402 行） | 唯一消费者是 `scripts/stage-desktop-sidecars.sh`（桌面打包） | 0.14 MB | 随 desktop 同进退 |
| `packages/`（context-os-skill、cos-tokens） | npm 包，发布状态待确认 | 待测 | 保留/删除 |
| `deploy/`（22 文件） | 与 `/opt/avrag-rs/docker` 存在两份部署资产 | 小 | 收敛到单一权威源 |

### 1.6 VPS 漂移现状

| 项目 | 现状 | 可回收 |
|---|---|---|
| 已退出容器 | `avrag-milvus`、`avrag-etcd`、`avrag-milvus-minio`（9 天前 Exited）——检索已迁 Postgres/pgvector，Milvus 栈退役 | 容器 3 个 |
| 冗余镜像 | milvus `2.4 GB`、minio `252 MB`、etcd `182 MB`、pgvector `443 MB`（未使用）、4 个 dangling（87–734 MB） | **约 4–5 GB** |
| systemd | `avrag-frontend` 处于 disabled/inactive（历史遗留） | 1 个单元 |
| `/etc/avrag-rs/avrag.env.bak*` | 11 个备份，其中 **2 个 644 权限**（含明文密钥，同机可读） | 安全风险 |
| `/opt/avrag-rs/frontend` | 267 MB，历史哈希产物累积 | 视占用而定 |
| VPS env 键 | 含 13 个死键 + OpenCode 残留 | 与批次 2 同步 |

### 1.7 明确保留（不要误删）

`docs/vgi/fixtures/*.json`（评测证据，仓库规则要求留档）、`avrag-rs/crates/app/tests/product_e2e/fixtures/*`（测试夹具）、`contracts/`（跨 workspace 共享 crate）、`docs/articles/`（已发布内容源）、`dist/desktop-release/`（已上线产物，删除需另议）。

## 2. 执行批次

每批 = 一个 commit（便于 `git revert`）+ 一组验证门。任何验证门失败即停止，不进下一批。

### 批次 0：基线

- 记录 `git rev`、`scripts/deploy-status.sh` 输出、三处部署 rev
- 跑一次 `cargo test -p agent-loop -p avrag-search -p app-core --lib` 确认绿灯
- 备份 VPS：`/etc/avrag-rs/avrag.env` 与 `docker images` 清单落地到本地（便于回滚比对）

### 批次 1：历史资产与遗留文件（零风险）

删除：`archive/`、`docs-recovered-from-grok/`、`osv7/`、`research/`、`design-md/`、根目录 8 项遗留、`avrag-rs/.run/.env.runtime`；本地未跟踪的 `avrag-rs/crates/{web-ui,web-sdk}`。

同步：`docs/README.md` 索引移除失效链接；`.gitignore` 清理对应规则。

**验证门：** `git grep` 复验零代码引用；`cargo check --workspace` 无变化；`scripts/deploy-status.sh` 全绿。

### 批次 2：代码级废弃物

删除 `crates/storage-local`（含 workspace 成员声明）；清理 13 个死 env 键（`.env` + `.env.example`）；逐条审查 45 处 `allow(dead_code)`（可删的删、需保留的改用 `#[expect(dead_code, reason=…)]`）；清理 2 处 `#[deprecated]`。

**验证门：** `cargo test -p <受影响包> --lib`；`clippy --workspace` 无新增告警；env 扫描脚本复验 0 死键。

### 批次 3：需拍板的大件（见 §3 决策）

按决策结果执行 desktop 子树、`bins/client`、`packages/`、契约机制、`deploy/` 收敛。

**验证门：** 每删一项跑对应构建（前端 `cargo check -p web-ui`、后端 `cargo check --workspace`）+ 一次真实部署冒烟。

### 批次 4：VPS 收敛

删除 3 个退出容器 → 定向删除 5 类冗余镜像 → 删除 `avrag-frontend` 单元 → 备份文件只留最近 1 个并统一 `chmod 600` → 清理 `/opt/avrag-rs/frontend` 历史产物 → VPS env 与代码对齐。

**验证门：** `scripts/deploy-status.sh` 全绿；公网 `app.contextlm.top`、`/health`、`/desktop`、`/releases/desktop/latest.json` 均 200；容器数回落为 api/worker/postgres/redis（+ 业务外 crw/ghost）。

## 3. 需要拍板的决策

| # | 决策 | 选项 | 我的建议 |
|---|---|---|---|
| D1 | `desktop/` + `desktop_gpui/`（28.5 MB） | A 整树删除并清掉相关脚本分支 / B 只删 25.7 MB 的 mingw DLL 保留源码 | **A**：产品线已取消；产物已在站点发布，源码可从 git 历史取回 |
| D2 | `bins/client`（MCP/CLI） | 随 D1 删除 / 保留（若仍对 coding agent 分发） | 取决于是否还分发 `context-os-mcp` |
| D3 | 合成结构化契约 | A 启用 unified（rag/search）/ B 整体删除 / C 保留标注 | **A**（上一轮已论证：引用可靠性根因） |

## 4. 时间成本

| 批次 | 预估 |
|---|---|
| 0 基线 | 10 分钟 |
| 1 历史资产 | 30–45 分钟 |
| 2 代码级 | 1–2 小时（含 45 处审查） |
| 3 大件 | 1–3 小时（随决策） |
| 4 VPS | 30–60 分钟 |

## 5. 回滚

- 仓库：每批独立 commit，`git revert <rev>` 即可回到上一状态。
- VPS：容器/镜像删除前保存 `docker inspect` 与镜像清单；env 备份保留最近一份；systemd 单元删除前复制到 `/tmp`。
- 删除类操作一律分批小步，不做一次性大合并。
