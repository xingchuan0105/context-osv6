Status: extracted from AGENTS/CLAUDE for progressive disclosure. AGENTS.md links here.

# WSL Environment, Docker Services & VPS

**Environment**: WSL2 with Docker CE. Core services run via system services or Docker.

## Service status (assume running — do NOT re-verify unless asked)

| Service | Type | Status | Check |
|---------|------|--------|-------|
| **Milvus** | Docker container | Long-running | `docker ps \| grep milvus-standalone` |
| **MinIO (Milvus)** | Docker container | Part of milvus stack | same |
| **etcd (Milvus)** | Docker container | Part of milvus stack | same |
| **PostgreSQL** | System (pg_ctlcluster) | Running | `pg_isready -h 127.0.0.1 -p 5432` |
| **Redis** | System service | Running | `redis-cli ping` |
| **MinIO (Dev)** | Standalone process | On-demand | `scripts/dev-services-up.sh` |

## Retrieval backend (local)

| `RETRIEVAL_BACKEND` (in `avrag-rs/.env`) | Needs | Notes |
|----------------------------------------|-------|--------|
| **`pgvector`** (local default / private) | Postgres + `vector` extension + migration `0060` | **No Milvus.** Package e.g. `postgresql-16-pgvector`. |
| **`milvus`** (SaaS / scale) | Docker stack on `:19530` | `docker compose -f avrag-rs/docker-compose.milvus.yml up -d` |

`scripts/product-dev-up.sh` reads `.env`: for pgvector it skips Milvus health as a hard dependency; for milvus it warns if `:19530` is down.

## Rules for agents

1. **Milvus stack (Docker)**: only required when `RETRIEVAL_BACKEND=milvus` (or RAG E2E that assumes Milvus). Long-running containers (`milvus-standalone`, `milvus-etcd`, `milvus-minio`). **Do not** `docker-compose up` unless a container is actually stopped *and* the backend needs it. Status via `docker ps | grep milvus` (not `docker-compose ps`).
2. **PostgreSQL & Redis**: system services, **not** Docker. `sudo pg_ctlcluster 16 main start` / `sudo service redis-server start` only if confirmed down. For **pgvector**, also ensure `CREATE EXTENSION vector` and migrations.
3. **Test PostgreSQL containers** (`avrag-test-pg-*`): intentionally left running between E2E runs. **Do not** stop or prune unless asked.
4. **If a service appears down, check in order**: `pg_isready -h 127.0.0.1` → `redis-cli ping` → (if milvus backend) `docker ps` / compose up. Dev stack: `bash scripts/product-dev-up.sh`.

## Outbound proxy (WSL)

The Windows VPN proxy is exposed to WSL at the gateway (`http://<wsl-gateway>:20000`). Shell config: `~/.bash_proxy` (sourced from `~/.bashrc`, toggled by `WSL_USE_WINDOWS_PROXY=auto|always`); Rust services read the same triple from `avrag-rs/.env`.

China-reachable endpoints bypass the proxy via `NO_PROXY` (both files). Keep them in sync; note that `~/.bash_proxy` only applies to interactive shells — non-interactive callers inherit the parent environment.

- `dashscope.aliyuncs.com`, `.maas.aliyuncs.com` — 百炼/Bailian (北京). **Must stay direct**: the proxy exits Singapore, so proxied calls cross regions and uploads are slow.
- `api.deepseek.com`, `api.siliconflow.cn`, `mineru.net`, `paddleocr.aistudio-app.com`, `.kimi.com`, `.moonshot.cn`, `.moonshot.ai`, `.xiaomimimo.com`.

## Port bindings (reference — do not remap without user request)

| Service | Port |
|---------|------|
| Milvus gRPC | `127.0.0.1:19530` |
| Milvus metrics REST | `127.0.0.1:19091` |
| PostgreSQL | `127.0.0.1:5432` |
| Redis | `127.0.0.1:6379` |
| MinIO (Dev) API / Console | `127.0.0.1:9000` / `127.0.0.1:9001` |

All connection endpoints are pre-configured in `avrag-rs/.env` (`MILVUS_URL`, `DATABASE_URL`, `REDIS_URL`, `MINIO_ENDPOINT`) — read from there, never ask the user.

## VPS cloud deployment

**The formal deploy path is scripts only.** Do not ad-hoc ssh/scp product code from chat.

- Credentials live in `avrag-rs/.env`: **`VPS_MAIN_HOST` / `VPS_MAIN_USER` / `VPS_MAIN_PASSWORD` only.** Read from there; never ask the user, never paste values into docs or chat.
- Publish via `scripts/deploy-frontend.sh`, `scripts/deploy-backend.sh`, `scripts/deploy-public-sites.sh`, `scripts/publish-desktop-release.sh`; status via `scripts/deploy-status.sh`.
- Blog (Ghost): posts via `scripts/deploy-blog-post.sh` (also rebuilds the portal's latest-posts list); theme (`~/context-os-theme`) and site/author SEO settings via `scripts/deploy-blog-seo.sh` (`DRY_RUN=1` shows the theme diff and current values). ELO and Sparklist deploy from their own repos (`~/ELO-everything/deploy/deploy.sh`, `~/forum-niche-weekly/scripts/deploy-vps.sh`).
- Alignment plan: [`docs/engineering/LOCAL_VPS_ALIGNMENT_PLAN_2026-07-14.md`](../engineering/LOCAL_VPS_ALIGNMENT_PLAN_2026-07-14.md).
- When deploying, always verify service health on the VPS before reporting success.
- **Fleet: main only.** One cloud host runs backend + frontend (+ public sites / desktop static as published). The former **qdrant** VPS is **cancelled** (no `VPS_QDRANT_*`). Retrieval is not a second VPS — use local/SaaS `RETRIEVAL_BACKEND` (`pgvector` or `milvus`). IPs are intentionally not repeated here — read `VPS_MAIN_HOST` from `.env` when a script or runbook needs it.

### China economic scenarios under the blog domain

`https://blog.contextlm.top/china-economy/` serves the standalone prototype's `dist/` directory. The remaining blog routes continue to use Ghost. No Node/Python service, new domain, or additional TLS certificate is required.

```bash
CHINA_ECONOMY_DIR=/path/to/china-economic-futures \
  bash scripts/deploy-public-sites.sh china-economy
```

The explicit `china-economy` target uploads a versioned static release, applies only the marked route in `deploy/nginx/ghost.conf`, tests Nginx, and reloads it. It rejects unrelated live-blog configuration drift, preserves the previous release and Nginx backup, and restores them if activation or origin checks fail. It verifies the prototype's assets byte-for-byte plus blog home/RSS before success; also verify the public HTTPS URL from the client after deploying. Existing default/all site targets are unchanged.
