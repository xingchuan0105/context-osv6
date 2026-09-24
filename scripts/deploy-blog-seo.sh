#!/usr/bin/env bash
# Publish the Ghost theme and SEO/entity settings for blog.contextlm.top.
# Theme source: $BLOG_THEME_DIR (default $HOME/context-os-theme) → active theme dir on VPS.
# Only templates (*.hbs, partials/) and the OG image sync; stylesheets and brand assets ship separately.
# Settings/author: ghost.db (container stopped, DB backed up first), same pattern as deploy-blog-post.sh.
# Usage:
#   bash scripts/deploy-blog-seo.sh            # theme + settings
#   DRY_RUN=1 bash scripts/deploy-blog-seo.sh  # show theme diff and current values only
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
ENV_FILE="$ROOT/avrag-rs/.env"
[[ -f "$ENV_FILE" ]] && { set -a; source "$ENV_FILE"; set +a; }
: "${VPS_MAIN_HOST:?set VPS_MAIN_HOST in avrag-rs/.env}"
: "${VPS_MAIN_USER:?set VPS_MAIN_USER}"
: "${VPS_MAIN_PASSWORD:?set VPS_MAIN_PASSWORD}"

THEME_DIR="${BLOG_THEME_DIR:-$HOME/context-os-theme}"
DRY_RUN="${DRY_RUN:-0}"
[[ -f "$THEME_DIR/default.hbs" ]] || { echo "theme missing: $THEME_DIR" >&2; exit 1; }

SSH=(sshpass -p "$VPS_MAIN_PASSWORD" ssh -o StrictHostKeyChecking=no "${VPS_MAIN_USER}@${VPS_MAIN_HOST}")
RSYNC=(sshpass -p "$VPS_MAIN_PASSWORD" rsync -rlptz --itemize-changes -e "ssh -o StrictHostKeyChecking=no"
  --include='*.hbs' --include='partials/***' --include='assets/' --include='assets/images/'
  --include='assets/images/og.png' --exclude='*')
DB=/data/ghost/content/data/ghost.db

ACTIVE="$("${SSH[@]}" "python3 -c \"import sqlite3;print(sqlite3.connect('$DB').execute(\\\"select value from settings where key='active_theme'\\\").fetchone()[0])\"")"
[[ "$ACTIVE" =~ ^[A-Za-z0-9._-]+$ ]] || { echo "unexpected active_theme: $ACTIVE" >&2; exit 1; }
REMOTE_THEME="/data/ghost/content/themes/$ACTIVE"
echo "=== active theme: $ACTIVE ($REMOTE_THEME)"

echo "=== theme diff (local → remote)"
"${RSYNC[@]}" -n "$THEME_DIR/" "${VPS_MAIN_USER}@${VPS_MAIN_HOST}:$REMOTE_THEME/"

if [[ "$DRY_RUN" == "1" ]]; then
  "${SSH[@]}" "python3 -c \"import sqlite3;c=sqlite3.connect('$DB');print(c.execute(\\\"select key,value from settings where key in ('title','description','locale','twitter','og_image','twitter_image','cover_image')\\\").fetchall());print(c.execute(\\\"select slug,name,website,twitter from users\\\").fetchall())\""
  exit 0
fi

echo "=== sync theme"
"${RSYNC[@]}" "$THEME_DIR/" "${VPS_MAIN_USER}@${VPS_MAIN_HOST}:$REMOTE_THEME/"

echo "=== settings + author"
"${SSH[@]}" python3 - << 'PYREMOTE'
import shutil, sqlite3, subprocess, time

DB = "/data/ghost/content/data/ghost.db"
OG = "https://blog.contextlm.top/assets/images/og.png"
SETTINGS = {
    "title": "邢川的博客 · ContextLM",
    "description": "ContextLM 开发者邢川的观点与观察：AI 与知识工作、商业、技术与社会。",
    "locale": "zh-CN",
    "twitter": "@cHuaNXiNg105",
    "og_image": OG,
    "twitter_image": OG,
    "cover_image": OG,
}
AUTHOR_SLUG = "zhi"  # URL /author/zhi/ stays stable; only display fields change
AUTHOR = {
    "name": "邢川",
    "bio": "ContextLM 开发者，Context OS 作者。关注 AI 与知识工作、商业与技术。",
    "website": "https://contextlm.top/",
    "twitter": "@cHuaNXiNg105",
}

subprocess.run(["docker", "stop", "ghost-blog"], check=True)
try:
    backup = DB + ".bak-seo-" + time.strftime("%Y%m%d-%H%M%S")
    shutil.copy(DB, backup)
    print("backup:", backup)
    con = sqlite3.connect(DB)
    now = time.strftime("%Y-%m-%d %H:%M:%S")
    for key, value in SETTINGS.items():
        cur = con.execute("UPDATE settings SET value = ?, updated_at = ? WHERE key = ?", (value, now, key))
        assert cur.rowcount == 1, f"setting not found: {key}"
    cols = ", ".join(f"{k} = ?" for k in AUTHOR)
    cur = con.execute(f"UPDATE users SET {cols}, updated_at = ? WHERE slug = ?", (*AUTHOR.values(), now, AUTHOR_SLUG))
    assert cur.rowcount == 1, "author not found"
    con.commit()
    con.close()
    print("settings + author committed")
finally:
    subprocess.run(["docker", "start", "ghost-blog"], check=True)
PYREMOTE

echo "=== verify"
sleep 6
"${SSH[@]}" 'curl -sS -m 10 https://blog.contextlm.top/ | grep -Eo "<html lang=\"[^\"]+\"|twitter:site\" content=\"[^\"]+\"|og:image\" content=\"[^\"]+\"" | head -5'
