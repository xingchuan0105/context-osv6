Status: extracted from AGENTS/CLAUDE for progressive disclosure. AGENTS.md links here.

# WSL Environment, Docker Services & VPS

**Environment**: WSL2 with Docker CE. Core services run via system services or Docker.

## Service status (assume running — do NOT re-verify unless asked)

| Service | Type | Status | Check |
|---------|------|--------|-------|
| **PostgreSQL** | System (pg_ctlcluster) | Running | `pg_isready -h 127.0.0.1 -p 5432` |
| **Redis** | System service | Running | `redis-cli ping` |
| **MinIO (Dev)** | Standalone process | On-demand | `scripts/dev-services-up.sh` |

## Retrieval backend (local)

Postgres is the **sole** retrieval data plane (Jev Wiki runtime, ADR-0012): BM25
over `rag_text_chunks` + `chunk_facet`/`doc_facet`. **Milvus and the pgvector
`vector` extension are retired** (W7, migration `0094`) — the Docker Milvus
stack (`milvus-standalone`/`etcd`/`milvus-minio`) is no longer needed by the
product; leave any surviving containers alone unless asked to prune them.

## Rules for agents

1. **PostgreSQL & Redis**: system services, **not** Docker. `sudo pg_ctlcluster 16 main start` / `sudo service redis-server start` only if confirmed down.
2. **Test PostgreSQL containers** (`avrag-test-pg-*`): intentionally left running between E2E runs. **Do not** stop or prune unless asked.
3. **If a service appears down, check in order**: `pg_isready -h 127.0.0.1` → `redis-cli ping`. Dev stack: `bash scripts/product-dev-up.sh`.

## Outbound proxy (WSL)

The Windows VPN proxy is exposed to WSL at the gateway (`http://<wsl-gateway>:20000`). Shell config: `~/.bash_proxy` (sourced from `~/.bashrc`, toggled by `WSL_USE_WINDOWS_PROXY=auto|always`); Rust services read the same triple from `avrag-rs/.env`.

China-reachable endpoints bypass the proxy via `NO_PROXY` (both files). Keep them in sync; note that `~/.bash_proxy` only applies to interactive shells — non-interactive callers inherit the parent environment.

- `dashscope.aliyuncs.com`, `.maas.aliyuncs.com` — 百炼/Bailian (北京). **Must stay direct**: the proxy exits Singapore, so proxied calls cross regions and uploads are slow.
- `api.deepseek.com`, `api.siliconflow.cn`, `mineru.net`, `paddleocr.aistudio-app.com`, `.kimi.com`, `.moonshot.cn`, `.moonshot.ai`, `.xiaomimimo.com`.

## Port bindings (reference — do not remap without user request)

| Service | Port |
|---------|------|
| PostgreSQL | `127.0.0.1:5432` |
| Redis | `127.0.0.1:6379` |
| MinIO (Dev) API / Console | `127.0.0.1:9000` / `127.0.0.1:9001` |

All connection endpoints are pre-configured in `avrag-rs/.env` (`DATABASE_URL`, `REDIS_URL`, `MINIO_ENDPOINT`) — read from there, never ask the user.

## VPS cloud deployment

**The formal deploy path is scripts only.** Do not ad-hoc ssh/scp product code from chat.
- **Before deploying a static site, prove which revision is live.** `deploy-public-sites.sh` publishes whatever the site directory (or `LANDING_DIR`) contains, regardless of branch. Check `/var/www/<site>/DEPLOY_META.json`, the access log over the last few days, and the full branch list (`git branch -a`, `git log --all`). On 2026-11-11 the brand site was published from `main` while production was built from `evidence-studio-20261110`, which restored an older slogan and turned every `/projects/*` page into a 404. `main` now tracks the published white design; keep it that way.

