#!/usr/bin/env bash
# sync-legal-assets.sh
# 将根目录的 LICENSE 和 THIRD_PARTY_NOTICES.md 拷贝到 frontend_rust/assets/legal/
# 用于构建时同步，确保线上页面与仓库内容一致。
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
ASSETS_LEGAL="$REPO_ROOT/frontend_rust/assets/legal"

mkdir -p "$ASSETS_LEGAL"

# 拷贝 LICENSE
if [ -f "$REPO_ROOT/LICENSE" ]; then
  cp "$REPO_ROOT/LICENSE" "$ASSETS_LEGAL/LICENSE"
  echo "✅ LICENSE → assets/legal/LICENSE"
else
  echo "⚠️  根目录 LICENSE 不存在，跳过" >&2
fi

# 拷贝 THIRD_PARTY_NOTICES.md
if [ -f "$REPO_ROOT/THIRD_PARTY_NOTICES.md" ]; then
  cp "$REPO_ROOT/THIRD_PARTY_NOTICES.md" "$ASSETS_LEGAL/third-party-notices.md"
  echo "✅ THIRD_PARTY_NOTICES.md → assets/legal/third-party-notices.md"
else
  echo "⚠️  根目录 THIRD_PARTY_NOTICES.md 不存在，跳过" >&2
fi

echo "Legal assets synced to $ASSETS_LEGAL"
