#!/usr/bin/env bash
# Build & publish public satellite sites to VPS (artifacts only).
# Sites live outside this monorepo; paths default to sibling dirs under $HOME.
#
# Usage:
#   bash scripts/deploy-public-sites.sh              # all: landing why canju
#   bash scripts/deploy-public-sites.sh landing why  # subset
#   bash scripts/deploy-public-sites.sh roguechess   # versioned static site (atomic symlink swap)
#   SITES=landing,canju bash scripts/deploy-public-sites.sh
#   CHINA_ECONOMY_DIR=/path/to/prototype bash scripts/deploy-public-sites.sh china-economy
#
# Env (optional, avrag-rs/.env or shell):
#   LANDING_DIR  default $HOME/context-os-landing
#   WHY_DIR      default $HOME/whyiamright
#   CCHESS_DIR   default $HOME/cchess
#   CHINA_ECONOMY_DIR default $HOME/china-economic-futures (static dist; blog subpath)
#   ROGUECHESS_DIR default $HOME/rougechess (clean worktree; dist static site)
#   SKIP_BUILD=1 use existing build outputs (roguechess still runs release:verify)
#   WHY_API=0    skip why-api binary (frontend only)
#   CANJU_SERVER=1 also rebuild/upload cchess server binary (default off)
#   APPLY_NGINX=1 rsync deploy/nginx/*.conf (NGINX_CONFS list) + reload
#   ONLY_NGINX=1 APPLY_NGINX=1 NGINX_CONFS=app-contextlm.conf — sync only that conf
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
ENV_FILE="$ROOT/avrag-rs/.env"

die() { echo "deploy-public-sites: $*" >&2; exit 1; }
log() { echo "deploy-public-sites: $*"; }

if [[ -f "$ENV_FILE" ]]; then
  set -a
  # shellcheck disable=SC1090
  source "$ENV_FILE"
  set +a
fi

: "${VPS_MAIN_HOST:?set VPS_MAIN_HOST in avrag-rs/.env}"
: "${VPS_MAIN_USER:?set VPS_MAIN_USER}"
: "${VPS_MAIN_PASSWORD:?set VPS_MAIN_PASSWORD}"

LANDING_DIR="${LANDING_DIR:-$HOME/context-os-landing}"
WHY_DIR="${WHY_DIR:-$HOME/whyiamright}"
CCHESS_DIR="${CCHESS_DIR:-$HOME/cchess}"
CHINA_ECONOMY_DIR="${CHINA_ECONOMY_DIR:-$HOME/china-economic-futures}"
ROGUECHESS_DIR="${ROGUECHESS_DIR:-$HOME/rougechess}"
SKIP_BUILD="${SKIP_BUILD:-0}"
WHY_API="${WHY_API:-1}"
CANJU_SERVER="${CANJU_SERVER:-0}"
APPLY_NGINX="${APPLY_NGINX:-0}"

SSH=(sshpass -p "$VPS_MAIN_PASSWORD" ssh -o StrictHostKeyChecking=no "${VPS_MAIN_USER}@${VPS_MAIN_HOST}")
SCP=(sshpass -p "$VPS_MAIN_PASSWORD" scp -o StrictHostKeyChecking=no)
RSYNC=(sshpass -p "$VPS_MAIN_PASSWORD" rsync -az --delete -e "ssh -o StrictHostKeyChecking=no")

cd "$ROOT"
MONO_REV="$(git rev-parse --short HEAD 2>/dev/null || echo unknown)"
DIRTY=""
if ! git diff --quiet 2>/dev/null || ! git diff --cached --quiet 2>/dev/null; then
  DIRTY="+dirty"
fi
RELEASE_ID="${MONO_REV}${DIRTY}"
BUILT_AT="$(date -u +%Y-%m-%dT%H:%M:%SZ)"

