#!/usr/bin/env bash
# Build frontend_rust (Leptos SSR, web-server) and deploy to VPS.
# Source of truth: local git tree. VPS receives artifacts only.
#
# W5 cutover: the product web surface is the Leptos SSR app served by
# crates/web-server on 127.0.0.1:3001 — the same port the retired Next.js
# frontend occupied, so nginx routing is unchanged. This script stops the
# legacy `avrag-frontend` unit and brings up `avrag-web-server`.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
ENV_FILE="$ROOT/avrag-rs/.env"
FE_DIR="$ROOT/frontend_rust"
REMOTE_DIR="/opt/avrag-rs/frontend"
STAGE="$(mktemp -d /tmp/avrag-fe-deploy.XXXXXX)"
trap 'rm -rf "$STAGE"' EXIT

die() { echo "deploy-frontend: $*" >&2; exit 1; }

if [[ -f "$ENV_FILE" ]]; then
  set -a
  # shellcheck disable=SC1090
  source "$ENV_FILE"
  set +a
fi

: "${VPS_MAIN_HOST:?set VPS_MAIN_HOST in avrag-rs/.env}"
: "${VPS_MAIN_USER:?set VPS_MAIN_USER}"
: "${VPS_MAIN_PASSWORD:?set VPS_MAIN_PASSWORD}"

SSH=(sshpass -p "$VPS_MAIN_PASSWORD" ssh -o StrictHostKeyChecking=no "${VPS_MAIN_USER}@${VPS_MAIN_HOST}")
SCP=(sshpass -p "$VPS_MAIN_PASSWORD" scp -o StrictHostKeyChecking=no)

cd "$ROOT"
REV="$(git rev-parse --short HEAD 2>/dev/null || echo unknown)"
DIRTY=""
if ! git diff --quiet 2>/dev/null || ! git diff --cached --quiet 2>/dev/null; then
  DIRTY="+dirty"
fi
RELEASE_ID="${REV}${DIRTY}"
BUILT_AT="$(date -u +%Y-%m-%dT%H:%M:%SZ)"

SKIP_BUILD="${SKIP_BUILD:-0}"
NO_RESTART="${NO_RESTART:-0}"

echo "deploy-frontend: rev=${RELEASE_ID}"

SERVER_BIN="$FE_DIR/target/release/web-server"
SITE_DIR="$FE_DIR/target/site"

if [[ "$SKIP_BUILD" != "1" ]]; then
  # cargo-leptos toolchain: wasm target + wasm-bindgen-cli (pinned install
  # lives at ~/.local/opt/wasm-bindgen-cli-*; see frontend_rust/scripts/).
  for dir in "$HOME"/.local/opt/wasm-bindgen-cli-*/bin "$HOME"/.local/opt/wasm-bindgen-cli-*; do
    [[ -d "$dir" ]] && PATH="$dir:$PATH"
  done
  export PATH
  command -v cargo-leptos >/dev/null 2>&1 \
    || die "cargo-leptos not found (install: cargo install cargo-leptos)"
  command -v wasm-bindgen >/dev/null 2>&1 \
    || die "wasm-bindgen-cli not found (expected under ~/.local/opt/)"
  echo "deploy-frontend: cargo leptos build --release"
  ( cd "$FE_DIR" && cargo leptos build --release )
else
  echo "deploy-frontend: SKIP_BUILD=1 (using existing release artifacts)"
fi

[[ -x "$SERVER_BIN" ]] || die "missing $SERVER_BIN"
[[ -d "$SITE_DIR/pkg" ]] || die "missing $SITE_DIR/pkg (leptos build output)"

mkdir -p "$STAGE/site"
cp -a "$SERVER_BIN" "$STAGE/web-server"
chmod 755 "$STAGE/web-server"
# leptos hash-files mode resolves /pkg asset URLs from hash.txt next to the
# executable at request time; ship it alongside the binary.
cp -a "$FE_DIR/target/release/hash.txt" "$STAGE/hash.txt"
rsync -a --delete "$SITE_DIR/" "$STAGE/site/"

