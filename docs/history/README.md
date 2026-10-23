# 历史与产品历程（docs/history）

这里放**已蒸馏**的产品与工程历史。原则：

- **保留判断，不保留流水账**：原始计划 / 审查 / 交接文档已从工作树移除，其结论、转向原因与教训被压缩成可读的历程。
- **可追溯**：每一份被移除的文档都在 [`plan-ledger.md`](./plan-ledger.md) 里有独立一行（日期 / 标题 / 原路径），并可用删除前提交号 `git show <sha>:<原路径>` 取回原文。
- **历史不作为规范**：当前规范看 `AGENTS.md`、`docs/agent/`、`docs/design/`、`docs/vgi/`；决策看 `docs/adr/`。

## 文件

| 文件 | 内容 |
|---|---|
| [`product-thinking-timeline.md`](./product-thinking-timeline.md) | 2026-05 → 2026-10 的七个时代：当时的判断、做了什么、为何转向、留下什么；含 8 个关键转折与已删机制的教训 |
| [`plan-ledger.md`](./plan-ledger.md) | 逐份台账（约 290 行），按时代分组，可据此取回任意原文 |

## 不进这里的文档

| 类别 | 位置 | 为什么保留原文 |
|---|---|---|
| 架构决策记录 | `docs/adr/`、`avrag-rs/docs/adr/` | ADR 是不可改写的决策凭据 |
| 当前规范与规则 | `AGENTS.md`、`CLAUDE.md`、`docs/agent/` | 生效中 |
| 产品 IA / 视觉 | `docs/design/` | 生效中 |
| VGI 设计文档 | `docs/vgi/` | 文档即事实源，代码由其再生 |
| 对外内容与文案 | `docs/articles/`、`docs/copy-catalog/` | 已发布内容源 |
| 仍在被规则引用的历史文档 | 见下方清单 | 被 `AGENTS.md` / `docs/agent/product-apps.md` 等直接引用 |

仍在引用的历史文档清单（保留原文，不再新增）：

- `docs/engineering/SOLO_DISCIPLINE.md`
- `docs/engineering/LOCAL_VPS_ALIGNMENT_PLAN_2026-07-14.md`
- `docs/engineering/WORKSPACE_RENAME_DECISIONS_2026-07-09.md`
- `docs/engineering/INGESTION_AND_ORG_REMOVAL_UNIFIED_PLAN_2026-07-10.md`
- `docs/engineering/PRODUCT_APP_RESIDUAL_CLEANUP_PLAN_2026-07-10.md`
- `docs/engineering/PROFILE_MEMORY_SCOPE_CHAT_SEARCH.md`
- `docs/engineering/TEST_PYRAMID_DEDUP_MAP.md`
- `docs/engineering/frontend-visual-debt.md`
- `docs/plans/2026-09-06-directory-plugin-prd.md`

## 关于历史文档里的失效链接

ADR（`docs/adr/`、`avrag-rs/docs/adr/`）与少量历史记录里保留了指向已移除计划的链接。这是**预期内**的：

- ADR 是不可改写的决策凭据，不因外部文件移动而编辑；
- 扼要的历史文档同理，改它等于改写当时记录；
- 需要原文时按台账里的提交号 `git show <sha>:<原路径>` 取回。

活文档（`docs/agent/`、`docs/design/`、`avrag-rs/docs/` 等）中的失效链接已统一重定向到本目录的时间线。

## 新增历史时的做法

1. 阶段性计划完成后，把结论写进 `product-thinking-timeline.md` 对应时代（判断 / 做了什么 / 转向 / 教训）。
2. 在 `plan-ledger.md` 登记一行（日期 / 标题 / 原路径）。
3. 从工作树删除原始文档——git 历史即原文存档。
4. 例外：会成为长期规范的，升级进 `docs/agent/` 或 `docs/design/`；属于决策的，写 ADR。
