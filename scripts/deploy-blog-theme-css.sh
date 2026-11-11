#!/usr/bin/env bash
# Publish the Ghost theme stylesheets (brand.css + tokens.css) to the active theme.
# Theme source: $BLOG_THEME_DIR (default $HOME/context-os-theme).
# Scope: only assets/css/brand.css and assets/css/tokens.css. Templates and the
# OG image belong to scripts/deploy-blog-seo.sh.
# Safety: prints a diff first, keeps timestamped backups, verifies checksums and
# the public URL, and restores the backups if any step after install fails.
# Usage:
#   bash scripts/deploy-blog-theme-css.sh            # diff + upload + verify
#   DRY_RUN=1 bash scripts/deploy-blog-theme-css.sh  # diff only
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
ENV_FILE="$ROOT/avrag-rs/.env"
[[ -f "$ENV_FILE" ]] && { set -a; source "$ENV_FILE"; set +a; }
: "${VPS_MAIN_HOST:?set VPS_MAIN_HOST in avrag-rs/.env}"
: "${VPS_MAIN_USER:?set VPS_MAIN_USER}"
: "${VPS_MAIN_PASSWORD:?set VPS_MAIN_PASSWORD}"

THEME_DIR="${BLOG_THEME_DIR:-$HOME/context-os-theme}"
DRY_RUN="${DRY_RUN:-0}"
FILES=(assets/css/brand.css assets/css/tokens.css)
DB=/data/ghost/content/data/ghost.db
STAMP="$(date -u +%Y%m%d-%H%M%S)"
STAGE="/tmp/blog-theme-css-$STAMP"

SSH=(sshpass -p "$VPS_MAIN_PASSWORD" ssh -o StrictHostKeyChecking=no "${VPS_MAIN_USER}@${VPS_MAIN_HOST}")
SCP=(sshpass -p "$VPS_MAIN_PASSWORD" scp -o StrictHostKeyChecking=no)

die() { echo "deploy-blog-theme-css: $*" >&2; exit 1; }

[[ -f "$THEME_DIR/default.hbs" ]] || die "theme missing: $THEME_DIR"
for f in "${FILES[@]}"; do
  [[ -f "$THEME_DIR/$f" ]] || die "missing local file: $THEME_DIR/$f"
done

ACTIVE="$("${SSH[@]}" "python3 -c \"import sqlite3;print(sqlite3.connect('$DB').execute(\\\"select value from settings where key='active_theme'\\\").fetchone()[0])\"")"
[[ "$ACTIVE" =~ ^[A-Za-z0-9._-]+$ ]] || die "unexpected active_theme: $ACTIVE"
REMOTE_THEME="/data/ghost/content/themes/$ACTIVE"
echo "=== active theme: $ACTIVE ($REMOTE_THEME)"

echo "=== diff (remote → local)"
for f in "${FILES[@]}"; do
  echo "--- $f"
  "${SSH[@]}" "cat '$REMOTE_THEME/$f' 2>/dev/null" | diff -u - "$THEME_DIR/$f" || true
done

if [[ "$DRY_RUN" == "1" ]]; then
  echo "=== dry run: no changes uploaded"
  exit 0
fi

rollback() {
  echo "!! rolling back theme stylesheets" >&2
  "${SSH[@]}" "set -e; for f in ${FILES[*]}; do
    if [ -f '$REMOTE_THEME/'\$f.bak-$STAMP ]; then mv -f '$REMOTE_THEME/'\$f.bak-$STAMP '$REMOTE_THEME/'\$f; fi
  done" || true
}

echo "=== stage"
"${SSH[@]}" "mkdir -p '$STAGE'"

# Cloudflare caches /assets/css/tokens.css for a year; brand.css imports it without
# a version, so the import must carry the tokens hash or the stale object wins.
TOKENS_TAG="$(sha256sum "$THEME_DIR/assets/css/tokens.css" | cut -c1-8)"
STAGED_BRAND="$(mktemp /tmp/blog-brand.XXXXXX.css)"
sed -E "s|@import url\(\"tokens\.css[^\"]*\"\);|@import url(\"tokens.css?v=$TOKENS_TAG\");|" \
  "$THEME_DIR/assets/css/brand.css" > "$STAGED_BRAND"
grep -q "tokens.css?v=$TOKENS_TAG" "$STAGED_BRAND" || die "failed to version the tokens import"

"${SCP[@]}" "$STAGED_BRAND" "$VPS_MAIN_USER@$VPS_MAIN_HOST:$STAGE/brand.css"
"${SCP[@]}" "$THEME_DIR/assets/css/tokens.css" "$VPS_MAIN_USER@$VPS_MAIN_HOST:$STAGE/tokens.css"

