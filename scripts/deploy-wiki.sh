#!/usr/bin/env bash
# Build Quartz wiki and deploy static site to VPS (artifacts only).
# Source of truth: wiki-content git tree at $WIKI_CONTENT; engine at $WIKI_QUARTZ.
#
# Usage:
#   bash scripts/deploy-wiki.sh          # build + publish release
#   APPLY_NGINX=1 bash scripts/deploy-wiki.sh  # also sync deploy/nginx/wiki.contextlm.top.conf + reload
#
# Env (avrag-rs/.env or shell):
#   WIKI_CONTENT   default $HOME/wiki        (content repo)
#   WIKI_QUARTZ    default $HOME/wiki-quartz (engine repo)
#   VPS_MAIN_*     host/user/password
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
ENV_FILE="$ROOT/avrag-rs/.env"
WIKI_CONTENT="${WIKI_CONTENT:-$HOME/wiki}"
WIKI_QUARTZ="${WIKI_QUARTZ:-$HOME/wiki-quartz}"
REMOTE_ROOT="/var/www/wiki"
APPLY_NGINX="${APPLY_NGINX:-0}"

die() { echo "deploy-wiki: $*" >&2; exit 1; }
log() { echo "deploy-wiki: $*"; }

if [[ -f "$ENV_FILE" ]]; then
  set -a
  # shellcheck disable=SC1090
  source "$ENV_FILE"
  set +a
fi

: "${VPS_MAIN_HOST:?set VPS_MAIN_HOST in avrag-rs/.env}"
: "${VPS_MAIN_USER:?set VPS_MAIN_USER}"
: "${VPS_MAIN_PASSWORD:?set VPS_MAIN_PASSWORD}"
[[ -d "$WIKI_CONTENT" ]] || die "content repo not found: $WIKI_CONTENT"
[[ -d "$WIKI_QUARTZ" ]] || die "engine repo not found: $WIKI_QUARTZ"

SSH=(sshpass -p "$VPS_MAIN_PASSWORD" ssh -o StrictHostKeyChecking=no "${VPS_MAIN_USER}@${VPS_MAIN_HOST}")
RSYNC=(sshpass -p "$VPS_MAIN_PASSWORD" rsync -az --delete -e "ssh -o StrictHostKeyChecking=no")
SCP=(sshpass -p "$VPS_MAIN_PASSWORD" scp -o StrictHostKeyChecking=no)

cd "$WIKI_CONTENT"
REV="$(git rev-parse --short HEAD 2>/dev/null || echo unknown)"
DIRTY=""
if ! git diff --quiet 2>/dev/null || ! git diff --cached --quiet 2>/dev/null; then
  DIRTY="+dirty"
fi
RELEASE_ID="$(date -u +%Y%m%d%H%M%S)-${REV}${DIRTY}"
BUILT_AT="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
log "rev=${REV}${DIRTY} release=${RELEASE_ID}"

log "building quartz…"
cd "$WIKI_QUARTZ"
STAGE="$(mktemp -d /tmp/wiki-deploy.XXXXXX)"
trap 'rm -rf "$STAGE"' EXIT
npx quartz build -d "$WIKI_CONTENT" -o "$STAGE/dist"
[[ -f "$STAGE/dist/index.html" ]] || die "build produced no index.html"

cat > "$STAGE/dist/DEPLOY_META.json" <<EOF
{
  "component": "wiki",
  "content_rev": "${REV}",
  "dirty": $([[ -n "$DIRTY" ]] && echo true || echo false),
  "release_id": "${RELEASE_ID}",
  "built_at": "${BUILT_AT}",
  "host": "$(hostname -s 2>/dev/null || echo local)"
}
EOF

log "upload → ${REMOTE_ROOT}/releases/${RELEASE_ID}"
"${SSH[@]}" "mkdir -p '${REMOTE_ROOT}/releases/${RELEASE_ID}'"
"${RSYNC[@]}" "$STAGE/dist/" "${VPS_MAIN_USER}@${VPS_MAIN_HOST}:${REMOTE_ROOT}/releases/${RELEASE_ID}/"

log "atomic switch current → ${RELEASE_ID}"
"${SSH[@]}" bash -s <<REMOTE
set -euo pipefail
ln -sfn "releases/${RELEASE_ID}" "${REMOTE_ROOT}/current"
chmod -R a+rX "${REMOTE_ROOT}/releases/${RELEASE_ID}"
test -f "${REMOTE_ROOT}/current/index.html"
# 保留最近 5 个 release
cd "${REMOTE_ROOT}/releases"
ls -1t | tail -n +6 | xargs -r rm -rf
REMOTE

log "local check via nginx (Host header)…"
"${SSH[@]}" "curl -s -o /dev/null -w 'local:%{http_code}\n' -H 'Host: wiki.contextlm.top' http://127.0.0.1/ || true"

if [[ "$APPLY_NGINX" == "1" ]]; then
  CONF="wiki.contextlm.top.conf"
  [[ -f "$ROOT/deploy/nginx/$CONF" ]] || die "missing deploy/nginx/$CONF"
  log "=== apply nginx conf ==="
  # Basic Auth 口令文件（缺则建，644 供 www-data 读取）
  : "${WIKI_BASIC_AUTH_USER:?set WIKI_BASIC_AUTH_USER in avrag-rs/.env}"
  : "${WIKI_BASIC_AUTH_PASSWORD:?set WIKI_BASIC_AUTH_PASSWORD in avrag-rs/.env}"
  HASH="$(openssl passwd -apr1 "$WIKI_BASIC_AUTH_PASSWORD")"
  "${SSH[@]}" "echo '${WIKI_BASIC_AUTH_USER}:${HASH}' > /etc/nginx/.htpasswd-wiki && chmod 644 /etc/nginx/.htpasswd-wiki"
  "${SCP[@]}" "$ROOT/deploy/nginx/$CONF" "${VPS_MAIN_USER}@${VPS_MAIN_HOST}:/tmp/$CONF"
  "${SSH[@]}" "install -m 644 /tmp/$CONF /etc/nginx/conf.d/$CONF && nginx -t && systemctl reload nginx"
fi

log "deployed ${RELEASE_ID} → https://wiki.contextlm.top"
