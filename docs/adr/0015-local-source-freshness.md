# ADR 0015: 本地源新鲜度——路径绑定 + 查询入口脏检 + 摘除式过期

## Status

**Accepted / Slice-1+2 shipped** — 2026-10-15 裁决；2026-10-16 文件级绑定 + 查询入口 stat 脏检 + 摘除式过期（迁移 `0102`）、目录绑定 readdir 增删检测（迁移 `0103`，`workspace.add_local_dir`）落地，`AVRAG_LOCAL_SOURCES_ENABLED` 默认关。后台 sha 巡检、git hook 触发仍在 §9 待建。

目录切片补记：**一文件一文档**由 `UNIQUE(owner_user_id, path)` 强制——手动重加/目录扫描竞态收敛到既有文档（响应 `status: "bound"`）；挂载根目录整体不可读（拔盘/权限崩坏）判定为环境故障，整棵子树跳过本轮 reconcile 不连坐墓碑，离线窗口内文档继续以快照可检索。

已知残留（slice-1 不覆盖，与既有管线语义一致）：

- **死任务 → 文档停 `Failed` 直至新编辑**：漂移重编任务耗尽重试进 `dead_letter` 后，若指纹已写且文件未再变，stat 判 clean → 不再入队 → 文档停在 `Failed`（诚实可见，检索面外），恢复靠手动 reindex 或任一新编辑产生新幂等键。反向场景「指纹写丢 + 任务死透」不自锁：指纹陈旧 → 重检漂移 → `ON CONFLICT ... DO UPDATE WHERE status='dead_letter'` 复活死行 → 收敛。
- **权限类 stat/read 失败不墓碑**：PermissionDenied/EIO 计 failed 并保留下轮重试——被 chmod 掉的源会持续提供陈旧内容，视为管理员级故障而非源消亡。
- **可疑集扫描串行**：单绑定 10s 超时 + 整体 30s 预算，超出部分计 failed 顺延下轮——大库漂移风暴下 reconcile 有界但不保证当轮全覆盖。
- **同一文件跨 workspace 不共享**：`UNIQUE(owner, path)` 使第二个 workspace 的 add 收敛到 `bound` 响应而非新建文档——文档仍只在首个 workspace 的检索面内，第二个 workspace 的目录差集每轮会重试注册（一次索引查询，无写入）；跨 workspace 共享同一文档的语义留待有真实诉求时再设计。

关联：VOC 调研 [`docs/plans/geo-seo-briefs/voc-report-2026-10-15.md`](../plans/geo-seo-briefs/voc-report-2026-10-15.md)（快照过期/改字重导是双语圈高频痛点）；`ReindexReason`（`avrag-rs/crates/ingestion-types/src/lib.rs`）；facet 复用键（`avrag-rs/crates/storage-pgvector/src/facet.rs`）。

## Context

VOC 调研确认「库内容过期不更新」是知识库产品的多源高频抱怨：NotebookLM 静态快照（删了的来源还在答）、ima「没有更新概念，改几个字重新导入」、Notion 要求用户手动打 outdated 标签。Context OS 现状：

- 文档入库即拍快照进对象存储（`object://`），文件路径上传后丢弃；本地 MCP（`context-os-mcp` → `127.0.0.1:18080`）与云端走同一条 `create_upload → PUT 字节 → complete_upload` 管线。
- 重传同文件不去重，生成新 document_id（`duplicate_upload.rs` 明文记录）。
- 存在文档级手动 `reindex`（替换式覆写）；`ReindexReason` 已定义 `DriftDetected`/`ParserUpgrade`/`EmbeddingUpgrade` 但仅有 `Manual` 被使用——漂移检测未接线。
- facet 复用键为 (body_offset, body_len, text_sha256) 三元组：中间插入导致后续 chunk 全部移位即全部重判，增量复用实际只覆盖文末追加。
- 云端文档是字节副本，源文件不存在于服务侧——「传新删旧」是物理边界，无法提供源内更新。

本地 MCP 场景文件在用户盘上，具备做「真新鲜度」的不对称条件。问题落在两处：如何检测变更（触发与判定），以及变更后如何让重编译够便宜（块级复用）。

## Decision

1. **云端/本地分治**。云端维持快照语义，产品承诺止于「原地重编译 + 删除真清出检索面」，不宣称随源更新。本地 MCP 形态提供文件级新鲜度，产品承诺为「**下一次查询必然覆盖已保存的最新版**」——不承诺保存瞬间实时。

2. **路径绑定**。本地绑定的文档保留文件系统路径（新增存储字段）；绑定关系支持「目录 → workspace」，`readdir` 对比文件名集合检测新增与删除——「往目录丢文件自动入库」作为顺带能力。云端上传文档不持有路径，不进入本机制。

3. **触发与判定分离**。触发源（git commit hook、MCP 会话建立 reconcile、手动 `reindex`、可选文件监听）仅是「去核查该文档」的提示，**不承担变更判定**。判定永远是指纹比对：per-document 记录 `(path, mtime_ns, size, sha256, last_scan_ts)`。任何单一触发源缺席不影响正确性——用户保存未 commit 时由查询入口脏检兜底。

