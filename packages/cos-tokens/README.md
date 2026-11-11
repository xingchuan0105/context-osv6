# cos-tokens — Context-OS White AI Workspace

Canonical visual tokens for App + public sites.

- Spec: `docs/design/STYLE_BASELINE.md`（White AI Workspace，2026-11-11）
- Source of truth: `tokens.css`
- Mark: `mark.svg`（填充矩形用 `currentColor`）

浅色令牌为纯白工作台 + 单一镉橙强调色；暗色值保留 2026-11 之前的历史基线，不在本轮范围。

## Sync

```bash
bash packages/cos-tokens/sync.sh
```

`sync.sh` 会同时改写本机其它仓库，只更新 App 时用 `cp`：

```bash
cp packages/cos-tokens/tokens.css frontend_rust/style/design-tokens.css
cmp packages/cos-tokens/tokens.css frontend_rust/style/design-tokens.css
```

`crates/web-ui/tests/style_baseline_guard.rs` 的 `test_white_ai_workspace_tokens` 会校验两份文件字节一致。

| Target | Path |
|--------|------|
| App | `frontend_rust/style/design-tokens.css` |
| Landing | `../context-os-landing/styles/cos-tokens.css` |
| Why | `../whyiamright/frontend/src/styles/cos-tokens.css` |
| Ghost | `../context-os-theme/assets/css/tokens.css` |
| Cchess | `../cchess/frontend/src/cos-tokens.css` |

Also copies `mark.svg` beside each target where useful.
