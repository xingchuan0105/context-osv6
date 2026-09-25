#!/usr/bin/env bash
set -euo pipefail

# Retrieval is Postgres-only since the W7 vector retirement — no Milvus stack
# to start. Just probe the databases the suite needs.
echo "[e2e-precheck] waiting for Postgres on 5432..."
deadline=$((SECONDS + 60))
while [ "$SECONDS" -lt "$deadline" ]; do
  if pg_isready -h 127.0.0.1 -p 5432 >/dev/null 2>&1; then
    echo "[e2e-precheck] Postgres ready"
    break
  fi
  sleep 1
done

if [ "$SECONDS" -ge "$deadline" ]; then
  echo "[e2e-precheck] Postgres did not become ready in 60s" >&2
  exit 1
fi

echo "[e2e-precheck] OK"