- Credentials live in `avrag-rs/.env`: **`VPS_MAIN_HOST` / `VPS_MAIN_USER` / `VPS_MAIN_PASSWORD` only.** Read from there; never ask the user, never paste values into docs or chat.
- Publish via `scripts/deploy-frontend.sh`, `scripts/deploy-backend.sh`, `scripts/deploy-public-sites.sh`; status via `scripts/deploy-status.sh`. The former `scripts/publish-desktop-release.sh` no longer exists and was not the deploy path for the roguechess static site — do not restore it.
- Blog (Ghost): posts via `scripts/deploy-blog-post.sh` (also rebuilds the portal's latest-posts list); templates and site/author SEO settings via `scripts/deploy-blog-seo.sh` (`DRY_RUN=1` shows the theme diff and current values); stylesheets via `scripts/deploy-blog-theme-css.sh`.
- Blog stylesheets are a separate publish path because `deploy-blog-seo.sh` syncs only `*.hbs`, `partials/` and the OG image. The CSS script diffs, uploads `assets/css/brand.css` and `tokens.css`, keeps `.bak-<UTC stamp>` backups, restarts `ghost-blog` so Ghost recomputes theme asset hashes, and verifies both origin and public URL; it rewrites the `@import` to `tokens.css?v=<hash>` because Cloudflare caches unversioned assets for a year. `DRY_RUN=1` shows the diff only.
- `why-api` health is `GET /api/health` on `127.0.0.1:8082` (there is no `/health` route); the deploy probe and any uptime monitor must use that path. ELO and Sparklist deploy from their own repos (`~/ELO-everything/deploy/deploy.sh`, `~/forum-niche-weekly/scripts/deploy-vps.sh`).
- Alignment plan: [`docs/engineering/LOCAL_VPS_ALIGNMENT_PLAN_2026-07-14.md`](../engineering/LOCAL_VPS_ALIGNMENT_PLAN_2026-07-14.md).
- When deploying, always verify service health on the VPS before reporting success.
- **Fleet: main only.** One cloud host runs backend + frontend (+ public sites / desktop static as published). The former **qdrant** VPS is **cancelled** (no `VPS_QDRANT_*`). Retrieval is Postgres on the same host — no second VPS and no vector sidecar. IPs are intentionally not repeated here — read `VPS_MAIN_HOST` from `.env` when a script or runbook needs it.

### China economic scenarios under the blog domain

`https://blog.contextlm.top/china-economy/` serves the standalone prototype's `dist/` directory. The remaining blog routes continue to use Ghost. No Node/Python service, new domain, or additional TLS certificate is required.

```bash
CHINA_ECONOMY_DIR=/path/to/china-economic-futures \
  bash scripts/deploy-public-sites.sh china-economy
```

The explicit `china-economy` target uploads a versioned static release, applies only the marked route in `deploy/nginx/ghost.conf`, tests Nginx, and reloads it. It rejects unrelated live-blog configuration drift, preserves the previous release and Nginx backup, and restores them if activation or origin checks fail. It verifies the prototype's assets byte-for-byte plus blog home/RSS before success; also verify the public HTTPS URL from the client after deploying. Existing default/all site targets are unchanged.

### Roguechess static site (`/releases/desktop/roguechess/`)

`https://app.contextlm.top/releases/desktop/roguechess/` serves the static Vite build from `~/rougechess` (override with `ROGUECHESS_DIR`). Deploy it with the `roguechess` target of `scripts/deploy-public-sites.sh`; the obsolete `scripts/publish-desktop-release.sh` does not apply to this static site.

```bash
bash scripts/deploy-public-sites.sh roguechess
SKIP_BUILD=1 bash scripts/deploy-public-sites.sh roguechess   # reuse a verified dist/
```

The target refuses a dirty worktree (including untracked files), builds with `GIT_SHA=<full HEAD>`, and runs `npm run release:verify`; `SKIP_BUILD=1` still runs `release:verify` and additionally requires `dist/build-manifest.json` to carry that same HEAD and `dist/index.html` to exist. The upload is a plain static bundle: no symlinks, secrets, `node_modules`, or engine binaries.

Releases live at `/var/www/releases/roguechess-releases/<UTC timestamp>-<short SHA>` (outside the `/releases/desktop/` Nginx alias, so old versions are not public). `/var/www/releases/desktop/roguechess` is initially the legacy plain directory and later a symlink; activation pre-creates a next symlink and swaps it with the live entry using `renameat2(RENAME_EXCHANGE)`, so both transitions have no missing-path window. The script proves exchange support on the target filesystem before touching live. On failure it exchanges the old entry back; on success it keeps the previous plain directory as `<id>.prev/` in the store, or removes only the old symlink while retaining its target. Failed releases stay in the store for inspection; there is no retention cleanup.

Before activation the script proves the previous manifest is rollback-able (all listed files still present), requires Nginx active plus `nginx -t` passing, and does not reload or restart Nginx. It also copies hashed assets that exist in the old `assets/` but not the new release into the new release without overwriting anything: the alias sends `Cache-Control: max-age=300`, so HTML cached for up to five minutes can still fetch old asset URLs. Manifest-listed files remain byte-identical to `dist/`; the extra assets are cache compatibility only. After the swap it fetches the manifest, index, and every manifest-listed file through `https://app.contextlm.top` with `curl --resolve app.contextlm.top:443:127.0.0.1` and compares them byte-for-byte, swapping back on any mismatch. Per-release metadata is written to the store as `<id>.meta.json`, and deploy history goes to `/opt/avrag-rs/DEPLOYED.txt`.
