#!/usr/bin/env bash
# License compliance gate: fail on copyleft/unknown third-party Rust deps.
# Regenerate notices: ./scripts/generate-third-party-notices.sh
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
RUST_JSON="$(mktemp)"
FE_JSON="$(mktemp)"
trap 'rm -f "${RUST_JSON}" "${FE_JSON}"' EXIT

if ! command -v cargo-license >/dev/null 2>&1; then
  echo "Installing cargo-license..."
  cargo install cargo-license --quiet
fi

echo "==> Rust dependency license scan (avrag-rs)"
cd "${ROOT}/avrag-rs"
cargo license --json > "${RUST_JSON}"

echo "==> Rust dependency license scan (frontend_rust)"
cd "${ROOT}/frontend_rust"
cargo license --json > "${FE_JSON}"

python3 - "${RUST_JSON}" "${FE_JSON}" <<'PY'
import json, sys
from pathlib import Path

blocked = []
review = []

workspace_prefixes = ("avrag-", "app", "analytics", "ingestion", "storage-", "common", "contracts")
workspace_names = {
    "avrag-auth", "avrag-cache-redis", "avrag-llm", "avrag-share",
    "avrag-test-kit", "storage-local", "contracts",
    # frontend_rust workspace crates
    "web-sdk", "web-server", "web-ui",
}

for json_path in sys.argv[1:]:
    data = json.loads(Path(json_path).read_text())
    for pkg in data:
        name = pkg.get("name", "")
        lic = pkg.get("license") or "UNKNOWN"
        upper = lic.upper()
        if any(x in upper for x in ("AGPL", "GPL")) and "LGPL" not in upper and "MPL" not in upper:
            blocked.append((name, lic))
        elif "SSPL" in upper or "BUSL" in upper:
            blocked.append((name, lic))
        elif lic == "UNKNOWN":
            if name.startswith(workspace_prefixes) or name in workspace_names:
                continue
            review.append((name, lic))

if blocked:
    print("ERROR: blocked licenses in Rust dependency tree:", file=sys.stderr)
    for n, l in sorted(blocked):
        print(f"  {n}: {l}", file=sys.stderr)
    sys.exit(1)

if review:
    print("ERROR: UNKNOWN license on third-party crates:", file=sys.stderr)
    for n, l in sorted(review):
        print(f"  {n}: {l}", file=sys.stderr)
    sys.exit(1)

print("OK: Rust crates scanned across avrag-rs + frontend_rust; no GPL/AGPL/SSPL/BUSL; no unexpected UNKNOWN")
PY

echo "License gate passed."