# Resolve site list
if [[ $# -gt 0 ]]; then
  SITES=("$@")
elif [[ -n "${SITES:-}" ]]; then
  IFS=',' read -r -a SITES <<< "$SITES"
else
  SITES=(landing why canju)
fi

# Nginx confs synced by APPLY_NGINX=1 (override with NGINX_CONFS="a.conf …").
# app-contextlm.conf is script-managed like the others — edit the repo file,
# never the live one by hand.
NGINX_CONFS="${NGINX_CONFS:-00-logging.conf app-contextlm.conf canju.conf context-os-landing.conf whyiamright.conf elo.contextlm.top.conf sparklist.conf ghost.conf jev-relay.conf pricer.contextlm.top.conf}"
# ONLY_NGINX=1: skip all site deploys, just sync nginx confs (with APPLY_NGINX=1).
if [[ "${ONLY_NGINX:-0}" == "1" ]]; then
  SITES=()
fi

site_rev() {
  local dir="$1"
  if [[ -d "$dir/.git" ]]; then
    git -C "$dir" rev-parse --short HEAD 2>/dev/null || echo unknown
  else
    echo nagit
  fi
}

npm_or_pnpm_build() {
  local dir="$1"
  (
    cd "$dir"
    export NEXT_TELEMETRY_DISABLED=1
    if [[ -f pnpm-lock.yaml ]] && command -v pnpm >/dev/null 2>&1; then
      pnpm install --frozen-lockfile 2>/dev/null || pnpm install
      pnpm build
    elif [[ -f package-lock.json ]]; then
      npm ci 2>/dev/null || npm install
      npm run build
    else
      npm install
      npm run build
    fi
  )
}

append_deployed() {
  local lines="$1"
  "${SSH[@]}" bash -s <<REMOTE
set -euo pipefail
META=/opt/avrag-rs/DEPLOYED.txt
mkdir -p /opt/avrag-rs
{
$lines
} >> "\$META"
tail -n 60 "\$META" > "\$META.tmp" && mv "\$META.tmp" "\$META"
REMOTE
}

# ---------- landing (static Next export → /var/www/context-os-landing) ----------
deploy_landing() {
  log "=== landing ==="
  [[ -d "$LANDING_DIR" ]] || die "LANDING_DIR missing: $LANDING_DIR"
  local srev
  srev="$(site_rev "$LANDING_DIR")"
  if [[ "$SKIP_BUILD" != "1" ]]; then
    log "building landing (static export)…"
    npm_or_pnpm_build "$LANDING_DIR"
  fi
  local dist="$LANDING_DIR/dist"
  [[ -f "$dist/index.html" ]] || die "landing dist missing index.html (run build)"

  "${SSH[@]}" "mkdir -p /var/www/context-os-landing"
  "${RSYNC[@]}" "$dist/" "${VPS_MAIN_USER}@${VPS_MAIN_HOST}:/var/www/context-os-landing/"
  "${SSH[@]}" "chmod -R a+rX /var/www/context-os-landing"

  cat > /tmp/landing-DEPLOY_META.json <<EOF
{"component":"landing","site_rev":"$srev","mono_rev":"$MONO_REV","release_id":"$RELEASE_ID","built_at":"$BUILT_AT"}
EOF
  "${SCP[@]}" /tmp/landing-DEPLOY_META.json \
    "${VPS_MAIN_USER}@${VPS_MAIN_HOST}:/var/www/context-os-landing/DEPLOY_META.json"

  append_deployed "  echo \"landing_site_rev=$srev\"
  echo \"landing_mono_rev=$MONO_REV\"
  echo \"landing_release_id=$RELEASE_ID\"
  echo \"landing_deployed_at=\$(date -u +%Y-%m-%dT%H:%M:%SZ)\""

  local code
  code="$("${SSH[@]}" 'curl -sS -m 8 -o /dev/null -w "%{http_code}" https://contextlm.top/ || true')"
  log "landing pub_home:$code"
  [[ "$code" == "200" ]] || log "warn: landing HTTP $code (check CF/DNS)"
}

# ---------- why (standalone FE + optional Go API) ----------
deploy_why() {
  log "=== why ==="
  [[ -d "$WHY_DIR" ]] || die "WHY_DIR missing: $WHY_DIR"
  local srev fe_dir be_dir
  srev="$(site_rev "$WHY_DIR")"
  fe_dir="$WHY_DIR/frontend"
  be_dir="$WHY_DIR/backend"
  [[ -d "$fe_dir" ]] || die "why frontend missing: $fe_dir"

  if [[ "$SKIP_BUILD" != "1" ]]; then
    log "building why frontend (standalone)…"
    npm_or_pnpm_build "$fe_dir"
  fi

  local stage
  stage="$(mktemp -d /tmp/why-fe-deploy.XXXXXX)"
  # Flatten standalone so server.js is at frontend root (matches deploy/systemd/why-frontend.service)
  local server_src standalone_root
  if [[ -f "$fe_dir/.next/standalone/server.js" ]]; then
    standalone_root="$fe_dir/.next/standalone"
  else
    server_src="$(find "$fe_dir/.next/standalone" -name server.js 2>/dev/null | grep -v node_modules | head -1 || true)"
    [[ -n "$server_src" ]] || die "why standalone server.js not found — build first"
    standalone_root="$(dirname "$server_src")"
  fi
  cp -a "$standalone_root"/. "$stage/"
  mkdir -p "$stage/.next"
  [[ -d "$fe_dir/.next/static" ]] && cp -a "$fe_dir/.next/static" "$stage/.next/static"
  [[ -d "$fe_dir/public" ]] && cp -a "$fe_dir/public" "$stage/public"
  [[ -f "$stage/server.js" ]] || die "why packaged tree missing server.js"

  local tgz="/tmp/why-frontend-${RELEASE_ID//\//-}.tgz"
  tar czf "$tgz" -C "$stage" .
  rm -rf "$stage"

  "${SCP[@]}" "$tgz" "${VPS_MAIN_USER}@${VPS_MAIN_HOST}:/tmp/why-frontend-deploy.tgz"
  "${SCP[@]}" "$ROOT/deploy/systemd/why-frontend.service" \
    "${VPS_MAIN_USER}@${VPS_MAIN_HOST}:/tmp/why-frontend.service"
  "${SCP[@]}" "$ROOT/deploy/systemd/why-api.service" \
    "${VPS_MAIN_USER}@${VPS_MAIN_HOST}:/tmp/why-api.service"

  if [[ "$WHY_API" == "1" ]]; then
    local api_bin="$be_dir/why-api"
    if [[ "$SKIP_BUILD" != "1" ]]; then
      log "building why-api (go)…"
      (
        cd "$be_dir"
        go build -o why-api ./cmd/api 2>/dev/null || go build -o why-api .
      )
    fi
    [[ -x "$api_bin" ]] || die "missing $api_bin"
    "${SCP[@]}" "$api_bin" "${VPS_MAIN_USER}@${VPS_MAIN_HOST}:/tmp/why-api.bin"
  fi

  "${SSH[@]}" bash -s <<REMOTE
set -euo pipefail
systemctl stop why-frontend.service 2>/dev/null || true
rm -rf /opt/whyiamright/frontend
mkdir -p /opt/whyiamright/frontend /opt/whyiamright/bin
tar xzf /tmp/why-frontend-deploy.tgz -C /opt/whyiamright/frontend
test -f /opt/whyiamright/frontend/server.js

if [[ -f /tmp/why-api.bin ]]; then
  install -m 755 /tmp/why-api.bin /opt/whyiamright/bin/why-api
fi

install -m 644 /tmp/why-frontend.service /etc/systemd/system/why-frontend.service
install -m 644 /tmp/why-api.service /etc/systemd/system/why-api.service
# Ensure PORT=8082 in env file (cchess owns 8080)
if [[ -f /opt/whyiamright/why-backend.env ]]; then
  if grep -q '^PORT=' /opt/whyiamright/why-backend.env; then
    sed -i 's/^PORT=.*/PORT=8082/' /opt/whyiamright/why-backend.env
  else
    echo 'PORT=8082' >> /opt/whyiamright/why-backend.env
  fi
fi
systemctl daemon-reload
systemctl enable why-api.service why-frontend.service
systemctl restart why-api.service
systemctl restart why-frontend.service
sleep 2
systemctl is-active why-api.service
systemctl is-active why-frontend.service
curl -sS -m 8 -o /dev/null -w "why_fe:%{http_code}\\n" http://127.0.0.1:3004/ || true
curl -sS -m 8 -o /dev/null -w "why_api:%{http_code}\\n" http://127.0.0.1:8082/health 2>/dev/null || \
  curl -sS -m 8 -o /dev/null -w "why_api:%{http_code}\\n" http://127.0.0.1:8082/ || true
REMOTE

  rm -f "$tgz" /tmp/landing-DEPLOY_META.json 2>/dev/null || true

  append_deployed "  echo \"why_site_rev=$srev\"
  echo \"why_mono_rev=$MONO_REV\"
  echo \"why_release_id=$RELEASE_ID\"
  echo \"why_deployed_at=\$(date -u +%Y-%m-%dT%H:%M:%SZ)\""

  local code
  code="$("${SSH[@]}" 'curl -sS -m 8 -o /dev/null -w "%{http_code}" https://whyimright.contextlm.top/ || true')"
  log "why pub_home:$code"
}

# ---------- canju (vite static + optional cchess server) ----------
deploy_canju() {
  log "=== canju ==="
  [[ -d "$CCHESS_DIR" ]] || die "CCHESS_DIR missing: $CCHESS_DIR"
  local srev fe_dir
  srev="$(site_rev "$CCHESS_DIR")"
  fe_dir="$CCHESS_DIR/frontend"
  [[ -d "$fe_dir" ]] || die "cchess frontend missing: $fe_dir"

  if [[ "$SKIP_BUILD" != "1" ]]; then
    log "building canju frontend…"
    npm_or_pnpm_build "$fe_dir"
  fi
  [[ -f "$fe_dir/dist/index.html" ]] || die "canju dist missing index.html"

  "${SSH[@]}" "mkdir -p /var/www/canju"
  "${RSYNC[@]}" "$fe_dir/dist/" "${VPS_MAIN_USER}@${VPS_MAIN_HOST}:/var/www/canju/"
  "${SSH[@]}" "chmod -R a+rX /var/www/canju"

  if [[ "$CANJU_SERVER" == "1" ]]; then
    log "building cchess server (cmake)…"
    if [[ "$SKIP_BUILD" != "1" ]]; then
      (
        cd "$CCHESS_DIR"
        cmake -S . -B build -G Ninja -DCMAKE_BUILD_TYPE=Release
        cmake --build build --target server
      )
    fi
    local srv="$CCHESS_DIR/build/backend/server"
    [[ -x "$srv" ]] || srv="$CCHESS_DIR/build/server"
    [[ -x "$srv" ]] || die "cchess server binary not found"
    "${SCP[@]}" "$srv" "${VPS_MAIN_USER}@${VPS_MAIN_HOST}:/tmp/cchess-server.bin"
    if [[ -f "$CCHESS_DIR/deploy/cchess.service" ]]; then
      "${SCP[@]}" "$CCHESS_DIR/deploy/cchess.service" \
        "${VPS_MAIN_USER}@${VPS_MAIN_HOST}:/tmp/cchess.service"
    fi
    "${SSH[@]}" bash -s <<'REMOTE'
set -euo pipefail
mkdir -p /opt/cchess
install -m 755 /tmp/cchess-server.bin /opt/cchess/server
if [[ -f /tmp/cchess.service ]]; then
  install -m 644 /tmp/cchess.service /etc/systemd/system/cchess.service
  systemctl daemon-reload
  systemctl enable cchess.service
  systemctl restart cchess.service || true
fi
# if not under systemd, leave existing process alone
REMOTE
  fi

  append_deployed "  echo \"canju_site_rev=$srev\"
  echo \"canju_mono_rev=$MONO_REV\"
  echo \"canju_release_id=$RELEASE_ID\"
  echo \"canju_deployed_at=\$(date -u +%Y-%m-%dT%H:%M:%SZ)\""

  local code
  code="$("${SSH[@]}" 'curl -sS -m 8 -o /dev/null -w "%{http_code}" https://canju.contextlm.top/ || true')"
  log "canju pub_home:$code"
}

# ---------- China economic scenarios (static subpath on the Ghost domain) ----------
deploy_china_economy() {
  log "=== china-economy: https://blog.contextlm.top/china-economy/ ==="
  local dir="$CHINA_ECONOMY_DIR" dist srev deploy_id bundle remote_stage
  dist="$dir/dist"
  [[ -f "$dist/index.html" && -f "$dist/model.js" ]] || die "missing China prototype dist: $dist"
  [[ -z "$(find "$dist" -mindepth 1 \( -type l -o -name '.*' \) -print -quit)" ]] ||
    die "static output must not contain symlinks or hidden files"
  srev="$(site_rev "$dir")"
  deploy_id="$(date -u +%Y%m%dT%H%M%S)-$srev"
  [[ "$deploy_id" =~ ^[A-Za-z0-9._-]+$ ]] || die "invalid release identifier"
  bundle="$(mktemp /tmp/china-economy.XXXXXX.tgz)"
  remote_stage="/tmp/china-economy-$deploy_id"
  tar czf "$bundle" -C "$dist" .

  "${SSH[@]}" "umask 077; mkdir '$remote_stage'"
  "${SCP[@]}" "$bundle" "${VPS_MAIN_USER}@${VPS_MAIN_HOST}:$remote_stage/site.tgz"
  "${SCP[@]}" "$ROOT/deploy/nginx/ghost.conf" "${VPS_MAIN_USER}@${VPS_MAIN_HOST}:$remote_stage/ghost.conf"
  rm -f "$bundle"

  "${SSH[@]}" bash -s -- "$deploy_id" <<'REMOTE'
set -euo pipefail
id="$1"
[[ "$id" =~ ^[A-Za-z0-9._-]+$ ]]
stage="/tmp/china-economy-$id"
release="/var/www/blog-static/releases/china-economy/$id"
live="/var/www/blog-static/china-economy"
next="/var/www/blog-static/.china-economy-$id"
conf="/etc/nginx/conf.d/ghost.conf"

systemctl is-active --quiet nginx
nginx -t
if [[ -e "$live" && ! -L "$live" ]]; then
  echo "Refusing to replace an existing non-symlink static directory" >&2
  exit 1
fi
# Only this marked route may differ; preserve any independently changed blog config.
python3 - "$conf" "$stage/ghost.conf" <<'PY'
import pathlib, re, sys
def without_route(path):
    text = pathlib.Path(path).read_text()
    return re.sub(r"    # BEGIN china-economy\n.*?    # END china-economy\n\n", "", text, flags=re.S)
if without_route(sys.argv[1]) != without_route(sys.argv[2]):
    raise SystemExit("Blog nginx config drift: reconcile the live config before deploying")
PY
curl -fsS --max-time 10 --resolve blog.contextlm.top:443:127.0.0.1 https://blog.contextlm.top/ -o /dev/null
mkdir -p /var/www/blog-static/releases/china-economy
mkdir "$release"
tar xzf "$stage/site.tgz" -C "$release" --no-same-owner --no-same-permissions
test -f "$release/index.html"
test -f "$release/model.js"
chmod -R a+rX "$release"
cp -p "$conf" "$stage/ghost.before.conf"
old_target="$(readlink "$live" || true)"

rollback() {
  local status="$?"
  trap - EXIT
  if [[ "$status" != 0 ]]; then
    echo "China deployment failed; restoring blog config and previous static release" >&2
    cp -p "$stage/ghost.before.conf" "$conf"
    if [[ -n "$old_target" ]]; then
      ln -s "$old_target" "$next-rollback"
      mv -Tf "$next-rollback" "$live"
    elif [[ -L "$live" ]]; then
      rm -f "$live"
    fi
    nginx -t && systemctl reload nginx
  fi
  exit "$status"
}
trap rollback EXIT
ln -s "$release" "$next"
mv -Tf "$next" "$live"
install -m 644 "$stage/ghost.conf" "$conf"
nginx -t
systemctl reload nginx

origin() {
  curl -fsS --retry 3 --retry-delay 1 --retry-all-errors --max-time 10 \
    --resolve blog.contextlm.top:443:127.0.0.1 "https://blog.contextlm.top$1"
}
origin /china-economy/ > "$stage/served-index.html"
grep -q '中国经济的' "$stage/served-index.html"
for asset in app.js config.js model.js graphics.js story.js styles.css narrative.css methodology.html favicon.svg; do
  origin "/china-economy/$asset" > "$stage/served-asset"
  cmp "$stage/served-asset" "$release/$asset"
done
for route in / /rss/; do
  origin "$route" > /dev/null
done
[[ "$(curl -sS --max-time 10 --resolve blog.contextlm.top:443:127.0.0.1 -o /dev/null -w '%{http_code}' https://blog.contextlm.top/china-economy)" == 301 ]]
[[ "$(curl -sS --max-time 10 --resolve blog.contextlm.top:443:127.0.0.1 -o /dev/null -w '%{http_code}' https://blog.contextlm.top/china-economy/not-a-real-asset.js)" == 404 ]]
systemctl is-active --quiet nginx
trap - EXIT
printf 'china_release=%s\nblog_home=200\nblog_rss=200\nchina_origin=200\nchina_assets=byte-identical\n' "$release"
REMOTE

  append_deployed "  echo \"china_economy_site_rev=$srev\"
  echo \"china_economy_mono_rev=$MONO_REV\"
  echo \"china_economy_release=$deploy_id\"
  echo \"china_economy_deployed_at=\$(date -u +%Y-%m-%dT%H:%M:%SZ)\""
  log "china-economy published; prior release and nginx backup retained"
}

# ---------- roguechess (vite static → versioned store + atomic live symlink) ----------
deploy_roguechess() {
  log "=== roguechess: https://app.contextlm.top/releases/desktop/roguechess/ ==="
  local dir="$ROGUECHESS_DIR" dist sha bundle deploy_id remote_stage entries dirty found
  [[ -d "$dir" ]] || die "ROGUECHESS_DIR missing: $dir"
  git -C "$dir" rev-parse --is-inside-work-tree >/dev/null 2>&1 ||
    die "ROGUECHESS_DIR is not a git worktree: $dir"
  dirty="$(git -C "$dir" status --porcelain)" || die "cannot read roguechess git status"
  [[ -z "$dirty" ]] ||
    die "roguechess worktree is dirty (including untracked files); commit or stash before release"
  sha="$(git -C "$dir" rev-parse HEAD)"
  [[ "$sha" =~ ^[0-9a-f]{40}$ ]] || die "unexpected roguechess HEAD: $sha"

  if [[ "$SKIP_BUILD" != "1" ]]; then
    log "building roguechess with GIT_SHA=$sha"
    ( cd "$dir" && GIT_SHA="$sha" npm run build )
  else
    log "SKIP_BUILD=1: reusing $dir/dist"
  fi
  ( cd "$dir" && npm run release:verify )

  dist="$dir/dist"
  [[ -f "$dist/index.html" ]] || die "roguechess dist missing index.html"
  [[ -f "$dist/build-manifest.json" ]] || die "roguechess dist missing build-manifest.json"
  node - "$dist/build-manifest.json" "$sha" <<'NODE'
const fs = require("node:fs");
const [manifestPath, sha] = process.argv.slice(2);
const manifest = JSON.parse(fs.readFileSync(manifestPath, "utf8"));
if (manifest.gitSha !== sha) {
  console.error(`roguechess: dist gitSha ${String(manifest.gitSha)} != HEAD ${sha}`);
  process.exit(1);
}
const files = Array.isArray(manifest.files) ? manifest.files : [];
if (!files.some((entry) => entry && entry.file === "index.html")) {
  console.error("roguechess: dist manifest does not list index.html");
  process.exit(1);
}
NODE

  # Plain static bundle only: no symlinks, secrets, node_modules, or engine binaries.
  found="$(find "$dist" -mindepth 1 \( -type l -o -name node_modules -o -name .git \
      -o -name '.env' -o -name '.env.*' -o -iname '*.nnue' -o -iname 'pikafish' \
      -o -iname 'pikafish.exe' -o -iname '*.pem' -o -iname '*.key' -o -iname '*.p12' \
      -o -iname '*.pfx' -o -iname 'id_rsa*' \) -print -quit)" || die "cannot scan roguechess dist"
  [[ -z "$found" ]] || die "roguechess dist contains a symlink, secret, or engine artifact: $found"

  deploy_id="$(date -u +%Y%m%dT%H%M%S)-${sha:0:12}"
  [[ "$deploy_id" =~ ^[0-9]{8}T[0-9]{6}-[0-9a-f]{12}$ ]] || die "invalid release id: $deploy_id"
  bundle="$(mktemp /tmp/roguechess-dist.XXXXXX.tgz)"
  tar czf "$bundle" -C "$dist" .
  entries="$(tar tzf "$bundle")"
  if [[ -z "$entries" ]]; then
    rm -f "$bundle"
    die "empty roguechess bundle"
  fi
  if grep -Eq '(^/|(^|/)\.\.(/|$)|(^|/)node_modules(/|$)|(^|/)\.env(\.|/|$))' <<<"$entries"; then
    rm -f "$bundle"
    die "refusing unsafe paths in roguechess bundle"
  fi
  remote_stage="/tmp/roguechess-deploy-$deploy_id"
  "${SSH[@]}" "umask 077; mkdir '$remote_stage'"
  if ! "${SCP[@]}" "$bundle" "${VPS_MAIN_USER}@${VPS_MAIN_HOST}:$remote_stage/site.tgz"; then
    rm -f "$bundle"
    die "failed to upload roguechess bundle"
  fi
  rm -f "$bundle"

  "${SSH[@]}" bash -s -- "$deploy_id" "$sha" <<'ROGUECHESS_REMOTE'
set -euo pipefail
id="$1"
expected_sha="$2"
[[ "$id" =~ ^[0-9]{8}T[0-9]{6}-[0-9a-f]{12}$ ]] || { echo "invalid release id: $id" >&2; exit 1; }
[[ "$expected_sha" =~ ^[0-9a-f]{40}$ ]] || { echo "invalid git sha" >&2; exit 1; }
umask 022

stage="/tmp/roguechess-deploy-$id"
live="/var/www/releases/desktop/roguechess"
live_parent="$(dirname "$live")"
store="/var/www/releases/roguechess-releases"
release="$store/$id"
next="$live_parent/.roguechess-next-$id"
stage_tree="$store/.staging-$id"
prev_plain="$store/$id.prev"
meta="$store/$id.meta.json"
probe="$store/.exchange-probe-$id"
exchanged=0

log() { printf 'roguechess: %s\n' "$*"; }
die() { printf 'roguechess: %s\n' "$*" >&2; exit 1; }

rename_exchange() {
python3 - "$1" "$2" <<'PY'
import ctypes
import errno
import os
import platform
import sys

left, right = sys.argv[1], sys.argv[2]
libc = ctypes.CDLL(None, use_errno=True)
AT_FDCWD = -100
RENAME_EXCHANGE = 2

def exchange():
    fn = getattr(libc, "renameat2", None)
    if fn is not None:
        fn.argtypes = [ctypes.c_int, ctypes.c_char_p, ctypes.c_int, ctypes.c_char_p, ctypes.c_uint]
        fn.restype = ctypes.c_int
        return fn(AT_FDCWD, os.fsencode(left), AT_FDCWD, os.fsencode(right), RENAME_EXCHANGE)
    syscalls = {
        "x86_64": 316,
        "aarch64": 276,
        "riscv64": 276,
        "armv7l": 382,
        "armv6l": 382,
        "i686": 353,
        "ppc64le": 357,
        "s390x": 347,
    }
    nr = syscalls.get(platform.machine())
    if nr is None:
        raise OSError(errno.ENOSYS, f"renameat2 syscall number unknown for {platform.machine()}")
    libc.syscall.restype = ctypes.c_long
    return libc.syscall(
        ctypes.c_long(nr),
        ctypes.c_long(AT_FDCWD),
        ctypes.c_char_p(os.fsencode(left)),
        ctypes.c_long(AT_FDCWD),
        ctypes.c_char_p(os.fsencode(right)),
        ctypes.c_long(RENAME_EXCHANGE),
    )

try:
    rc = exchange()
except OSError as exc:
    raise SystemExit(f"renameat2(RENAME_EXCHANGE) unavailable: {exc}")
if rc != 0:
    err = ctypes.get_errno()
    raise SystemExit(f"renameat2(RENAME_EXCHANGE) {left} <-> {right} failed: {os.strerror(err)}")
PY
}

cleanup() {
  local status=$?
  trap - EXIT
  if [[ "$status" -ne 0 ]]; then
    if [[ "$exchanged" == "1" ]]; then
      printf 'roguechess: activation failed; restoring previous live\n' >&2
      if rename_exchange "$next" "$live"; then
        rm -f "$next"
        printf 'roguechess: previous live restored\n' >&2
      else
        printf 'roguechess: CRITICAL: failed to restore previous live (live=%s next=%s)\n' \
          "$live" "$next" >&2
      fi
    elif [[ -L "$next" ]]; then
      rm -f "$next"
    fi
    rm -f "$meta" "${meta}.tmp"
    rm -rf "$stage_tree" "$probe" "$stage"
  fi
  exit "$status"
}
trap cleanup EXIT

systemctl is-active --quiet nginx || die "nginx is not active"
nginx -t >/dev/null 2>&1 || die "nginx -t failed; refusing to activate"
[[ -d "$stage" && -f "$stage/site.tgz" ]] || die "upload staging missing: $stage/site.tgz"
[[ -d "$live" ]] || die "live path missing or dangling: $live"
old_kind=plain
old_target=""
if [[ -L "$live" ]]; then
  old_kind=symlink
  old_target="$(readlink "$live")"
fi

mkdir -p "$store" "$live_parent"

# Prove the exact plain-dir ↔ symlink exchange before touching live.
rm -rf "$probe"
mkdir -p "$probe/live"
printf 'old\n' > "$probe/live/marker"
ln -s "$store" "$probe/next"
rename_exchange "$probe/next" "$probe/live" || die "RENAME_EXCHANGE probe failed"
[[ -L "$probe/live" && -d "$probe/next" && ! -L "$probe/next" ]] ||
  die "RENAME_EXCHANGE probe did not swap entries"
[[ "$(cat "$probe/next/marker")" == "old" ]] || die "RENAME_EXCHANGE probe lost entry content"
rename_exchange "$probe/next" "$probe/live" || die "RENAME_EXCHANGE reverse probe failed"
[[ -d "$probe/live" && ! -L "$probe/live" && -L "$probe/next" ]] ||
  die "RENAME_EXCHANGE reverse probe did not restore entries"
rm -rf "$probe"

# The previous manifest is the rollback contract: parse it and prove every
# listed file still exists before the live entry is touched.
old_manifest="$live/build-manifest.json"
[[ -f "$old_manifest" ]] || die "previous live has no build-manifest.json; cannot prove rollback"
python3 - "$live" "$old_manifest" <<'PY'
import json
import os
import re
import sys

live, manifest_path = sys.argv[1], sys.argv[2]
try:
    with open(manifest_path, encoding="utf-8") as handle:
        manifest = json.load(handle)
except (OSError, ValueError) as exc:
    raise SystemExit(f"previous manifest unreadable: {exc}")
files = manifest.get("files")
if not isinstance(files, list) or not files:
    raise SystemExit("previous manifest lists no files")
safe = re.compile(r"^[A-Za-z0-9._/-]+$")
names = []
for entry in files:
    name = entry.get("file") if isinstance(entry, dict) else None
    if not isinstance(name, str) or not safe.fullmatch(name):
        raise SystemExit(f"previous manifest has unsafe path: {name!r}")
    if any(part in ("", ".", "..") for part in name.split("/")):
        raise SystemExit(f"previous manifest has unsafe path: {name!r}")
    if not os.path.isfile(os.path.join(live, name)):
        raise SystemExit(f"previous manifest file missing: {name}")
    names.append(name)
if "index.html" not in names:
    raise SystemExit("previous manifest lacks index.html")
print(f"previous_manifest_files={len(names)}")
PY

[[ ! -e "$release" && ! -L "$release" ]] || die "release already exists: $release"
rm -rf "$stage_tree"
mkdir "$stage_tree"
tar xzf "$stage/site.tgz" -C "$stage_tree" --no-same-owner --no-same-permissions
[[ -f "$stage_tree/index.html" && -f "$stage_tree/build-manifest.json" ]] ||
  die "extracted release is incomplete"
mv "$stage_tree" "$release"
chmod -R a+rX "$release"

# Validate the uploaded tree against its own manifest and HEAD before activation.
python3 - "$release" "$expected_sha" "$stage/sums" <<'PY'
import hashlib
import json
import os
import re
import sys

release, expected_sha, sums_out = sys.argv[1], sys.argv[2], sys.argv[3]
try:
    with open(os.path.join(release, "build-manifest.json"), encoding="utf-8") as handle:
        manifest = json.load(handle)
except (OSError, ValueError) as exc:
    raise SystemExit(f"new manifest unreadable: {exc}")
if manifest.get("gitSha") != expected_sha:
    raise SystemExit(f"new manifest gitSha {manifest.get('gitSha')!r} != {expected_sha}")
files = manifest.get("files")
if not isinstance(files, list) or not files:
    raise SystemExit("new manifest lists no files")
safe = re.compile(r"^[A-Za-z0-9._/-]+$")
declared = {}
for entry in files:
    name = entry.get("file") if isinstance(entry, dict) else None
    digest = entry.get("sha256") if isinstance(entry, dict) else None
    if not isinstance(name, str) or not safe.fullmatch(name):
        raise SystemExit(f"new manifest has unsafe path: {name!r}")
    if any(part in ("", ".", "..") for part in name.split("/")):
        raise SystemExit(f"new manifest has unsafe path: {name!r}")
    if not isinstance(digest, str) or not re.fullmatch(r"[0-9a-f]{64}", digest):
        raise SystemExit(f"new manifest has bad sha256 for {name}")
    if name in declared:
        raise SystemExit(f"new manifest repeats path: {name}")
    absolute = os.path.join(release, name)
    if not os.path.isfile(absolute):
        raise SystemExit(f"new manifest file missing: {name}")
    with open(absolute, "rb") as handle:
        actual = hashlib.sha256(handle.read()).hexdigest()
    if actual != digest:
        raise SystemExit(f"new manifest hash mismatch: {name}")
    declared[name] = digest
if "index.html" not in declared:
    raise SystemExit("new manifest lacks index.html")

actual_files = set()
for root, dirs, names in os.walk(release):
    for directory in dirs:
        if os.path.islink(os.path.join(root, directory)):
            raise SystemExit(f"release contains symlink: {directory}")
    for name in names:
        absolute = os.path.join(root, name)
        if os.path.islink(absolute):
            raise SystemExit(f"release contains symlink: {name}")
        relative = os.path.relpath(absolute, release).replace(os.sep, "/")
        if relative != "build-manifest.json":
            actual_files.add(relative)
missing = sorted(set(declared) - actual_files)
extra = sorted(actual_files - set(declared))
if missing:
    raise SystemExit(f"release missing declared files: {', '.join(missing)}")
if extra:
    raise SystemExit(f"release contains undeclared files: {', '.join(extra)}")
with open(sums_out, "w", encoding="utf-8") as handle:
    for name in sorted(declared):
        handle.write(f"{declared[name]}  {name}\n")
print(f"release_files={len(declared)}")
PY

# Keep old hashed assets fetchable for HTML cached for up to 5 minutes.
# Only add files the new release lacks; never overwrite manifest-listed files.
carried=0
if [[ -d "$live/assets" ]]; then
  mkdir -p "$release/assets"
  while IFS= read -r -d '' old_file; do
    relative="${old_file#"$live/assets"/}"
    destination="$release/assets/$relative"
    if [[ ! -e "$destination" && ! -L "$destination" ]]; then
      mkdir -p "$(dirname "$destination")"
      cp -p "$old_file" "$destination"
      carried=$((carried + 1))
    fi
  done < <(find "$live/assets" -type f -print0)
fi
chmod -R a+rX "$release"
log "cache compatibility: carried $carried previous asset(s); manifest files stay byte-identical"
(cd "$release" && sha256sum --check --quiet "$stage/sums")

ln -s "$release" "$next"
[[ -L "$next" && "$(readlink "$next")" == "$release" ]] || die "failed to stage activation symlink"
rename_exchange "$next" "$live"
exchanged=1
[[ -L "$live" && "$(readlink "$live")" == "$release" ]] || die "live is not the new release symlink"
[[ -e "$next" ]] || die "exchange lost the previous live entry"

# Cloudflare Origin CA leaf/chain is public but absent from the system trust
# store; trust it explicitly for the loopback origin check only.
origin() {
  curl -fsS --noproxy '*' --cacert /etc/nginx/ssl/contextlm.top.pem \
    --retry 3 --retry-delay 1 --retry-all-errors --max-time 20 \
    --resolve app.contextlm.top:443:127.0.0.1 "https://app.contextlm.top$1"
}

base="/releases/desktop/roguechess"
origin "$base/build-manifest.json" > "$stage/served-manifest.json"
cmp "$stage/served-manifest.json" "$release/build-manifest.json"
origin "$base/" > "$stage/served-index.html"
cmp "$stage/served-index.html" "$release/index.html"
verified=0
expected="$(wc -l < "$stage/sums")"
while IFS= read -r name; do
  origin "$base/$name" > "$stage/served-file"
  cmp "$stage/served-file" "$release/$name"
  verified=$((verified + 1))
done < <(awk '{print $2}' "$stage/sums")
[[ "$verified" -eq "$expected" ]] || die "verified $verified/$expected manifest files"
log "origin verified manifest, index, and $verified manifest file(s)"

python3 - "$meta" "$id" "$expected_sha" "$release" "$old_kind" "$old_target" \
  "$prev_plain" "$carried" "$verified" <<'PY'
import datetime
import json
import os
import sys

(meta, ident, sha, release, kind, target, prev_plain, carried, verified) = sys.argv[1:10]
payload = {
    "component": "roguechess",
    "release": ident,
    "release_path": release,
    "git_sha": sha,
    "deployed_at": datetime.datetime.now(datetime.timezone.utc)
    .replace(microsecond=0)
    .isoformat()
    .replace("+00:00", "Z"),
    "previous_live_kind": kind,
    "previous_live_target": target or None,
    "previous_plain_rollback_dir": prev_plain if kind == "plain" else None,
    "cache_compat": {
        "carried_assets": int(carried),
        "reason": "HTML may stay cached for up to 5 minutes; previous hashed assets remain fetchable from the new release.",
    },
    "verified_manifest_files": int(verified),
}
tmp = meta + ".tmp"
with open(tmp, "w", encoding="utf-8") as handle:
    json.dump(payload, handle, ensure_ascii=False, indent=2)
    handle.write("\n")
os.replace(tmp, meta)
PY
chmod 644 "$meta"

if [[ "$old_kind" == "plain" ]]; then
  [[ -d "$next" && ! -L "$next" ]] || die "previous plain live directory was not preserved"
  [[ ! -e "$prev_plain" && ! -L "$prev_plain" ]] || die "rollback path exists: $prev_plain"
  mv -T "$next" "$prev_plain"
  rollback_desc="$prev_plain"
  log "previous plain directory preserved at $prev_plain"
else
  [[ -e "$next" ]] || die "previous symlink target is missing"
  rollback_desc="${old_target:-unknown}"
  rm -f "$next"
  log "previous symlink removed; target retained at $rollback_desc"
fi
exchanged=0
trap - EXIT
rm -rf "$stage" || true
printf 'roguechess_release=%s\nroguechess_git_sha=%s\nroguechess_previous=%s\nroguechess_cache_compat_assets=%s\n' \
  "$id" "$expected_sha" "$rollback_desc" "$carried"
ROGUECHESS_REMOTE

  append_deployed "  echo \"roguechess_site_rev=${sha:0:12}\"
  echo \"roguechess_git_sha=$sha\"
  echo \"roguechess_release=$deploy_id\"
  echo \"roguechess_deployed_at=\$(date -u +%Y-%m-%dT%H:%M:%SZ)\""
  log "roguechess published; previous release retained"
}

apply_nginx_if_requested() {
  [[ "$APPLY_NGINX" == "1" ]] || return 0
  log "=== apply nginx confs from deploy/nginx ==="
  "${SSH[@]}" "mkdir -p /etc/nginx/snippets"
  if [[ -d "$ROOT/deploy/nginx/snippets" ]]; then
    "${SCP[@]}" "$ROOT/deploy/nginx/snippets/"*.conf \
      "${VPS_MAIN_USER}@${VPS_MAIN_HOST}:/etc/nginx/snippets/"
  fi
  local f
  for f in $NGINX_CONFS; do
    [[ -f "$ROOT/deploy/nginx/$f" ]] || continue
    "${SCP[@]}" "$ROOT/deploy/nginx/$f" \
      "${VPS_MAIN_USER}@${VPS_MAIN_HOST}:/tmp/$f"
    "${SSH[@]}" "install -m 644 /tmp/$f /etc/nginx/conf.d/$f"
  done
  "${SSH[@]}" 'nginx -t && systemctl reload nginx'
}

# ---------- main ----------
log "mono_rev=${RELEASE_ID} sites=${SITES[*]}"
log "LANDING_DIR=$LANDING_DIR"
log "WHY_DIR=$WHY_DIR"
log "CCHESS_DIR=$CCHESS_DIR"
log "ROGUECHESS_DIR=$ROGUECHESS_DIR"

for site in "${SITES[@]}"; do
  case "$site" in
    landing) deploy_landing ;;
    why)     deploy_why ;;
    canju)   deploy_canju ;;
    china-economy) deploy_china_economy ;;
    roguechess) deploy_roguechess ;;
    all)
      deploy_landing
      deploy_why
      deploy_canju
      ;;
    *) die "unknown site: $site (landing|why|canju|china-economy|roguechess)" ;;
  esac
done

apply_nginx_if_requested
log "done"