echo "=== checksum (upload)"
for f in "${FILES[@]}"; do
  if [[ "$(basename "$f")" == "brand.css" ]]; then local_path="$STAGED_BRAND"; else local_path="$THEME_DIR/$f"; fi
  local_sum="$(sha256sum "$local_path" | cut -d' ' -f1)"
  remote_sum="$("${SSH[@]}" "sha256sum '$STAGE/$(basename "$f")'" | cut -d' ' -f1)"
  [[ "$local_sum" == "$remote_sum" ]] || die "upload checksum mismatch: $f"
done

echo "=== install with backups"
if ! "${SSH[@]}" "set -e
  mkdir -p '$REMOTE_THEME/assets/css'
  for f in ${FILES[*]}; do
    base=\$(basename \$f)
    if [ -f '$REMOTE_THEME/'\$f ]; then cp -p '$REMOTE_THEME/'\$f '$REMOTE_THEME/'\$f.bak-$STAMP; fi
    install -m 644 '$STAGE/'\$base '$REMOTE_THEME/'\$f
  done"; then
  rollback
  die "install failed"
fi

echo "=== verify installed checksums"
for f in "${FILES[@]}"; do
  if [[ "$(basename "$f")" == "brand.css" ]]; then local_path="$STAGED_BRAND"; else local_path="$THEME_DIR/$f"; fi
  local_sum="$(sha256sum "$local_path" | cut -d' ' -f1)"
  remote_sum="$("${SSH[@]}" "sha256sum '$REMOTE_THEME/$f'" | cut -d' ' -f1)"
  if [[ "$local_sum" != "$remote_sum" ]]; then
    rollback
    die "installed checksum mismatch: $f"
  fi
done

# Ghost 在启动时缓存主题资产哈希；不重启则 HTML 仍指向旧的 ?v=，Cloudflare 会继续
# 返回旧样式表。重启后哈希变化，新 URL 自然绕过边缘缓存。
echo "=== restart ghost-blog (refresh theme asset hashes)"
"${SSH[@]}" "docker restart ghost-blog >/dev/null"
for attempt in $(seq 1 20); do
  code="$("${SSH[@]}" "curl -s -o /dev/null -w '%{http_code}' -H 'Host: blog.contextlm.top' -H 'X-Forwarded-Proto: https' http://127.0.0.1:2368/" || true)"
  [[ "$code" == "200" ]] && break
  sleep 2
done
[[ "$code" == "200" ]] || die "ghost origin did not return 200 after restart"

echo "=== verify origin (bypasses Cloudflare)"
origin_css="$("${SSH[@]}" "curl -sS -m 10 -H 'Host: blog.contextlm.top' -H 'X-Forwarded-Proto: https' http://127.0.0.1:2368/assets/css/brand.css")"
if [[ "$origin_css" != *Inter* ]]; then
  rollback
  die "origin brand.css does not serve the new Inter stack"
fi

echo "=== verify public URL (Cloudflare may hold the previous object)"
public_ok=0
for attempt in 1 2 3 4 5; do
  code="$(curl -sS -m 15 -o /tmp/blog-css-probe.$$ -w '%{http_code}' -D /tmp/blog-css-head.$$ "https://blog.contextlm.top/assets/css/brand.css?verify=$STAMP-$attempt")"
  cache="$(grep -i '^cf-cache-status:' /tmp/blog-css-head.$$ | tr -d '\r' | cut -d' ' -f2-)"
  if [[ "$code" == "200" ]] && grep -q 'Inter' /tmp/blog-css-probe.$$; then
    echo "public brand.css: 200 (cf-cache-status=$cache, attempt $attempt)"
    public_ok=1
    break
  fi
  echo "public brand.css: $code (cf-cache-status=$cache, attempt $attempt)"
  sleep 3
done
rm -f /tmp/blog-css-probe.$$ /tmp/blog-css-head.$$
if [[ "$public_ok" != "1" ]]; then
  rollback
  die "public brand.css still serves the previous stylesheet (Cloudflare cache)"
fi
tokens_css="$(curl -fsS -m 15 "https://blog.contextlm.top/assets/css/tokens.css?verify=$STAMP")"
if [[ "$tokens_css" != *"--background: 0 0% 100%"* ]]; then
  rollback
  die "tokens.css does not serve the White AI Workspace light palette"
fi

# 只保留 30 天内的回滚副本，避免 .bak-* 无限累积
"${SSH[@]}" "find '$REMOTE_THEME/assets/css' -maxdepth 1 -name '*.bak-*' -mtime +30 -delete 2>/dev/null || true"
"${SSH[@]}" "rm -rf '$STAGE'"
rm -f "$STAGED_BRAND"
echo "deploy-blog-theme-css: done ($ACTIVE, backup suffix .bak-$STAMP)"