cat > "$STAGE/DEPLOY_META.json" <<EOF
{
  "component": "frontend",
  "runtime": "leptos-ssr",
  "git_rev": "${REV}",
  "dirty": $([[ -n "$DIRTY" ]] && echo true || echo false),
  "release_id": "${RELEASE_ID}",
  "built_at": "${BUILT_AT}",
  "host": "$(hostname -s 2>/dev/null || echo local)"
}
EOF

TGZ="/tmp/avrag-frontend-${RELEASE_ID//\//-}.tgz"
tar czf "$TGZ" -C "$STAGE" .
echo "deploy-frontend: upload $(du -h "$TGZ" | awk '{print $1}')"

"${SCP[@]}" "$TGZ" "${VPS_MAIN_USER}@${VPS_MAIN_HOST}:/tmp/avrag-frontend-deploy.tgz"
"${SCP[@]}" "$ROOT/deploy/systemd/avrag-web-server.service" \
  "${VPS_MAIN_USER}@${VPS_MAIN_HOST}:/tmp/avrag-web-server.service"

"${SSH[@]}" bash -s <<REMOTE
set -euo pipefail
REMOTE_DIR="$REMOTE_DIR"
RELEASE_ID="$RELEASE_ID"
BUILT_AT="$BUILT_AT"
REV="$REV"

# Port 3001 is single-tenant: the retired Next.js unit must release it
# before web-server binds.
systemctl stop avrag-frontend.service 2>/dev/null || true
systemctl disable avrag-frontend.service 2>/dev/null || true

rm -rf "\$REMOTE_DIR"
mkdir -p "\$REMOTE_DIR"
tar xzf /tmp/avrag-frontend-deploy.tgz -C "\$REMOTE_DIR"
install -m 644 /tmp/avrag-web-server.service /etc/systemd/system/avrag-web-server.service
systemctl daemon-reload
systemctl enable avrag-web-server.service
if [[ "$NO_RESTART" != "1" ]]; then
  systemctl restart avrag-web-server.service
  sleep 2
  systemctl is-active avrag-web-server.service
fi

# DEPLOYED.txt append/update frontend line
META=/opt/avrag-rs/DEPLOYED.txt
{
  echo "frontend_rev=\$REV"
  echo "frontend_release_id=\$RELEASE_ID"
  echo "frontend_runtime=leptos-ssr"
  echo "frontend_built_at=\$BUILT_AT"
  echo "frontend_deployed_at=\$(date -u +%Y-%m-%dT%H:%M:%SZ)"
} >> "\$META"
# Keep last 40 lines
tail -n 40 "\$META" > "\$META.tmp" && mv "\$META.tmp" "\$META"

curl -sS -m 8 -o /dev/null -w "local_fe:%{http_code}\\n" http://127.0.0.1:3001/healthz || true
curl -sS -m 8 -o /dev/null -w "local_fe_root:%{http_code}\\n" http://127.0.0.1:3001/ || true
# ADR-0013：退役入口必须是服务端 301（不是 SSR 200 空壳，也不是 404）。
curl -sS -m 8 -o /dev/null -w "pub_desktop:%{http_code}:%{redirect_url}\\n" https://app.contextlm.top/desktop || true
curl -sS -m 8 -o /dev/null -w "pub_en_desktop:%{http_code}:%{redirect_url}\\n" https://app.contextlm.top/en/desktop || true
curl -sS -m 8 -o /dev/null -w "pub_login:%{http_code}\\n" https://app.contextlm.top/login || true
test -f "\$REMOTE_DIR/web-server"
test -f "\$REMOTE_DIR/DEPLOY_META.json"
test -d "\$REMOTE_DIR/site/pkg"
echo "deploy-frontend: remote OK"
REMOTE

rm -f "$TGZ"
echo "deploy-frontend: done rev=${RELEASE_ID}"