4. **脏检前置到查询入口**，而非引用时刻。每次检索/问答请求先对库内绑定路径做 `stat` 扫描：

   | stat 结果 | 判定 | 动作 |
   |---|---|---|
   | (mtime, size) 不变 | 干净 | 放行（µs/文件） |
   | mtime 或 size 变 | 疑似 | 算 sha256：同→仅更新记录；异→重编译 |
   | stat 失败 | 删除 | 墓碑 + 摘除检索面 |
   | 新路径（目录绑定） | 新增 | 注册文档 + 编译 |

   引用时刻校验存在两个结构性缺陷，故否决：新内容不在索引中永远不会被命中（漏检盲区）；大改后旧标签照常命中但读出的是已不存在的内容（幽灵引用）。

5. **脏文档即时摘除**。检出变更的文档立刻退出检索面并排队重编译，状态面显示「更新中」；宁可短暂缺席，不可引用已不存在的内容——引用幻觉比普通幻觉更伤信任。无人查询时不编译：未观测的过期没有后果。

   **share/公开链接请求保留快照语义、跳过 reconcile**：§4 的「每次检索请求」指 owner 面（含 API-key 通道）。快照即契约——公开读者读到的是分享时刻固定的版本，不会因源文件后续改动而漂移；语义取舍而非缺口。

6. **两级指纹，git index 同款**。
   - stat 粗筛：缓存 dentry 上 µs 级，万级文件串行 <10ms，必要时并行遍历。
   - sha256 复核：SHA-NI 下 ~1–2 GB/s，受磁盘读限速；仅跑疑似文件，拦截「mtime 变内容未变」的编辑器 touch 误报——一次 10ms 哈希换一次秒级 Jev 调用。
   - **racy-clean**（git 同款规则）：文件 mtime ≥ last_scan_ts 的进待定名单，下次查询强制 sha 复核一次。
   - **mtime 回拨**（`touch -d`、tar 还原时间戳）stat 层会漏：缓解为低频后台全量 sha 巡检 + 手动 reindex 兜底；残留窗口可接受，不为其加重运行时成本。

7. **文档级重编译，不做跨次块级复用**。脏文档整篇重切重判（`replace_document_index`/`replace_document_facets` 本即全量替换语义），一次编辑不管改几个字都全量重来。理由：编辑频率是人手级别的（一天几次到几十次），单文档全量 Jev 成本可接受，换来语义绝对简单——不存在「哪块变了」的判定边界问题。既有 (offset, len, sha256) 复用键保留不动，仅服务未变更文档的重跑场景；sha256 在本机制中只用于文件级脏检（mtime 变内容未变 → 免重编），不参与块身份。

8. **复用既有任务通道**。脏文档走 `ReindexDocument` + `ReindexReason::DriftDetected`（枚举已定义未接线，本 ADR 启用）；删除走既有 cleanup 级联（清索引/facet）；重编译沿用 `replace_document_index` / `replace_document_facets` 替换语义。

9. **git 仓库加速通道**（可选 hint，非必需）。库绑定 git 仓库时，`git diff --name-only <last-indexed-HEAD>` 直接给出变更集；post-commit hook 调 `context-os reindex` 让脏检提前发生。覆盖的是「已提交」子集，未提交保存仍由 §4 兜底。

## Considered Options

- **文件监听（notify/fsnotify）常驻**：改动秒级感知，但跨平台行为不一致；编辑器原子写（临时文件+rename）事件落旧 inode 易丢；进程不在期间的事件永久丢失。「没人问时保持索引热乎」对本地知识库是伪需求——未观测的过期没有后果。可作可选加速 hint，不作判定依据。
- **引用时刻校验（validate-on-read）**：只 stat 被引文档，成本最小，但见 §4 两个结构性缺陷——漏检新内容、放行幽灵引用。否决。
- **每查询全量 sha**：1 GB 语料 ≈ 0.5–3s/次查询，不可接受；stat 粗筛是必要前置。
- **维持手动 reindex 现状**：无法兑现「保存即生效」，且与竞品同弱——ima 式「改字重导」恰是 VOC 高频槽点，本地形态放弃差异化。
- **云端也做路径绑定/新鲜度**：物理不可行——云端持有的是字节副本，无源可比对。

## Consequences

- **已建**：文档→本地路径绑定（`document_local_sources`）、目录挂载（`workspace_local_dirs` + 绑定 `dir_path` 归属标记）、指纹元组、查询入口 stat 脏检（四个检索入口前置）、摘除式过期、readdir 增删检测。
- **待建**：后台 sha 巡检（低优先级，对抗 mtime 回拨残留窗口）、git hook 提前触发（可选 hint）。
- **已改**：`ReindexReason::DriftDetected` 接线；文档级重编译复用现有 `reindex_document` 路径，无块级改动。
- ~~开放验证项~~（已随文档级粒度消解）：chunker 边界策略无需核实——整篇重编译下切块策略不影响正确性与成本结构。
- **首次变更后的首个查询变慢**（触发重编译），语义为「慢一点但必然正确」；此后正常。
- **摘除窗口**：大文档重编译期间检索缺席——优先选正确性而非可用性；窗口时长 = 单文档编译时延。
- **云端收益**：「删除即清出检索面」可对 NotebookLM「删了还在答」形成可写差异点（级联清理已存在）。
- **移除条件**：本地部署形态取消则本机制整体移除；若云端引入源连接器（Drive/Notion 同步类），路径绑定泛化为「外部源指针 + 源端指纹」，判定机制可复用。
